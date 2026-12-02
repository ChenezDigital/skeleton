//! Dragging files out of a window with XDND (version 5), as the source.
//!
//! [`XConnection::start_file_drag`] makes the window the owner of `XdndSelection` while a mouse
//! button is held over it. The held button keeps the pointer grabbed by the window, so the event
//! processor keeps getting its motion and its release wherever it goes, and hands them here:
//! [`XConnection::file_drag_motion`] finds the XDND-aware window under the pointer and talks to it
//! (`XdndEnter`, `XdndPosition`, `XdndLeave`), [`XConnection::file_drag_release`] drops on it when
//! it accepted the last position. The target then asks for the files as `text/uri-list` through a
//! `SelectionRequest` ([`XConnection::file_drag_selection_request`]) and ends the drag with
//! `XdndFinished`. The target moves or copies the files itself: the source only offers them.
//!
//! Under XWayland the compositor bridges the drag to Wayland windows, such as a Wayland file
//! manager.

use std::path::PathBuf;

use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{self, ConnectionExt};

use super::atoms::*;
use super::{CookieResultExt, XConnection};

/// The XDND version this source speaks.
const VERSION: u32 = 5;

/// Characters a path keeps escaped in a `file` URI: controls, space and the URI delimiters. `/`
/// stays as it is.
const PATH: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// A drag of files out of one of our windows.
#[derive(Debug)]
pub struct FileDragSource {
    /// Our window that owns `XdndSelection`.
    source: xproto::Window,
    /// The files as a `text/uri-list`.
    list: Vec<u8>,
    /// The window under the pointer that takes XDND, while there is one.
    target: Option<Target>,
    /// The last position sent was not answered yet: the next one waits for the answer.
    awaiting_status: bool,
    /// A position to send once the target answers the last one: root x, root y, time, copy.
    queued: Option<(i16, i16, xproto::Timestamp, bool)>,
    /// The button went up while a position was unanswered: drop or leave on the answer.
    released: Option<xproto::Timestamp>,
    /// The drop was sent; the drag ends with the target's `XdndFinished`.
    dropped: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Target {
    /// The window the messages are about.
    window: xproto::Window,
    /// The window they are sent to: the target, or the proxy it names.
    proxy: xproto::Window,
    version: u32,
    /// The target's last answer accepted a drop.
    accepts: bool,
}

/// The `text/uri-list` of `paths`: one `file://` URI per line, each line ending with CRLF.
pub fn uri_list(paths: &[PathBuf]) -> Vec<u8> {
    let mut list = String::new();
    for path in paths {
        let Some(path) = path.to_str() else { continue };
        list.push_str("file://");
        list.extend(utf8_percent_encode(path, PATH));
        list.push_str("\r\n");
    }
    list.into_bytes()
}

impl XConnection {
    /// Starts a drag of `paths` out of `window`, whose pointer holds a button. Replaces a drag
    /// that is still running.
    pub fn start_file_drag(&self, window: xproto::Window, paths: &[PathBuf]) {
        let list = uri_list(paths);
        if list.is_empty() {
            return;
        }
        self.end_file_drag();
        let atoms = self.atoms();
        self.xcb_connection()
            .set_selection_owner(window, atoms[XdndSelection], self.timestamp())
            .expect_then_ignore_error("Failed to own `XdndSelection`");
        // Some targets read the types from the list rather than from `XdndEnter`.
        self.change_property(
            window,
            atoms[XdndTypeList],
            xproto::Atom::from(xproto::AtomEnum::ATOM),
            xproto::PropMode::REPLACE,
            &[atoms[TextUriList]],
        )
        .expect_then_ignore_error("Failed to set `XdndTypeList`");
        let _ = self.xcb_connection().flush();
        *self.file_drag.lock().unwrap() = Some(FileDragSource {
            source: window,
            list,
            target: None,
            awaiting_status: false,
            queued: None,
            released: None,
            dropped: false,
        });
    }

    /// Whether a drag of files out of our windows is running and still follows the pointer.
    pub fn file_drag_follows_pointer(&self) -> bool {
        self.file_drag.lock().unwrap().as_ref().is_some_and(|drag| !drag.dropped && drag.released.is_none())
    }

    /// Ends the running drag, if any, leaving the target it was over.
    fn end_file_drag(&self) {
        let drag = self.file_drag.lock().unwrap().take();
        if let Some(FileDragSource { source, target: Some(target), dropped: false, .. }) = drag {
            self.xdnd_send(target, XdndLeave, [source, 0, 0, 0, 0]);
        }
    }

    /// The pointer moved to `(x, y)` on the root window at `time`; `copy` when the copy key
    /// (Ctrl) is held.
    pub fn file_drag_motion(&self, root: xproto::Window, x: i16, y: i16, time: xproto::Timestamp, copy: bool) {
        let mut guard = self.file_drag.lock().unwrap();
        let Some(drag) = guard.as_mut().filter(|drag| !drag.dropped && drag.released.is_none()) else {
            return;
        };
        let under = self.xdnd_target_at(root, x, y);
        if under.map(|t| t.window) != drag.target.map(|t| t.window) {
            if let Some(old) = drag.target.take() {
                self.xdnd_send(old, XdndLeave, [drag.source, 0, 0, 0, 0]);
            }
            drag.awaiting_status = false;
            drag.queued = None;
            if let Some(new) = under {
                let atoms = self.atoms();
                self.xdnd_send(new, XdndEnter, [drag.source, new.version << 24, atoms[TextUriList], 0, 0]);
                drag.target = Some(new);
            }
        }
        if drag.target.is_none() {
            let _ = self.xcb_connection().flush();
            return;
        }
        if drag.awaiting_status {
            drag.queued = Some((x, y, time, copy));
        } else {
            self.xdnd_position(drag, x, y, time, copy);
        }
        let _ = self.xcb_connection().flush();
    }

    /// The held button went up at `time`: drops on the target when it accepted the last position,
    /// else ends the drag.
    pub fn file_drag_release(&self, time: xproto::Timestamp) {
        let mut guard = self.file_drag.lock().unwrap();
        let Some(drag) = guard.as_mut().filter(|drag| !drag.dropped && drag.released.is_none()) else {
            return;
        };
        if drag.awaiting_status {
            // Decided once the target answers the last position.
            drag.released = Some(time);
            return;
        }
        let ends = !self.xdnd_drop_or_leave(drag, time);
        if ends {
            *guard = None;
        }
        let _ = self.xcb_connection().flush();
    }

    /// An `XdndStatus` or `XdndFinished` from a target: `true` when it was for our drag.
    pub fn file_drag_client_message(&self, message: xproto::Atom, data: [u32; 5]) -> bool {
        let atoms = self.atoms();
        let mut guard = self.file_drag.lock().unwrap();
        let Some(drag) = guard.as_mut() else { return false };
        let Some(target) = drag.target.as_mut().filter(|t| t.window == data[0]) else { return false };
        if message == atoms[XdndStatus] {
            target.accepts = data[1] & 1 == 1;
            drag.awaiting_status = false;
            if let Some(time) = drag.released.take() {
                if !self.xdnd_drop_or_leave(drag, time) {
                    *guard = None;
                }
            } else if let Some((x, y, time, copy)) = drag.queued.take() {
                self.xdnd_position(drag, x, y, time, copy);
            }
            let _ = self.xcb_connection().flush();
            return true;
        }
        if message == atoms[XdndFinished] {
            *guard = None;
            return true;
        }
        false
    }

    /// Answers a target's request for the dragged files; `true` when it was a request for
    /// `XdndSelection` of our drag.
    pub fn file_drag_selection_request(&self, event: &xproto::SelectionRequestEvent) -> bool {
        let atoms = self.atoms();
        if event.selection != atoms[XdndSelection] {
            return false;
        }
        let guard = self.file_drag.lock().unwrap();
        let Some(drag) = guard.as_ref().filter(|drag| drag.source == event.owner) else {
            return false;
        };
        // An old requestor names no property: the target stands for it.
        let property = if event.property == x11rb::NONE { event.target } else { event.property };
        let answered = if event.target == atoms[Targets] {
            self.change_property(
                event.requestor,
                property,
                xproto::Atom::from(xproto::AtomEnum::ATOM),
                xproto::PropMode::REPLACE,
                &[atoms[Targets], atoms[TextUriList]],
            )
            .is_ok()
        } else if event.target == atoms[TextUriList] {
            self.change_property(event.requestor, property, atoms[TextUriList], xproto::PropMode::REPLACE, &drag.list)
                .is_ok()
        } else {
            false
        };
        let notify = xproto::SelectionNotifyEvent {
            response_type: xproto::SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: event.time,
            requestor: event.requestor,
            selection: event.selection,
            target: event.target,
            property: if answered { property } else { x11rb::NONE },
        };
        self.xcb_connection()
            .send_event(false, event.requestor, xproto::EventMask::NO_EVENT, notify)
            .expect_then_ignore_error("Failed to answer a request for the dragged files");
        let _ = self.xcb_connection().flush();
        true
    }

    /// Sends the position `(x, y)` on the root window to the drag's target.
    fn xdnd_position(&self, drag: &mut FileDragSource, x: i16, y: i16, time: xproto::Timestamp, copy: bool) {
        let Some(target) = drag.target else { return };
        let atoms = self.atoms();
        let action = if copy { atoms[XdndActionCopy] } else { atoms[XdndActionMove] };
        let at = ((x as u16 as u32) << 16) | (y as u16 as u32);
        self.xdnd_send(target, XdndPosition, [drag.source, 0, at, time, action]);
        drag.awaiting_status = true;
    }

    /// Drops on the target when it accepts, else leaves it. Returns whether the drag goes on,
    /// waiting for `XdndFinished`.
    fn xdnd_drop_or_leave(&self, drag: &mut FileDragSource, time: xproto::Timestamp) -> bool {
        match drag.target {
            Some(target) if target.accepts => {
                self.xdnd_send(target, XdndDrop, [drag.source, 0, time, 0, 0]);
                drag.dropped = true;
                true
            },
            Some(target) => {
                self.xdnd_send(target, XdndLeave, [drag.source, 0, 0, 0, 0]);
                false
            },
            None => false,
        }
    }

    fn xdnd_send(&self, target: Target, message: AtomName, data: [u32; 5]) {
        let atoms = self.atoms();
        self.send_client_msg(target.window, target.proxy, atoms[message], None, data)
            .expect_then_ignore_error("Failed to send an XDND message");
    }

    /// The XDND-aware window under `(x, y)` on `root`: the outermost window that is aware, or that
    /// names a proxy that is, going down from the top-level window under the point.
    fn xdnd_target_at(&self, root: xproto::Window, x: i16, y: i16) -> Option<Target> {
        let conn = self.xcb_connection();
        let mut parent = root;
        for _ in 0..32 {
            let child = conn.translate_coordinates(root, parent, x, y).ok()?.reply().ok()?.child;
            if child == x11rb::NONE {
                return None;
            }
            if let Some(target) = self.xdnd_aware(child) {
                return Some(target);
            }
            parent = child;
        }
        None
    }

    /// `window` as a drop target when it, or the proxy it names, takes XDND.
    fn xdnd_aware(&self, window: xproto::Window) -> Option<Target> {
        let atoms = self.atoms();
        let proxy = self
            .get_property::<u32>(window, atoms[XdndProxy], xproto::Atom::from(xproto::AtomEnum::WINDOW))
            .ok()
            .and_then(|p| p.first().copied())
            // A proxy is valid only when it names itself as its proxy.
            .filter(|&p| {
                self.get_property::<u32>(p, atoms[XdndProxy], xproto::Atom::from(xproto::AtomEnum::WINDOW))
                    .ok()
                    .and_then(|q| q.first().copied())
                    == Some(p)
            });
        let aware = proxy.unwrap_or(window);
        let version = *self
            .get_property::<u32>(aware, atoms[XdndAware], xproto::Atom::from(xproto::AtomEnum::ATOM))
            .ok()?
            .first()?;
        // Version 3 is the oldest with the messages and fields used here.
        (version >= 3).then_some(Target { window, proxy: aware, version: version.min(VERSION), accepts: false })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_file_uris() {
        let list = uri_list(&[PathBuf::from("/home/me/a b.txt"), PathBuf::from("/tmp/x#1%?.png")]);
        assert_eq!(list, b"file:///home/me/a%20b.txt\r\nfile:///tmp/x%231%25%3F.png\r\n");
    }

    #[test]
    fn keeps_non_ascii_names_as_utf8() {
        assert_eq!(uri_list(&[PathBuf::from("/na\u{ef}ve")]), b"file:///na%C3%AFve\r\n");
    }
}

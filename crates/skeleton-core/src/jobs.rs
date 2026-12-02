//! Background work without an async runtime: each job runs on its own thread and sends its result back
//! through a channel the UI drains once per frame. The UI thread never blocks.

use std::sync::mpsc::{Receiver, Sender, channel};

/// Runs closures off the UI thread; their results come back as `M`.
pub struct Jobs<M: Send + 'static> {
    tx: Sender<M>,
    rx: Receiver<M>,
    wake: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

/// A sender a long job keeps to report progress more than once.
#[derive(Clone)]
pub struct JobHandle<M: Send + 'static> {
    tx: Sender<M>,
    wake: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

impl<M: Send + 'static> JobHandle<M> {
    pub fn send(&self, m: M) {
        let _ = self.tx.send(m);
        if let Some(w) = &self.wake {
            w();
        }
    }
}

impl<M: Send + 'static> Default for Jobs<M> {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self { tx, rx, wake: None }
    }
}

impl<M: Send + 'static> Jobs<M> {
    /// `wake` is called after every message, typically `ctx.request_repaint()`.
    pub fn with_wake(wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self { wake: Some(std::sync::Arc::new(wake)), ..Self::default() }
    }

    pub fn set_wake(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.wake = Some(std::sync::Arc::new(wake));
    }

    pub fn handle(&self) -> JobHandle<M> {
        JobHandle { tx: self.tx.clone(), wake: self.wake.clone() }
    }

    /// Runs `f` on a new thread; its return value arrives in [`Jobs::drain`].
    pub fn spawn(&self, name: &str, f: impl FnOnce() -> M + Send + 'static) {
        let h = self.handle();
        let spawned = std::thread::Builder::new().name(name.to_owned()).spawn(move || h.send(f()));
        if let Err(e) = spawned {
            log::error!("cannot start job {name}: {e}");
        }
    }

    /// Runs `f` with a handle it may report through many times.
    pub fn spawn_with(&self, name: &str, f: impl FnOnce(JobHandle<M>) + Send + 'static) {
        let h = self.handle();
        if let Err(e) = std::thread::Builder::new().name(name.to_owned()).spawn(move || f(h)) {
            log::error!("cannot start job {name}: {e}");
        }
    }

    /// The results that arrived since the last call.
    pub fn drain(&self) -> Vec<M> {
        self.rx.try_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn results_come_back() {
        let jobs = super::Jobs::<u32>::default();
        jobs.spawn("t", || 41 + 1);
        let start = std::time::Instant::now();
        let mut got = Vec::new();
        while got.is_empty() && start.elapsed().as_secs() < 5 {
            got = jobs.drain();
        }
        assert_eq!(got, vec![42]);
    }
}

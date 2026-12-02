//! The smallest app on the skeleton: one command with a menu item, a shortcut and a toolbar button.
//! Copy this crate to start a new app.

use skeleton_ui::prelude::*;

const HELLO: &str = "blank.hello";

static INFO: AppInfo = AppInfo {
    tagline: "A blank app on App Skeleton",
    license: "MIT OR Apache-2.0",
    ..AppInfo::new("blank", "Blank", env!("CARGO_PKG_VERSION"))
};

struct Blank {
    greetings: u32,
}

impl SkeletonApp for Blank {
    fn info(&self) -> &AppInfo {
        &INFO
    }

    fn commands(&self) -> Vec<CommandSpec> {
        vec![CommandSpec::new(HELLO, "Say Hello").menu(&["File"]).shortcut("Cmd+H")]
    }

    fn command(&mut self, id: &str, _ctx: &egui::Context) {
        if id == HELLO {
            self.greetings += 1;
        }
    }

    fn has_toolbar(&self) -> bool {
        true
    }

    fn toolbar(&mut self, ui: &mut Ui) {
        Bar::new("Toolbar", BarKind::Options).show(ui, |ui, _| {
            Button::command(CommandRef::new(HELLO)).show(ui);
        });
    }

    fn body(&mut self, ui: &mut Ui) {
        Stack::new().show(ui, |ui, _| {
            Text::new("This window is the skeleton: menu bar, toolbar, body and status bar.").show(ui);
            Text::new(format!("Hello said {} times.", self.greetings)).show(ui);
        });
    }

    fn status(&mut self, ui: &mut Ui) {
        Text::new("Ready").show(ui);
    }
}

fn main() {
    skeleton_ui::core::logging::init(env!("CARGO_PKG_NAME"));
    let args = LaunchArgs::from_env();
    if let Err(e) = skeleton_ui::run(&INFO, args, |_| Blank { greetings: 0 }) {
        eprintln!("blank: {e}");
        std::process::exit(1);
    }
}

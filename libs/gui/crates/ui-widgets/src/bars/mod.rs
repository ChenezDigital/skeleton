//! `Bar` and `BarItems`: the bar container and its strip of command items, and the members of a status bar.

pub(crate) mod align;
pub(crate) mod bar;
pub(crate) mod breadcrumb;
pub(crate) mod items;
pub(crate) mod lead;
pub(crate) mod status;
#[cfg(feature = "suite")]
pub(crate) mod stories;
mod words;

pub use align::{AlignAction, AlignBar, AlignBarOutput};
pub use bar::{Bar, BarCommands, BarKind, BarOutput, BarStyle};
pub use breadcrumb::{BreadcrumbBar, BreadcrumbBarStyle, BreadcrumbOutput, path_crumbs};
pub use gui_behavior::fit::FitKeep;
pub use items::{BarItem, BarItems, BarItemsStyle, ItemDisplay, MoreMenu};
pub use lead::{BarHome, BarTool, BarToolOutput};
pub use status::{StatusMessage, StatusProgress, StatusProgressOutput};
pub use words::BarWords;

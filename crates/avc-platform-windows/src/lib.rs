//! Windows-native desktop context and action execution.
mod executor;
mod native;

pub use executor::WindowsExecutor;
pub use native::{foreground_context, foreground_process_name, foreground_title};

mod automation;

pub use automation::speak;

mod windows;
pub use windows::{bind_close, identity};

mod shortcuts;

mod volume;

mod controls;
pub use controls::{Button, buttons};

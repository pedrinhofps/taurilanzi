mod catalog;
mod device;
mod dock;
mod model;
pub mod ulanzi;
mod virtual_dock;
mod watcher;

pub use catalog::{D200X_MODEL, FIRST_MODEL, identity_model, model, models};
pub use device::DeviceInfo;
pub use dock::{
    ConnectionId, ControlInputKind, Dock, DockEvent, Event, ScreensaverUpload, UsbProblem,
};
pub use model::{ControlKind, DeviceModel, Size};
#[cfg(test)]
pub use virtual_dock::plugged;
pub use virtual_dock::{parse as virtual_models, start as start_virtual};
pub use watcher::watch;

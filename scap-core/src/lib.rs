mod api;
pub mod async_communication;
pub mod configuration_management;
pub mod error;

pub use api::{PlatformCore, core};
pub use error::{CoreAppError, CoreAppResult, CoreModuleError};

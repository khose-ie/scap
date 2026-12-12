use std::sync::LazyLock;

use crate::async_communication::AsyncCommunication;
use crate::configuration_management::ConfigurationManagement;
use crate::error::CoreAppResult;

/// The process-lifetime SCAP core handle.
pub struct PlatformCore
{
    async_communication: AsyncCommunication,
    configuration_management: ConfigurationManagement,
}

impl PlatformCore
{
    const fn new() -> Self
    {
        Self { async_communication: AsyncCommunication::new(),
               configuration_management: ConfigurationManagement::new() }
    }

    /// Initializes asynchronous communication as a single optional capability.
    ///
    /// The call is idempotent. Concurrent callers share one initialization
    /// attempt, and a failed attempt may be retried by a later explicit call.
    pub fn initialize_async_communication(&'static self) -> CoreAppResult<&'static PlatformCore>
    {
        self.async_communication.initialize()?;
        Ok(self)
    }

    /// Initializes configuration management.
    ///
    /// The call is idempotent. Future configuration-specific initialization
    /// dependencies are owned by this method.
    pub fn initialize_configuration_management(&'static self)
                                               -> CoreAppResult<&'static PlatformCore>
    {
        self.configuration_management.initialize()?;
        Ok(self)
    }
}

/// Returns the process-wide SCAP core instance.
pub fn core() -> &'static PlatformCore
{
    static CORE: LazyLock<PlatformCore> = LazyLock::new(PlatformCore::new);

    &CORE
}

#[cfg(test)]
mod tests
{
    #[test]
    fn async_communication_initialization_is_idempotent()
    {
        let first = crate::core().initialize_async_communication().unwrap();
        let second = crate::core().initialize_async_communication().unwrap();

        assert!(std::ptr::eq(first, second));
    }
}

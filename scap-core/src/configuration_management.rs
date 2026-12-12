use std::sync::Mutex;

use crate::error::{CoreAppResult, CoreModuleError};

/// Errors produced by the configuration management module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreConfigurationManagementError
{
    InitializationFailure,
}

impl CoreModuleError for CoreConfigurationManagementError
{
    fn code(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "CORE_CONFIGURATION_MANAGEMENT_INITIALIZATION_FAILURE",
        }
    }

    fn message(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "configuration management initialization failed",
        }
    }

    fn description(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "configuration management could not be initialized",
        }
    }
}

impl std::fmt::Display for CoreConfigurationManagementError
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        formatter.write_str(CoreModuleError::description(self))
    }
}

impl std::error::Error for CoreConfigurationManagementError {}

pub(crate) struct ConfigurationManagement
{
    initialized: Mutex<bool>,
}

impl ConfigurationManagement
{
    pub(crate) const fn new() -> Self { Self { initialized: Mutex::new(false) } }

    pub(crate) fn initialize(&self) -> CoreAppResult<()>
    {
        let mut initialized =
            self.initialized
                .lock()
                .map_err(|_| CoreConfigurationManagementError::InitializationFailure)?;

        *initialized = true;
        Ok(())
    }
}

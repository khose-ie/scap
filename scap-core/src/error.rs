use std::error::Error;
use std::fmt::{self, Display, Formatter};

use crate::async_communication::CoreAsyncCommunicationError;
use crate::configuration_management::CoreConfigurationManagementError;

/// The common result type returned by SCAP core APIs.
pub type CoreAppResult<T> = Result<T, CoreAppError>;

/// Provides the stable error contract exposed by every core module.
pub trait CoreModuleError
{
    /// Returns the stable, upper-case error code.
    fn code(&self) -> &'static str;

    /// Returns the message intended for internal diagnostics.
    fn message(&self) -> &'static str;

    /// Returns the description intended for external callers.
    fn description(&self) -> &'static str;
}

/// Errors shared by the core platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreCommonError
{
    InitializationFailure,
}

impl CoreModuleError for CoreCommonError
{
    fn code(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "CORE_COMMON_INITIALIZATION_FAILURE",
        }
    }

    fn message(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "core initialization state could not be entered",
        }
    }

    fn description(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "SCAP core initialization failed",
        }
    }
}

impl Display for CoreCommonError
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result
    {
        formatter.write_str(CoreModuleError::description(self))
    }
}

impl Error for CoreCommonError {}

/// Aggregates errors owned by individual SCAP core modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreAppError
{
    Common(CoreCommonError),
    ConfigurationManagement(CoreConfigurationManagementError),
    AsyncCommunication(CoreAsyncCommunicationError),
}

impl CoreModuleError for CoreAppError
{
    fn code(&self) -> &'static str
    {
        match self
        {
            Self::Common(error) => error.code(),
            Self::ConfigurationManagement(error) => error.code(),
            Self::AsyncCommunication(error) => error.code(),
        }
    }

    fn message(&self) -> &'static str
    {
        match self
        {
            Self::Common(error) => error.message(),
            Self::ConfigurationManagement(error) => error.message(),
            Self::AsyncCommunication(error) => error.message(),
        }
    }

    fn description(&self) -> &'static str
    {
        match self
        {
            Self::Common(error) => CoreModuleError::description(error),
            Self::ConfigurationManagement(error) => CoreModuleError::description(error),
            Self::AsyncCommunication(error) => CoreModuleError::description(error),
        }
    }
}

impl Display for CoreAppError
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result
    {
        formatter.write_str(CoreModuleError::description(self))
    }
}

impl Error for CoreAppError {}

impl From<CoreCommonError> for CoreAppError
{
    fn from(error: CoreCommonError) -> Self { Self::Common(error) }
}

impl From<CoreConfigurationManagementError> for CoreAppError
{
    fn from(error: CoreConfigurationManagementError) -> Self
    {
        Self::ConfigurationManagement(error)
    }
}

impl From<CoreAsyncCommunicationError> for CoreAppError
{
    fn from(error: CoreAsyncCommunicationError) -> Self { Self::AsyncCommunication(error) }
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn aggregates_module_error_contract()
    {
        let error = CoreAppError::AsyncCommunication(CoreAsyncCommunicationError::NotInitialized);

        assert_eq!(error.code(), "CORE_ASYNC_COMMUNICATION_NOT_INITIALIZED");
        assert_eq!(error.message(), "asynchronous communication has not been initialized");
        assert_eq!(CoreModuleError::description(&error),
                   "asynchronous communication is not available");
    }
}

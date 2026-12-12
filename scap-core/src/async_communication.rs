use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::thread::{self, JoinHandle};

use crate::error::{CoreAppResult, CoreModuleError};

/// Errors produced by the asynchronous communication module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreAsyncCommunicationError
{
    InitializationFailure,
    NotInitialized,
}

impl CoreModuleError for CoreAsyncCommunicationError
{
    fn code(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "CORE_ASYNC_COMMUNICATION_INITIALIZATION_FAILURE",
            Self::NotInitialized => "CORE_ASYNC_COMMUNICATION_NOT_INITIALIZED",
        }
    }

    fn message(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "asynchronous communication worker could not be started",
            Self::NotInitialized => "asynchronous communication has not been initialized",
        }
    }

    fn description(&self) -> &'static str
    {
        match self
        {
            Self::InitializationFailure => "asynchronous communication could not be initialized",
            Self::NotInitialized => "asynchronous communication is not available",
        }
    }
}

impl std::fmt::Display for CoreAsyncCommunicationError
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        formatter.write_str(CoreModuleError::description(self))
    }
}

impl std::error::Error for CoreAsyncCommunicationError {}

struct Worker
{
    _worker: JoinHandle<()>,
    _sender: mpsc::Sender<()>,
}

impl Worker
{
    fn start() -> CoreAppResult<Self>
    {
        let (sender, receiver) = mpsc::channel();
        let worker =
            thread::Builder::new().name("scap-core-async".to_owned())
                                  .spawn(move || {
                                      while receiver.recv().is_ok()
                                      {}
                                  })
                                  .map_err(|_| {
                                      CoreAsyncCommunicationError::InitializationFailure
                                  })?;

        Ok(Self { _worker: worker, _sender: sender })
    }
}

struct InitializationAttempt
{
    result: Mutex<Option<Result<(), CoreAsyncCommunicationError>>>,
    ready: Condvar,
}

impl InitializationAttempt
{
    fn new() -> Self { Self { result: Mutex::new(None), ready: Condvar::new() } }

    fn complete(&self, result: Result<(), CoreAsyncCommunicationError>)
    {
        let mut stored_result = self.result.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *stored_result = Some(result);
        self.ready.notify_all();
    }

    fn wait(&self) -> CoreAppResult<()>
    {
        let mut result = self.result.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

        while result.is_none()
        {
            result = self.ready.wait(result).unwrap_or_else(|poisoned| poisoned.into_inner());
        }

        result.unwrap_or(Err(CoreAsyncCommunicationError::InitializationFailure))
              .map_err(Into::into)
    }
}

enum State
{
    Uninitialized,
    Initializing(Arc<InitializationAttempt>),
    Initialized
    {
        _worker: Worker,
    },
}

pub(crate) struct AsyncCommunication
{
    state: Mutex<State>,
}

impl AsyncCommunication
{
    pub(crate) const fn new() -> Self { Self { state: Mutex::new(State::Uninitialized) } }

    pub(crate) fn initialize(&self) -> CoreAppResult<()> { self.initialize_with(Worker::start) }

    fn initialize_with<F>(&self, initializer: F) -> CoreAppResult<()>
        where F: FnOnce() -> CoreAppResult<Worker>
    {
        let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

        if matches!(&*state, State::Initialized { .. })
        {
            return Ok(());
        }

        if let State::Initializing(attempt) = &*state
        {
            let attempt = Arc::clone(attempt);
            drop(state);
            return attempt.wait();
        }

        let attempt = Arc::new(InitializationAttempt::new());
        *state = State::Initializing(Arc::clone(&attempt));
        drop(state);

        match initializer()
        {
            Ok(worker) =>
            {
                let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                *state = State::Initialized { _worker: worker };
                attempt.complete(Ok(()));
                Ok(())
            },
            Err(error) =>
            {
                let mut state = self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                *state = State::Uninitialized;
                drop(state);

                let async_error = match error
                {
                    crate::error::CoreAppError::AsyncCommunication(async_error) => async_error,
                    _ => CoreAsyncCommunicationError::InitializationFailure,
                };
                attempt.complete(Err(async_error));
                Err(error)
            },
        }
    }

    #[cfg(test)]
    fn is_initialized(&self) -> bool
    {
        self.state.lock().is_ok_and(|state| matches!(&*state, State::Initialized { .. }))
    }
}

#[cfg(test)]
mod tests
{
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Barrier};
    use std::thread;

    use super::*;

    #[test]
    fn concurrent_callers_share_one_initialization_attempt()
    {
        let module = Arc::new(AsyncCommunication::new());
        let attempts = Arc::new(AtomicUsize::new(0));
        let barrier = Arc::new(Barrier::new(9));
        let mut callers = Vec::new();

        for _ in 0..8
        {
            let module = Arc::clone(&module);
            let attempts = Arc::clone(&attempts);
            let barrier = Arc::clone(&barrier);
            callers.push(thread::spawn(move || {
                             barrier.wait();
                             module.initialize_with(|| {
                                       attempts.fetch_add(1, Ordering::SeqCst);
                                       thread::sleep(std::time::Duration::from_millis(20));
                                       Worker::start()
                                   })
                         }));
        }

        barrier.wait();
        for caller in callers
        {
            caller.join().unwrap().unwrap();
        }

        assert_eq!(attempts.load(Ordering::SeqCst), 1);
        assert!(module.is_initialized());
    }

    #[test]
    fn failed_initialization_can_be_retried_manually()
    {
        let module = AsyncCommunication::new();
        let attempts = AtomicUsize::new(0);

        let first = module.initialize_with(|| {
                              attempts.fetch_add(1, Ordering::SeqCst);
                              Err(CoreAsyncCommunicationError::InitializationFailure.into())
                          });
        let second = module.initialize_with(|| {
                               attempts.fetch_add(1, Ordering::SeqCst);
                               Worker::start()
                           });

        assert!(matches!(
            first,
            Err(crate::error::CoreAppError::AsyncCommunication(
                CoreAsyncCommunicationError::InitializationFailure
            ))
        ));
        second.unwrap();
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert!(module.is_initialized());
    }
}

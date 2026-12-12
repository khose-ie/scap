---
name: "function-design"
description: "Design for SCAP core process-level singleton and optional module initialization."
version: "1.0"
---

# Core Initialization Function Design

This document defines the process-level initialization flow of `scap-core` and the on-demand initialization contract for asynchronous communication and other core modules.

| Module | Description |
| :--- | :--- |
| Core API | Provides the process-wide `core()` entry and chainable initialization methods. |
| PlatformCore | Owns the process-lifetime static core state and initialized module services. |
| Core Lifecycle | Coordinates idempotent and concurrent initialization. |
| Async Communication | Starts the shared asynchronous communication capability and its default internal thread. |
| Optional Core Modules | Initialize their own state on demand and declare any dependencies. |

### Purpose

Provide a process-wide SCAP core handle while avoiding threads and optional module initialization for applications that only need the static core capability.

### Scope and Boundaries

- `scap_core::core()` returns a `&'static PlatformCore` for the current process.
- The first call constructs only the static core skeleton.
- Optional capabilities are initialized only through explicit `initialize_*` calls.
- `initialize_async_communication()` initializes asynchronous communication as one capability. It enables the internal and external asynchronous communication capabilities together.
- Initialization starts one internal thread by default. The concrete external communication behavior remains subject to subsequent function design.
- Shutdown and reinitialization are outside this design and remain TBD.
- Frontend-specific behavior, persistent-data migration, and hardware resource allocation are outside this function.

### Acceptance Criteria

- Repeated initialization of an initialized capability is idempotent and returns the same `&'static PlatformCore`.
- Concurrent initialization of the same capability performs only one initialization attempt.
- A failed initialization can be retried only when the user explicitly calls the same initialization method again.
- Successfully initialized dependencies remain initialized when the requested capability fails.
- Calling an asynchronous API before `initialize_async_communication()` succeeds returns a clear `CoreAppError`.
- Initialization methods support direct chaining through `CoreAppResult<&'static PlatformCore>`.

## Trigger and End-to-End Flow

### Trigger

The host application calls `scap_core::core()` in its own `main` flow. It then calls one or more explicit `initialize_*` methods for capabilities it needs.

### Normal Flow

| Step | Actor/Module | Input | Action | Output |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Host Application | None | Call `scap_core::core()` | `&'static PlatformCore` |
| 2 | Core API | None | Construct the static core skeleton once | The same process-wide core reference |
| 3 | Host Application | Module initialization method | Call an `initialize_*` method | `CoreAppResult<&'static PlatformCore>` |
| 4 | Core Lifecycle | Module dependencies | Initialize required dependencies in order | Successful dependencies remain available |
| 5 | Target Module | Initialization resources | Perform one initialization attempt under single-flight coordination | Initialized module |
| 6 | Core API | Successful initialization | Return `Ok(&'static PlatformCore)` | Chainable result |

### Cross-Module Sequence

```mermaid
sequenceDiagram
    participant App as Host App
    participant API as Core API
    participant Core as PlatformCore
    participant Life as Core Lifecycle
    participant Mod as Optional Module

    App->>API: core()
    API->>Core: get or initialize static skeleton
    Core-->>API: static reference
    API-->>App: &'static PlatformCore
    App->>Core: initialize_configuration_management()
    Core->>Life: initialize target and dependencies
    Life->>Mod: single-flight initialization
    Mod-->>Life: initialized
    Life-->>Core: success
    Core-->>App: CoreAppResult<&'static PlatformCore>
```

### Exceptional and Boundary Flows

| Scenario | Trigger Condition | Detection | Handling | Final Outcome |
| :--- | :--- | :--- | :--- | :--- |
| Repeated invocation | Module is already initialized | Module initialization guard | Return the shared core reference | Idempotent success |
| Concurrent invocation | Two callers initialize the same module | Single-flight coordination | One caller executes; other callers wait and share the result | One initialization attempt |
| Initialization failure | Module setup returns an error | Target module initialization | Restore the target to an initialization-eligible condition; do not retry automatically | Return the module initialization error |
| Manual retry | User calls the initialization method after failure | Initialization guard | Start a new initialization attempt | Success or the new error |
| Dependency failure | A required dependency fails | Dependency initialization path | Preserve previously successful dependencies; fail the requested initialization | Caller may retry manually |
| Async capability unavailable | Async API is called before initialization | Async capability access check | Return a `CoreAppError` indicating the capability is not initialized | No implicit initialization or fallback |
| Static construction failure | `core()` invokes a fallible system operation that does not return `Ok` | Static construction boundary | Panic | Process-level failure |

## Module Responsibilities

| Module | Responsibility in This Feature | Depends On | Produces |
| :--- | :--- | :--- | :--- |
| Core API | Expose `core()` and module initialization methods | `PlatformCore` | Static core reference / initialization result |
| PlatformCore | Own process-lifetime core state, guards, and initialized module handles | Core Lifecycle | Process-wide core services |
| Core Lifecycle | Provide dependency ordering and single-flight initialization behavior | Module guards | Consistent initialization outcome |
| Async Communication | Initialize shared async communication and create the default internal thread | TBD dependencies | Async communication capability |
| Optional Module | Declare and perform its own initialization | Its declared dependencies | Initialized module service |

## Interface Contracts

| Interface | Producer | Consumer | Input | Output | Error Contract | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `scap_core::core()` | Core API | Host Application | None | `&'static PlatformCore` | Panic only on static-construction failure | Process-wide singleton entry |
| `PlatformCore::initialize_async_communication()` | Core API | Host Application | None | `CoreAppResult<&'static PlatformCore>` | Module-specific `InitializationFailure` | Enables async communication and starts one internal thread by default |
| `PlatformCore::initialize_configuration_management()` | Core API | Host Application | None | `CoreAppResult<&'static PlatformCore>` | `CoreAppError::ConfigurationManagement::InitializationFailure` | Exact module dependency set: TBD |
| `PlatformCore::initialize_<module>()` | Core API | Host Application | Module-specific options, if required | `CoreAppResult<&'static PlatformCore>` | Module-specific `InitializationFailure` | General contract for optional modules |

## State Management

The public contract does not expose a module lifecycle state enum. Internally, a synchronization primitive represents whether the module has not yet been initialized or has completed initialization. In-progress coordination is owned by that primitive.

| State | Owner | Entry Condition | Exit Condition | Observers/Dependents |
| :--- | :--- | :--- | :--- | :--- |
| Not initialized | Module guard | Static core exists, or previous attempt failed | Explicit initialization succeeds | Initialization caller |
| Initialization in progress | Module guard | One caller starts a manual initialization attempt | Success or failure | Concurrent callers |
| Initialized | Module guard | Initialization completed successfully | No exit in this design; shutdown is TBD | Core consumers |

```mermaid
stateDiagram-v2
    [*] --> NotInitialized
    NotInitialized --> InitializationInProgress: explicit initialize call
    InitializationInProgress --> Initialized: success
    InitializationInProgress --> NotInitialized: failure; manual retry remains possible
    Initialized --> Initialized: repeated initialization call
```

## Persistent Data

| Data Item | Owner Module | Storage | Read/Write Pattern | Migration/Retention | Constraints |
| :--- | :--- | :--- | :--- | :--- | :--- |
| No new persistent data | N/A | N/A | N/A | N/A | Initialization state is process-lifetime and remains in memory |

## Error Handling

| Scenario | Error Code/Type | Source Module | Detection Point | Handling Strategy | User Feedback |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Core static construction failure | Panic boundary | Core API | `core()` construction | Panic; not a `CoreAppResult` path | Fatal process failure |
| Async communication initialization failure | Module-specific `InitializationFailure` | Async Communication | Initialization method | No automatic retry; preserve completed dependencies | Returned `CoreAppError` |
| Configuration initialization failure | `CoreConfigurationManagementError::InitializationFailure` | Configuration Management | Initialization method | No automatic retry; preserve completed dependencies | Returned `CoreAppError` |
| Other module initialization failure | Module-specific `InitializationFailure` | Target Module | Initialization method | No automatic retry; preserve completed dependencies | Returned `CoreAppError` |
| Async API before initialization | TBD | Async Communication | Capability access | Fail with `CoreAppError`; do not initialize implicitly | Caller-visible error |

## Asynchronous and Time-Critical Behavior

| Operation | Execution Model | Trigger | Deadline/Timeout | Progress | Cancellation/Retry |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Static core construction | Synchronous | First `core()` call | None specified | None | No retry |
| Module initialization | Synchronous from caller perspective | Explicit `initialize_*` call | TBD | None specified | Manual retry after failure |
| Async communication dispatch | Internal thread | Successful `initialize_async_communication()` | TBD | TBD | TBD |

## Frontend Behavior

No direct frontend behavior is introduced. View components consume the initialized core through their existing core-facing contracts.

## Hardware and Embedded Constraints

Not applicable. SCAP core initialization targets Windows, macOS, and Linux application processes.

## Security and Permission Requirements

| Operation | Required Permission/Trust Boundary | Validation | Audit/Logging |
| :--- | :--- | :--- | :--- |
| `core()` | Host application process boundary | N/A | TBD |
| `initialize_*` | Caller has linked-process access to core | Module-specific validation: TBD | TBD |
| Async communication publish | Existing external publish permission policy | Existing permission validation | TBD |

## Observability

| Signal | Name | Producer | Trigger | Purpose | Sampling/Retention |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Log | TBD | Core Lifecycle | Initialization success/failure | Diagnose initialization | TBD |
| Metric | TBD | Async Communication | Thread start | Confirm async capability availability | TBD |

## Architecture and Module Change Impact

| Document | Change Type | Added/Modified Definition | Impacted Modules | Confirmation |
| :--- | :--- | :--- | :--- | :--- |
| `docs/design/arch/architecture.md` | Add | Process singleton and optional initialization rule | Core API, PlatformCore | Confirmed |
| `docs/design/arch/definition.md` | Add | `core()` and `initialize_*` interface contracts | Core API | Confirmed |
| `docs/design/arch/communication.md` | Update | Unified async communication initialization boundary | Async Communication | Confirmed |
| `docs/design/arch/decision.md` | Add | Initialization lifecycle decisions | Core | Confirmed |
| Module design documents | TBD | No module design documents exist yet | Target modules | TBD |

## Global Architecture Synchronization Checklist

### Is synchronization required?

- [ ] No
- [x] Yes

### Trigger conditions hit

- [x] Reusable common component introduced
- [x] New global enum/error code/event/shared contract introduced
- [ ] Linker script / interrupt vector table / RTOS global configuration changed
- [ ] Other architecture-level trigger

### Documents to synchronize

| Document Path | Change Type | Items to Add/Update | Draft Content Ready | User Confirmed |
| :--- | :--- | :--- | :--- | :--- |
| `docs/design/arch/architecture.md` | Update | Core initialization lifecycle and module-extension rule | Yes | Yes |
| `docs/design/arch/definition.md` | Update | Global core entry and initialization signatures | Yes | Yes |
| `docs/design/arch/communication.md` | Update | Unified `initialize_async_communication()` behavior | Yes | Yes |
| `docs/design/arch/decision.md` | Add | Core initialization decisions | Yes | Yes |

## Risks and Open Questions

- Shutdown and restart behavior remain TBD.
- Async communication deadline, cancellation, queue, and external transport behavior remain TBD.
- Initialization timeout policy is not defined.
- The global static singleton does not support multiple core instances in one process.

## Appendix - Decision Records

- Q: What is the global core entry contract?
  A: `scap_core::core() -> &'static PlatformCore`.
- Q: Is optional module initialization eager or lazy?
  A: Lazy and explicit through `initialize_*` methods.
- Q: What is repeated initialization behavior?
  A: Idempotent success.
- Q: How are concurrent initializations coordinated?
  A: Single-flight; one attempt executes and waiting callers share the result.
- Q: Is failed initialization retried automatically?
  A: No. The user must call the initialization method again.
- Q: What happens to successfully initialized dependencies after a target-module failure?
  A: They remain initialized.
- Q: What happens when async APIs are called before async communication initialization?
  A: Return an explicit `CoreAppError`; no synchronous fallback or implicit initialization.
- Q: Who owns the asynchronous communication thread?
  A: `PlatformCore`.
- Q: Does `initialize_async_communication()` distinguish internal and external communication?
  A: No. It initializes both capabilities; external transport details remain TBD.

## To be Discussed

- shutdown/reinitialize lifecycle.
- Async communication queueing, transport, timeout, cancellation, and retry policy.
- Concrete string error-code registry entries for initialization errors.

## Acceptance Checklist

- [x] Normal and exceptional flows are documented.
- [x] Success, failure, repeated invocation, and manual retry outcomes are covered.
- [x] All involved modules and vertical cross-module responsibilities are identified.
- [x] Interface, state, persistence, and error contracts are confirmed within the current scope.
- [x] Architecture/module change impacts are explicitly recorded.
- [x] Current-scope acceptance criteria are measurable.
- [ ] Shutdown/reinitialize behavior is defined.
- [ ] Async communication timeout, cancellation, and queue behavior are defined.

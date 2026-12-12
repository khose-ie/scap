---
name: "communication"
description: "Communication design documentation for SCAP."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-10"
---

# SCAP Communication Design

## Communication Overview

SCAP 当前确认的通信策略为：

- core 内部采用“同步直调为主 + 异步事件总线为辅”；
- EventBusService 是 core 内建服务；
- 调用 `PlatformCore::initialize_async_communication()` 后，内部与外部异步通信能力同时开启；
- 异步通信默认创建一个内部线程，并由 `PlatformCore` 持有；
- 异步通信未初始化时，异步 API 返回明确错误，不隐式初始化或降级为同步调用；
- 对上层 app 默认开放 subscribe；
- app 的 publish 受权限策略控制；
- 跨 app 消息属于可选能力（External Bus）。

## Communication Matrix

| Source Component | Target Component | Communication Type | Protocol/Mechanism | Trigger | Direction |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Host App | Core API | Sync | In-process Rust API | 调用 core 功能 | Single |
| View Adapter (Slint) | Core API | Sync | Typed command/query | UI 动作提交 | Single |
| Core Service | Core Service | Sync | Direct interface call | 用例编排协作 | Single |
| Core Service | Internal Event Bus | Async | Publish/Subscribe | 状态变更通知 | Broadcast |
| App | External Event Bus (optional) | Async | TBD | 跨 app 消息 | TBD |

## Communication Protocols

| Protocol/Mechanism | Scope | Transport | Serialization | Reliability Strategy | Rationale |
| :--- | :--- | :--- | :--- | :--- | :--- |
| In-process Rust API | In-process | Function call | Rust types | Result + CoreAppError | 已确认 |
| Internal Event Bus | In-process | TBD | TBD | TBD | 已确认“存在内部总线” |
| External Event Bus (optional) | Cross-app | TBD | TBD | TBD | 已确认“可选能力” |

## Interface Signatures

| Interface Name | Caller | Callee | Input | Output | Timeout | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `Scap` facade API | Host/View/CLI | Core API | typed command/query | `CoreAppResult<T>` | TBD | 已确认 |
| `PlatformCore::initialize_async_communication()` | Host App | Async Communication | None | `CoreAppResult<&'static PlatformCore>` | TBD | 同时开启内部与外部异步能力，默认创建一个内部线程 |
| `EventBus::subscribe(...)` | Host/App/Core modules | EventBus service | topic/filter | subscription handle | TBD | 已确认对上开放订阅 |
| `EventBus::publish(...)` | Core / authorized app | EventBus service | event payload | `CoreAppResult<()>` | TBD | publish 受权限控制 |

## Message and Event Definitions

| Name | Kind | Producer | Consumer | Schema/Fields | Ordering | Delivery Guarantee |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `config.changed` | Event | Config service | subscribers | TBD | TBD | TBD |
| `plugin.lifecycle` | Event | Plugin runtime | subscribers | TBD | TBD | TBD |
| `app.message.*` | Message | App | App | TBD | TBD | TBD |

## Error Handling in Communication

| Error Category | Typical Cause | Detection | Recovery Strategy | User Impact |
| :--- | :--- | :--- | :--- | :--- |
| Permission Denied | 未授权 publish | policy check | deny + return CoreAppError | 操作拒绝 |
| Timeout | TBD | TBD | TBD | TBD |
| Transport Error | TBD | TBD | TBD | TBD |
| Validation Error | TBD | TBD | TBD | TBD |

## Communication Security

| Security Topic | Requirement | Implementation |
| :--- | :--- | :--- |
| Authentication | TBD | TBD |
| Authorization | publish 受权限策略控制 | manifest + policy + user consent |
| Encryption | TBD | TBD |
| Integrity | TBD | TBD |

## Communication Performance and Scalability

| Metric | Target | Current Strategy | Capacity Limit | Optimization Plan |
| :--- | :--- | :--- | :--- | :--- |
| Command latency | TBD | In-process API | TBD | TBD |
| Event throughput | TBD | Internal Event Bus | TBD | TBD |
| Cross-app messaging | TBD | External Bus (optional) | TBD | TBD |

## Communication Maintainability and Observability

| Aspect | Strategy |
| :--- | :--- |
| Logging and Tracing | TBD |
| Monitoring and Alerts | TBD |
| Backward Compatibility | SemVer + capability negotiation（已确认） |
| Change Management | 记录到 `decision.md`（已确认） |

## To be Discussed

- 异步通信线程的具体运行时模型、队列、timeout 与 cancellation。
- EventBus 投递语义（at-most-once / at-least-once / 顺序粒度）。
- 外部总线适配技术方案（IPC/broker）与启用门槛。
- topic 命名规范与命名空间隔离规则。
- 事件 schema 版本化和兼容细则。

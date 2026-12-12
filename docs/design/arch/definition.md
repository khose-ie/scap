---
name: "definition"
description: "Common definition documentation for SCAP."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-10"
---

# SCAP Common Definition

## Errors

当前已确认：

- 全系统采用统一错误模式：`CoreAppResult<T> = Result<T, CoreAppError>`。
- 统一模块错误接口：`CoreModuleError`。
- 错误码采用全大写字符串（`code()` 返回 `&'static str`）。
- 新增模块若存在模块特有错误（不止 `CoreAppError::Common`），必须定义该模块专属错误类型、实现 `CoreModuleError`，并在 `CoreAppError` 中新增对应枚举变体。

| Error Type | Description |
| :--- | :--- |
| `CoreModuleError` | 模块错误统一接口：`code/message/description` |
| `CoreAppError` | 聚合枚举：按 core 模块归一化错误类型 |
| `CoreAppResult<T>` | 统一结果类型别名 |

`CoreModuleError` 方法语义：

- `code()`：返回全大写字符串错误码（`&'static str`）。
- `message()`：内部使用消息。
- `description()`：外部使用描述。

## Interfaces

当前已确认接口边界：

| Interface | Description |
| :--- | :--- |
| `Scap` facade | core 统一对外入口 |
| `Scap::config()` | 配置能力入口 |
| `scap_core::core()` | 返回进程内唯一的 `&'static PlatformCore` |
| `PlatformCore::initialize_async_communication()` | 按需初始化异步通信，并返回 `CoreAppResult<&'static PlatformCore>` |
| `PlatformCore::initialize_<module>()` | 按需初始化可选 core 模块，并返回 `CoreAppResult<&'static PlatformCore>` |
| command/query contract | view 与 core 的类型化命令/查询契约 |
| event stream contract | view 与 core 的事件流契约 |
| EventBus subscribe | 对上层 app 开放 |
| EventBus publish | 受权限策略控制 |

## Data Structures

| Structure | Description |
| :--- | :--- |
| `CoreAppError` | 枚举聚合各模块错误（如 `Common(...)`、`Configuration(...)`） |
| `CoreModuleError` | trait：`code/message/description` |
| `Scope` | 配置作用域概念（具体结构 TBD） |
| `ConfigKey` | 配置键概念（具体规则 TBD） |
| `ConfigValue` | 配置值概念（具体类型系统 TBD） |
| `Event` | 事件概念（具体 schema TBD） |

## To be Discussed

- 各模块字符串错误码命名规范与注册表细则。
- command/query 统一签名细节。
- 事件对象标准字段与版本兼容规则。
- 配置值类型系统与序列化边界。
- `PlatformCore` shutdown/reinitialize 生命周期。
- 各模块字符串错误码具体注册值。

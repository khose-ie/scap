---
name: "definition"
description: "Common definition documentation for SCAP."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-06"
---

# SCAP Common Definition

## Errors

当前已确认：

- 全系统采用统一错误模式：`Result<T, AppError>`。

| Error Type | Description |
| :--- | :--- |
| `AppError` | 统一错误类型（细分枚举 TBD） |

## Interfaces

当前已确认接口边界：

| Interface | Description |
| :--- | :--- |
| `Scap` facade | core 统一对外入口 |
| `Scap::config()` | 配置能力入口 |
| command/query contract | view 与 core 的类型化命令/查询契约 |
| event stream contract | view 与 core 的事件流契约 |
| EventBus subscribe | 对上层 app 开放 |
| EventBus publish | 受权限策略控制 |

## Data Structures

| Structure | Description |
| :--- | :--- |
| `Scope` | 配置作用域概念（具体结构 TBD） |
| `ConfigKey` | 配置键概念（具体规则 TBD） |
| `ConfigValue` | 配置值概念（具体类型系统 TBD） |
| `Event` | 事件概念（具体 schema TBD） |

## To be Discussed

- `AppError` 子类型及错误码规范。
- command/query 统一签名细节。
- 事件对象标准字段与版本兼容规则。
- 配置值类型系统与序列化边界。

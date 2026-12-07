---
name: "architecture"
description: "Architecture design for SCAP (Simple Common Application Platform)."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-07"
---

# SCAP Architecture Design

本文档定义 SCAP（Simple Common Application Platform）的系统级架构，用于统一后续功能设计、模块设计与实现边界。

## Product Overview

SCAP 是一个面向桌面应用与 CLI 应用的通用平台框架。其核心目标是：通过一个纯 Rust 的 core，为不同上层形态（桌面 UI、CLI、插件）提供一致、可扩展、可演进的基础能力。

### Product Purpose and Target Users

- **目的**：降低重复建设成本，沉淀可复用的基础能力与插件机制。
- **目标用户**：
  - 使用 Rust 构建桌面工具的开发者；
  - 需要同时支持 GUI 与 CLI 的应用团队；
  - 需要可扩展插件生态的平台开发者。

### Usage Scenarios:

- 基于 Slint 的跨平台桌面工具开发（V1）。
- 基于同一 core 的 CLI 工具开发（无 UI 依赖）。
- 通过插件扩展命令、动作、后台任务、事件订阅。
- 跨应用消息协作（按需启用外部事件总线）。

### Scope and Boundaries

- **包含范围**：
  - `core` 能力层（配置、持久化、缓存、日志、插件与权限、任务运行时、事件总线等）；
  - `view` 适配层（先 Slint，后续扩展其他前端技术）；
  - 打包发布与升级的架构约束。
- **不包含范围（V1）**：
  - 完整全局搜索索引引擎（延后至 V2）；
  - 固定多进程架构（按能力模块逐项决策）。

## Hardware Architecture

SCAP 面向通用桌面与服务器级 OS 环境，不依赖专用 PCB 或嵌入式硬件架构。本章不展开硬件细节。

## Network Architecture

SCAP 网络拓扑以本地运行为主：

- 默认单机部署（桌面/CLI）；
- 与外部网络服务的通信由 `core` 的网络能力模块统一抽象；
- 跨应用消息场景可选启用本机 IPC/Broker 适配。

## Software Architecture

### Framework Style

SCAP 采用：

- **前后端分离**（core 与 view 分离）；
- **插件优先**（插件作为一等扩展机制）；
- **多运行时适配**（Slint 起步，后续可扩展 Tauri/Flutter/.NET/Swift）；
- **Host-initialized Core**（宿主在主函数初始化 core）。

### Framework Layers

SCAP 总体由两层组成：`core` 与 `view`。其中 `core` 为单 crate（`scap-core`），内部采用四层架构。

| Layer | Name | Responsibility |
| :---- | :--- | :------------- |
| L4 | API Layer | 对外稳定契约：`Scap` 门面、能力入口、错误边界 |
| L3 | Service Layer | 业务编排与规则：application + domain + ports |
| L2 | Middleware Layer | adapters：封装第三方库/OS 接口，实现 ports |
| L1 | Platform Layer | OS 与开源依赖本体（具体依赖清单 TBD） |

| Software/Module | Description | Layer |
| :--- | :--- | :--- |
| `scap-core` API | 对外入口与能力聚合 | L4 |
| `scap-core` services | 用例编排、领域规则、抽象端口 | L3 |
| `scap-core` adapters | 文件/编解码/网络/存储等实现适配 | L2 |
| OS + OSS stack | 平台系统能力与第三方库 | L1 |
| `scap-view-api` | UI 层通用契约（命令/查询/事件流） | 外围层 |
| `scap-view-slint` | Slint 适配与开箱 UI 组件（V1） | 外围层 |

### Framework Communication 

#### Module Communication Methods

SCAP 采用混合通信模式：

- **同步直调为主**：命令/查询路径（强一致、需要返回值）。
- **异步事件为辅**：状态变化通知、解耦扩展、非阻塞协作。

| Communication Type | Applicable Scenario | Usage Pattern | Example |
| :--- | :--- | :--- | :--- |
| Synchronous Call | 核心用例执行 | API -> Service trait 调用 | 设置配置项并立即返回结果 |
| Asynchronous Event | 模块解耦通知 | Event Bus publish/subscribe | 配置变更后通知缓存/插件 |
| Optional IPC | 跨进程或跨 app | IPC/Broker adapter | 外部 app 间消息 |

#### Data Stream and Channels

| Channel | Data Direction | Data Type | Heartbeat | Description |
| :--- | :--- | :--- | :--- | :--- |
| Internal Event Bus | Broadcast | Domain events | NA | core 内部模块协作 |
| External Event Bus (optional) | Dual/Broadcast | App events/messages | Configurable | app 间消息协作 |
| Core API Call Path | Single | Command/Query | NA | 宿主调用 core 能力 |

### Modules

以下模块为架构级定义（具体实现拆分在模块设计文档中展开）：

- **Config Management**
- **Persistence Management**
- **Cache Management**
- **Logging**
- **Plugin Runtime & Permission**
- **Task/Thread Runtime**
- **Event Bus**
- **Network Connectivity**
- **File IO & Watch**
- **Global Undo/Redo**
- **Global Search**（V2 完整能力）
- **OS Service Management**
- **Update & Packaging Metadata**

### Technical Stack Overview

| Components | Technology Choice | Version | Reason |
| :--- | :--- | :--- | :--- |
| Frontend (V1) | Slint | TBD | 跨平台、Rust 友好、适合桌面工具 |
| Backend/Core | Rust | stable | 安全、性能、生态完整 |
| Communication | Typed command/query + event stream | - | 统一契约，兼顾同步与解耦 |
| Data Storage | SQLite + file-based blobs | TBD | 跨平台、轻量、本地优先 |
| Build & Packaging | Cargo + platform packaging pipeline | TBD | 跨平台构建与发布 |
| Logging System | TBD | TBD | TBD |

## Error Handling Strategies

- **统一错误类型**：全局采用 `CoreAppResult<T> = Result<T, CoreAppError>`。
- **错误传播**：沿 API 边界向上返回，避免静默吞错。
- **用户可见错误**：由 view/app 层转换为可读提示。
- **系统错误**：结构化日志记录，支持诊断追踪。
- **致命错误**：按宿主策略处理（退出、重启、告警）。
- **模块扩展规则**：新增模块若存在模块特有错误（不止 `CoreAppError::Common`），必须新增模块专属错误类型并实现 `CoreModuleError`，同时在 `CoreAppError` 中新增对应枚举变体。

## Observability and Diagnostics

- **Logging**：TBD
- **Crash Reporting**：TBD
- **Performance Monitoring**：TBD

## Non-functional Requirements Fulfillment

| Category | Requirement Metric | Implementation Approach |
| :--- | :--- | :--- |
| Cross-platform | Windows/macOS/Linux | 统一 Rust core + 平台适配层 |
| Extensibility | 插件可持续扩展 | Manifest + capability 模型 |
| Stability | API 兼容可控 | SemVer + capability negotiation |
| Security | 插件能力受控 | manifest 声明 + 用户授权 + policy |
| Offline Availability | 本地核心能力可离线 | SQLite + 本地文件持久化 |
| Update Strategy | 宿主与插件可独立升级 | Host updater + plugin channel |

## To be Discussed

- core 能力模块的精确边界和依赖图。
- EventBus 投递语义、事件 schema 与版本策略。
- 持久化物理 schema、迁移与备份恢复策略。
- 观测指标体系与性能目标阈值。

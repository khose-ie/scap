---
name: "decisions"
description: "Architecture decision records for SCAP."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-10"
---

# Architecture Decisions Documentation

- Q: SCAP 的总体架构风格是什么？
  A: 前后端分离 + 插件优先 + 多运行时适配。

- Q: core 与 view 的边界如何划分？
  A: `core` 提供通用能力与服务；`view` 提供前端框架适配、UI 组件与窗口管理。CLI 直接复用 core，无 view 依赖。

- Q: core 是否拆分多 crate？
  A: 不拆。保持单 crate：`scap-core`，在 crate 内部分层与模块化。

- Q: core 的分层模型是什么？
  A: 四层：API 层 -> Service 层（application + domain + ports）-> Middleware 层（adapters）-> Platform 层（OS/开源依赖）。

- Q: 上层如何调用 core？
  A: Rust API 优先；可选 IPC 边界。view/core 契约采用 typed command/query + event stream。

- Q: Service 层模块如何通信？
  A: 同步直调为主，异步事件总线为辅。

- Q: 事件总线如何设计？
  A: 内建 EventBusService，内部总线用于 core 模块协作；外部总线按需启用用于 app 间消息。对上默认开放 subscribe，publish 受权限策略控制。

- Q: 持久化策略如何选择？
  A: SQLite + 文件存储组合，并通过 repository/ports 抽象屏蔽具体实现。

- Q: 插件运行模型如何选择？
  A: 混合模型：V1 原生动态库优先（in-process），架构预留 out-of-process 与 WASM 扩展。

- Q: 插件权限模型如何定义？
  A: manifest 声明能力 + 用户授权 + policy 文件治理。

- Q: 运行拓扑如何锁定？
  A: 宿主 App 主函数初始化 core（API-first）；是否使用独立线程/进程由具体能力模块按需决策。

- Q: 兼容性策略如何定义？
  A: 严格 SemVer + capability negotiation。

- Q: 搜索能力在 V1 如何处理？
  A: 全局搜索完整索引能力延后至 V2。

- Q: 发布与升级策略如何定义？
  A: 宿主应用升级通道 + 插件独立升级通道并存。

- Q: V1 首阶段范围是什么？
  A: 配置管理、数据持久化管理、缓存管理、日志、插件管理与权限、后台线程管理、窗口管理与基础 UI 组件、打包发布。

- Q: 统一错误结果与错误类型如何定义？
  A: 使用 `CoreAppResult<T> = Result<T, CoreAppError>`；`CoreAppError` 为按 core 模块聚合的枚举（如 `Common(...)`、`Configuration(...)`）；各模块错误类型实现 `CoreModuleError` trait，统一提供 `code/message/description`。

- Q: 错误码格式如何定义？
  A: 不使用 `u32` 数值码作为对外规范，改为全大写字符串错误码（`CoreModuleError::code() -> &'static str`）。

- Q: 新增模块时如何扩展错误体系？
  A: 若新模块存在模块特有错误（不止 `CoreAppError::Common`），必须新增模块专属错误类型并实现 `CoreModuleError`，同时在 `CoreAppError` 中新增该模块对应的枚举变体。

- Q: Core 如何向宿主应用提供进程级入口？
  A: 使用 `scap_core::core() -> &'static PlatformCore`；每个进程只返回同一个静态实例。

- Q: 可选 Core 能力何时初始化？
  A: `core()` 只构造静态骨架；各可选能力由宿主显式调用 `PlatformCore::initialize_*()` 初始化。

- Q: 模块初始化如何处理重复调用与并发调用？
  A: 重复调用幂等返回同一 core 引用；并发调用采用 single-flight，只有一个调用执行初始化，其余调用共享结果。

- Q: 模块初始化失败后如何处理？
  A: 不自动重试，由用户后续显式调用重试；已成功初始化的依赖保持已初始化状态。

- Q: 异步通信能力如何初始化？
  A: 通过 `PlatformCore::initialize_async_communication()` 统一开启内部与外部异步通信能力，默认创建一个由 `PlatformCore` 持有的内部线程。异步能力未初始化时，异步 API 返回明确错误。

- Q: Core shutdown/reinitialize 如何设计？
  A: TBD，后续另行功能设计。

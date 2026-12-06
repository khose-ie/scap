---
name: "configuration"
description: "Configuration documentation for SCAP."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-06"
---

# SCAP Configuration Design

## Configuration Items

| Domain | Description | Typical Examples |
| :-------------- | :----------------------------------------- | :--------------------------------- |
| Runtime | 运行时行为配置 | worker、timeout、queue 等 |
| Connectivity | 连接相关配置 | 外部连接、外部总线开关等 |
| Security | 权限与安全配置 | 插件权限策略、授权策略 |
| Observability | 可观测性配置 | 日志级别、日志位置 |
| Feature Control | 功能开关配置 | 可选能力开关 |

### Runtime

静态配置项：

| Key | Type | Default | Allowed Values/Range | Description |
| :----------- | :------------------------------ | :-------- | :------------------- | :------------ |
| TBD | TBD | TBD | TBD | TBD |

动态配置项：

| Key | Type | Default | Allowed Values/Range | Description |
| :----------- | :------------------------------ | :-------- | :------------------- | :------------ |
| `config.scope` | TBD | TBD | TBD | 已确认存在 scope 模型 |
| `config.key` | TBD | TBD | TBD | 已确认存在 key 模型 |
| `config.flush_policy` | TBD | TBD | TBD | 已确认存在落盘/刷新语义 |

### Connectivity

| Key | Type | Default | Allowed Values/Range | Description |
| :----------- | :------------------------------ | :-------- | :------------------- | :------------ |
| `eventbus.external.enabled` | bool | TBD | `true/false` | 已确认跨 app 外部总线为可选能力 |
| TBD | TBD | TBD | TBD | TBD |

## Configuration Profiles

| Profile | Purpose | Main Differences | Risk Notes |
| :------------- | :-------- | :--------------- | :--------- |
| TBD | TBD | TBD | TBD |

### Profiles-1

| Key | Type | Value | Description |
| :----------- | :------------------------------ | :------ | :------------ |
| TBD | TBD | TBD | TBD |

## To be Discussed

- scope 标准集合与命名规范。
- 配置 schema（类型/约束/版本）设计。
- 配置冲突策略（覆盖/合并/拒绝）。
- 配置文件目录布局与跨平台路径规范。
- 默认编解码格式与多格式支持细则。

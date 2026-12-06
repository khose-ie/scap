---
name: "persistent-data"
description: "Persistent data design documentation for SCAP."
version: "1.0"
created: "2026-12-06"
updated: "2026-12-06"
---

# SCAP Persistent Data Design

## Persistent Data Overview

当前已确认持久化策略：

- 采用 **SQLite + 文件存储** 组合；
- 通过抽象接口隔离具体实现；
- 上层业务模块不直接依赖具体后端。

## Storage Topology

| Storage Name | Type | Scope | Primary Usage | Availability Requirement |
| :--- | :--- | :--- | :--- | :--- |
| SQLite store | SQLite | Local | 结构化持久化数据 | Offline |
| File store | File | Local | 配置/策略等文件化数据 | Offline |

## Data Domain and Ownership

| Data Domain | Owner Module | Description | Upstream Producer | Downstream Consumer |
| :--- | :--- | :--- | :--- | :--- |
| Configuration | Config module | scope 化配置数据 | Host/App/API | core modules |
| Plugin metadata | Plugin module | 插件声明与状态数据 | Plugin manager | Plugin runtime/permission |
| Permission policy | Permission module | 权限策略数据 | User/Admin/policy source | Plugin/EventBus |

## Logical Data Model

| Entity | Key Fields | Relationship | Constraints |
| :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD |

## Physical Schema and File Layout

### Database Schema (if applicable)

| Table/Collection | Purpose | Primary Key | Indexes | Retention Policy |
| :--- | :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD | TBD |

### File-Based Storage (if applicable)

| Path Pattern | Format | Producer | Consumer | Rotation/Retention |
| :--- | :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD | TBD |

## Data Access and Abstraction

| Access Interface | Used By | Backing Store | Transaction Boundary | Caching Policy |
| :--- | :--- | :--- | :--- | :--- |
| Repository/ports abstraction | Service layer | SQLite/File | TBD | TBD |

## Data Consistency and Transaction Strategy

| Scenario | Consistency Requirement | Transaction Strategy | Conflict Handling |
| :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD |

## Data Lifecycle

| Data Type | Create Trigger | Update Trigger | Archive Strategy | Delete Strategy |
| :--- | :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD | TBD |

## Migration and Versioning Strategy

| Change Type | Versioning Rule | Migration Method | Rollback Plan |
| :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD |

## Security and Compliance for Persistent Data

| Security Topic | Requirement | Implementation |
| :--- | :--- | :--- |
| Access Control | 需受权限治理 | TBD |
| Sensitive Data Handling | TBD | TBD |
| Encryption at Rest | TBD | TBD |

## Backup, Recovery, and Disaster Readiness

| Store | Backup Method | Frequency | RPO | RTO | Recovery Verification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD | TBD | TBD |

## Data Quality and Observability

| Signal | Description | Threshold/Expectation | Alerting |
| :--- | :--- | :--- | :--- |
| TBD | TBD | TBD | TBD |

## To be Discussed

- SQLite 与文件各自承载的数据边界。
- 配置默认文件格式与多格式支持细则。
- 目录布局、迁移策略、备份恢复策略。

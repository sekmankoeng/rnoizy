# rnoizy 文档中心

rnoizy 是 [noizy](https://github.com/dwisiswant0/noizy) 的 Rust 重写版本。它常驻桌面系统托盘，把 30 个环境音效嵌入单个可执行文件，支持多个音效同时循环播放。

本文档面向熟悉软件工程、但不熟悉 Rust 的工程师。阅读完需求与架构文档后，可以按详细设计中的 Rust 语言导读理解源码。

## 文档清单

| 文档 | 类型 | 回答的问题 |
|---|---|---|
| [01-requirements.md](01-requirements.md) | 软件需求规格说明书 | 系统要解决什么问题，功能与非功能边界在哪里，如何验收 |
| [02-architecture-design.md](02-architecture-design.md) | 架构设计文档 | 系统由哪些组件组成，组件如何协作，为什么选择这些技术 |
| [03-detailed-design.md](03-detailed-design.md) | 详细设计文档 | 每个模块的数据结构、算法、状态流转、错误处理和 Rust 实现细节 |
| [04-build-deployment.md](04-build-deployment.md) | 构建与部署指南 | 如何编译、安装、运行、配置日志和排障 |
| [05-verification.md](05-verification.md) | 验证与测试报告 | 测了什么，怎么测，结果是什么，还有哪些未验证项 |

## 项目快照

| 项目 | 值 |
|---|---|
| 包名 | `rnoizy` |
| 版本 | `0.1.0` |
| 许可证 | GPL-3.0-or-later |
| 语言与工具链 | Rust 2021 edition，最低 Rust 1.92 |
| 音效数量 | 30 |
| 分类数量 | 10 |
| 源码规模 | 9 个 `.rs` 文件，共 740 行，其中测试 75 行 |
| 独立可执行文件 | `bin/rnoizy`，Linux release 构建约 176 MB |
| 主要依赖 | `tray-icon`、`muda`、`rodio`、`ksni`、`winit`、`signal-hook`、`ctrlc`、`image`、`env_logger`、`anyhow`、`crossbeam-channel` |

## 源码地图

```text
src/
  main.rs              程序入口、日志、横幅、命令行参数分发
  branding.rs          应用名称、版本与描述常量
  catalog.rs           音效元数据、嵌入音频字节与分类表
  audio.rs             音频输出引擎，管理多个循环播放的 Sink
  state.rs             菜单动作分发、播放状态与勾选状态同步
  tray.rs              托盘图标和菜单构建，建立菜单 ID 到动作的映射
  platform/
    mod.rs             平台模块选择
    linux.rs           Linux 与类 Unix 桌面的事件循环和信号处理
    desktop.rs         Windows 与 macOS 的 winit 事件循环
sounds/                30 个 OGG Vorbis 音频文件，编译期嵌入二进制
assets/icon.png        托盘图标，编译期嵌入二进制
```

## 核心术语

| 术语 | 含义 |
|---|---|
| 托盘 | 桌面面板或状态栏中的常驻图标，点击后显示菜单 |
| StatusNotifierItem | Linux 桌面托盘的标准 D-Bus 协议 |
| DBusMenu | Linux 托盘中跨进程传递菜单结构的 D-Bus 协议 |
| KSNI | `tray-icon` 的纯 Rust D-Bus 托盘后端，依赖 `ksni` crate |
| 菜单项勾选状态 | `CheckMenuItem` 的 `checked` 布尔值，表示音效是否开启 |
| Sink | `rodio` 的播放控制句柄，一个 Sink 管理一个独立音源 |
| slug | 音效的英文短标识，例如 `brown-noise`，同时用于匹配音频文件名与菜单 ID |
| 事件循环 | 持续等待并分发菜单事件、信号事件的主循环 |

## 维护约定

- 需求变化时先更新 `01-requirements.md`，再检查架构和测试追溯关系。
- 模块职责、依赖方向或线程模型变化时更新 `02-architecture-design.md`。
- 公开类型、函数签名、状态流转或错误处理变化时更新 `03-detailed-design.md`。
- 构建依赖、安装步骤或运行方式变化时更新 `04-build-deployment.md`。
- 每次验证后把命令、结果和未验证项记录到 `05-verification.md`。

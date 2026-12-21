# 软件需求规格说明书

## 1. 文档信息

| 项目 | 内容 |
|---|---|
| 项目名称 | rnoizy |
| 版本 | 0.1.0 |
| 文档类型 | 软件需求规格说明书（SRS） |
| 上游项目 | noizy（Go 实现） |
| 代码基线 | `c3ee109 feat: rewrite noizy in Rust as rnoizy` |

## 2. 背景与目标

Apple Hearing 的背景音功能提供多种环境音，帮助用户专注、放松或掩盖环境噪声。原项目 noizy 用 Go 实现了类似的跨平台系统托盘工具。

rnoizy 的目标是用 Rust 重写该工具，并保持以下产品行为：

- 作为桌面常驻托盘程序运行，不创建主窗口。
- 把全部环境音效编译进单个可执行文件，运行时不依赖外部音频目录。
- 按分类展示音效，支持多个音效同时循环播放。
- 支持一键停止全部音效、主动退出和系统信号处理。
- 在 Linux、Windows 和 macOS 上提供一致的托盘交互模型。

## 3. 范围

### 3.1 包含范围

- 系统托盘图标与分级菜单。
- 30 个内嵌 OGG Vorbis 音效和 10 个分类。
- 单音效开启、关闭与多音效混音。
- Reset 与 Quit 动作。
- SIGHUP、SIGINT、SIGTERM 信号处理。
- 命令行查询参数 `--list`、`--help`、`--version`。
- 标准错误日志输出。
- Linux 使用纯 Rust D-Bus 托盘后端，Windows 与 macOS 使用 winit 事件循环。

### 3.2 不包含范围

- 图形设置窗口、播放列表编辑或音效收藏。
- 音量调节、均衡器、淡入淡出和单曲循环次数配置。
- 播放状态持久化与开机自启动配置。
- 在线音效下载或网络通信。
- 录音、音频格式转换和用户自定义音效导入。
- 自动更新与崩溃上报。

## 4. 用户与使用场景

### 4.1 目标用户

- 需要长时间播放环境音的桌面用户。
- 需要维护或扩展示例音效列表的开发者。

### 4.2 典型场景

| 场景 | 用户操作 | 系统行为 |
|---|---|---|
| 启动应用 | 执行 `rnoizy` | 创建托盘图标与菜单，初始化音频输出 |
| 播放单个音效 | 点击分类下的音效 | 菜单项变为勾选，音效循环播放 |
| 叠加多个音效 | 继续勾选其他音效 | 新旧音效同时播放，互不打断 |
| 停止单个音效 | 再次点击已勾选音效 | 菜单项取消勾选，对应音效停止 |
| 停止全部音效 | 点击 Reset 或发送 SIGHUP | 所有音效停止，所有勾选状态清零 |
| 退出应用 | 点击 Quit 或发送 SIGINT、SIGTERM | 先停止全部音效，再退出进程 |
| 查询音效列表 | 执行 `rnoizy --list` | 按分类输出 30 个音效及其 slug |

## 5. 功能需求

| 编号 | 需求 | 说明 | 优先级 |
|---|---|---|---|
| FR-01 | 启动并创建托盘 | 正常启动时创建托盘图标、提示文本和标题，并初始化音频设备 | 必须 |
| FR-02 | 展示音效目录 | 菜单包含 10 个分类，每个分类包含原版对应的音效，共 30 项 | 必须 |
| FR-03 | 多音效循环播放 | 每个已勾选音效独立循环播放，多个音效可同时存在 | 必须 |
| FR-04 | 单音效开关 | 点击未勾选音效开始播放并勾选，点击已勾选音效停止并取消勾选 | 必须 |
| FR-05 | 播放失败回滚 | 音频解码或播放失败时记录错误日志，并取消该菜单项勾选 | 必须 |
| FR-06 | Reset | 停止全部音效，并把所有菜单项恢复为未勾选 | 必须 |
| FR-07 | Quit | 停止全部音效，记录退出日志并结束进程 | 必须 |
| FR-08 | 信号处理 | SIGHUP 触发 Reset；SIGINT 与 SIGTERM 触发安全退出 | 必须 |
| FR-09 | 单文件分发 | 音效与图标编译期嵌入可执行文件，运行时不读取 `sounds/` 目录 | 必须 |
| FR-10 | 命令行查询 | 支持 `--list`、`-h`、`--help`、`-V`、`--version` | 应有 |
| FR-11 | 日志输出 | 日志写入标准错误，默认级别为 debug，可通过 `RUST_LOG` 覆盖 | 应有 |
| FR-12 | 跨平台适配 | Linux 走 D-Bus 托盘事件循环，Windows 与 macOS 走 winit 事件循环 | 必须 |
| FR-13 | 菜单文本转义 | 菜单标签中的 `&` 必须转义，避免被 muda 解析为助记符 | 必须 |
| FR-14 | 应用信息展示 | 菜单底部显示应用名与版本，并提供 Reset 和 Quit | 应有 |

## 6. 非功能需求

| 编号 | 类别 | 需求 |
|---|---|---|
| NFR-01 | 可靠性 | 任一音效播放失败不得导致进程崩溃，必须回滚该菜单项状态 |
| NFR-02 | 状态一致性 | 菜单勾选状态必须与 `AudioEngine` 中正在播放的音效集合保持一致 |
| NFR-03 | 性能 | 启动时只初始化解码器与音频设备，不预解码全部音效；解码按需进行 |
| NFR-04 | 资源管理 | 停止音效应及时释放对应 Sink；退出时释放托盘、输出流和全部 Sink |
| NFR-05 | 可移植性 | 平台差异限制在 `src/platform/` 目录，业务模块不包含平台分支 |
| NFR-06 | 可维护性 | 音效目录使用单一注册表，分类只引用 slug，新增音效不需要修改播放逻辑 |
| NFR-07 | 可测试性 | 目录完整性、资源格式和全部音效解码必须有无头自动化测试 |
| NFR-08 | 离线性与隐私 | 程序不发起网络请求，不收集或上传用户数据 |
| NFR-09 | 可观测性 | 启动、播放、停止、重置、退出和错误路径必须输出明确日志 |
| NFR-10 | 安装体积 | 可执行文件包含 30 个音频文件，Linux release 产物约 176 MB，这是嵌入式分发的预期代价 |
| NFR-11 | 许可合规 | 程序代码使用 GPL-3.0-or-later；内嵌音效版权归 Stéphane Pigeon，仅限个人使用 |

## 7. 约束与假设

- 最低 Rust 工具链版本为 1.92，由 `tray-icon 0.28` 和 `muda 0.22` 的 MSRV 决定。
- Linux 构建需要 ALSA 开发库；运行时需要可用的音频输出设备和 StatusNotifier 托盘宿主。
- Windows 与 macOS 的托盘实现依赖系统原生事件循环，代码通过条件编译隔离。
- 内嵌音效来自原项目 noizy，文件名必须与 `catalog.rs` 中的 slug 一一对应。
- 菜单 ID 约定：音效为 `sound:<slug>`，全局动作为 `reset` 和 `quit`。
- 假设同一时刻只有一个 rnoizy 实例在运行，第一版不实现单实例锁。

## 8. 验收标准

| 验收项 | 方法 | 通过条件 |
|---|---|---|
| 分类与音效完整性 | `cargo test` | 所有目录、唯一性和 OGG 测试通过 |
| 全部音效可解码 | `cargo test audio::tests::every_embedded_sound_decodes` | 30 个内嵌音效均能解码出样本 |
| 列表命令 | `rnoizy --list` | 输出 10 个分类和 30 个音效 |
| 版本与帮助 | `rnoizy --help`、`rnoizy --version` | 正常输出并返回 0 |
| 托盘菜单 | 实际启动并通过 D-Bus 读取 DBusMenu | 注册 StatusNotifierItem，存在 30 个可勾选音效项 |
| 播放与状态同步 | 通过 D-Bus 触发音效点击 | 日志记录播放，菜单项 `toggle-state` 变为 1，PipeWire 出现播放流 |
| Reset | 点击 Reset 或发送 SIGHUP | 日志记录停止，所有菜单项 `toggle-state` 回到 0 |
| 退出 | 点击 Quit 或发送 SIGTERM | 记录 `Bye!`，进程正常退出 |
| 菜单转义 | 读取菜单标签 | 显示 `Coastal & Ocean`，不是 `Coastal _ Ocean` 或 `Coastal && Ocean` |

## 9. 需求追溯

| 需求 | 实现位置 | 测试或验证 |
|---|---|---|
| FR-01 | `src/platform/linux.rs`、`src/platform/desktop.rs`、`src/tray.rs`、`src/audio.rs` | 实际启动与 D-Bus 验证 |
| FR-02 | `src/catalog.rs`、`src/tray.rs` | `catalog::tests::*`、D-Bus 菜单检查 |
| FR-03 | `src/audio.rs` | 解码单测、多音效点击日志与 D-Bus 状态检查 |
| FR-04 | `src/state.rs` | 播放与停止点击测试 |
| FR-05 | `src/state.rs::handle_sound` | 代码审查，错误路径回滚菜单勾选 |
| FR-06 | `src/state.rs::reset` | Reset 点击验证，SIGHUP 验证 |
| FR-07 | `src/state.rs::quit` | Quit 点击验证 |
| FR-08 | `src/platform/linux.rs`、`src/platform/desktop.rs` | SIGHUP、SIGTERM 实际验证 |
| FR-09 | `src/catalog.rs`、`src/tray.rs` | `include_bytes!` 编译期嵌入，二进制独立运行 |
| FR-10 | `src/main.rs` | `--list`、`--help`、`--version` 验证 |
| FR-11 | `src/main.rs::init_logging`、各模块日志 | 实际运行日志检查 |
| FR-12 | `src/platform/mod.rs` 与平台模块 | Linux 实测；桌面平台代码审查 |
| FR-13 | `src/tray.rs::menu_label` | `tray::tests::ampersand_is_escaped_for_muda_menus`、D-Bus 标签验证 |
| FR-14 | `src/tray.rs` | D-Bus 菜单布局检查 |

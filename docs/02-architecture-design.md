# 架构设计文档

## 1. 架构目标

rnoizy 是一个单进程、事件驱动的桌面托盘应用。架构围绕四个目标组织：

1. 托盘交互、播放状态和音频控制集中在主线程，避免跨线程共享可变状态。
2. 音效元数据与音频字节集中在一个静态注册表，分类只保存 slug 引用。
3. 平台差异通过条件编译隔离到 `src/platform/`，业务模块保持平台无关。
4. 资源全部编译期嵌入，运行时零外部文件依赖。

## 2. 设计原则

| 原则 | 落地方式 |
|---|---|
| 单一事实来源 | `catalog::SOUNDS` 是音效元数据唯一来源，`catalog::CATEGORIES` 只引用 slug |
| 单向数据流 | 用户事件先映射成 `MenuAction`，再由 `App::handle` 驱动状态变化与音频动作 |
| 状态与视图同步 | 音效是否播放由 `AudioEngine.playing` 管理，菜单勾选由 `CheckMenuItem` 维护，二者在统一入口更新 |
| 主线程所有权 | Linux 主循环与桌面 winit 事件循环都在主线程持有 `App`、托盘图标和菜单句柄 |
| 边界转换 | 外部输入（DBusMenu 事件、系统信号、命令行参数）在边界处转换为内部类型 |
| 编译期资源 | `include_bytes!` 与 `concat!` 把音频和图标嵌入可执行文件，缺失资源直接导致编译失败 |
| 失败可恢复 | 播放错误只回滚当前菜单项勾选状态，不向上抛出导致进程退出 |

## 3. 系统上下文

```mermaid
flowchart LR
    User[桌面用户]
    Host[桌面托盘宿主<br/>StatusNotifier Host / 系统托盘]
    Audio[音频设备<br/>ALSA / PipeWire / CoreAudio / WASAPI]
    OS[操作系统信号<br/>SIGHUP SIGINT SIGTERM]
    App[rnoizy 进程]

    User -->|点击托盘菜单| Host
    Host <-->|StatusNotifierItem / DBusMenu<br/>或原生托盘 API| App
    App -->|输出 PCM 混音| Audio
    OS -->|信号| App
```

系统只有四个外部参与者：用户、托盘宿主、音频设备和操作系统信号。rnoizy 不访问网络，不读写配置文件和业务数据文件。

## 4. 逻辑架构

```mermaid
flowchart TD
    Main[main.rs<br/>入口与 CLI]
    Branding[branding.rs<br/>应用常量]
    Platform[platform/mod.rs<br/>平台选择]
    Linux[platform/linux.rs<br/>D-Bus 托盘主循环]
    Desktop[platform/desktop.rs<br/>winit 主循环]
    Tray[tray.rs<br/>托盘与菜单构建]
    Catalog[catalog.rs<br/>音效注册表与嵌入字节]
    State[state.rs<br/>App 与菜单动作分发]
    Audio[audio.rs<br/>AudioEngine 音频引擎]

    Main --> Branding
    Main --> Catalog
    Main --> Platform
    Platform --> Linux
    Platform --> Desktop
    Linux --> Tray
    Linux --> State
    Linux --> Audio
    Desktop --> Tray
    Desktop --> State
    Desktop --> Audio
    Tray --> Catalog
    Tray --> State
    State --> Catalog
    State --> Audio
    Audio --> Catalog
```

依赖方向保持无环：`main` 只做启动和参数分发，`platform` 组装 `tray`、`state`、`audio`，`state` 协调播放和菜单状态，`audio` 只依赖 `catalog::Sound` 的只读数据。

## 5. 模块职责

| 模块 | 职责 | 对外接口 |
|---|---|---|
| `main.rs` | 初始化日志、打印横幅、解析首个命令行参数、按平台调用 `run`、映射退出码 | `main()` |
| `branding.rs` | 保存应用名称、版本、描述常量 | `APP_NAME`、`APP_VERSION`、`APP_DESCRIPTION` |
| `catalog.rs` | 定义 `Sound` 和 `Category`，嵌入 30 个 OGG 文件，提供按 slug 查询 | `SOUNDS`、`CATEGORIES`、`sound_by_slug()` |
| `tray.rs` | 根据分类表创建菜单结构、菜单 ID 映射和托盘图标 | `build() -> (TrayIcon, MenuBindings)` |
| `state.rs` | 把 `MenuAction` 解释为播放、停止、重置、退出，并同步勾选状态 | `App::new()`、`App::handle()`、`App::reset()`、`App::quit()` |
| `audio.rs` | 打开默认输出设备，按 slug 管理多个 `Sink`，实现循环播放与停止 | `AudioEngine::new()`、`play()`、`stop()`、`stop_all()` |
| `platform/linux.rs` | 等待 DBusMenu 与信号事件，驱动 `App`，负责退出循环 | `run()` |
| `platform/desktop.rs` | 运行 winit 事件循环，转发菜单事件和信号事件 | `run()` |

## 6. 关键流程

### 6.1 启动流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Main as main.rs
    participant Platform as platform::run
    participant Tray as tray::build
    participant Catalog as catalog
    participant Audio as AudioEngine
    participant State as App

    User->>Main: 执行 rnoizy
    Main->>Main: init_logging() / print_banner()
    Main->>Main: handle_cli(args)
    alt 查询参数
        Main-->>User: 输出列表、帮助或版本并退出
    else 正常启动
        Main->>Platform: run()
        Platform->>Tray: build()
        Tray->>Catalog: 遍历 CATEGORIES / SOUNDS
        Tray->>Tray: 创建 Menu、CheckMenuItem、MenuId 映射、TrayIcon
        Platform->>Audio: AudioEngine::new()
        Audio->>Audio: OutputStream::try_default()
        Platform->>State: App::new(audio, check_items)
        Platform->>Platform: 进入事件循环
        Platform->>User: 输出 All set! pid=...
    end
```

启动顺序是固定的：先构建托盘，再打开音频输出，最后创建 `App`。如果托盘创建或音频设备打开失败，`run()` 返回 `Err`，`main()` 记录错误并返回非零退出码。

### 6.2 音效开关流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Host as 托盘宿主
    participant Loop as 平台事件循环
    participant App as App
    participant Item as CheckMenuItem
    participant Audio as AudioEngine

    User->>Host: 点击音效项
    Host->>Loop: MenuEvent，ID 为 sound:音效slug
    Loop->>Loop: menu.actions.get(event.id)
    Loop->>App: handle(MenuAction::Sound(sound))
    App->>Item: is_checked()
    alt 已勾选，说明刚才被切换为开启
        App->>Audio: play(sound)
        Audio->>Audio: stop(slug) 防御性清理
        Audio->>Audio: Decoder::new_vorbis(data)
        Audio->>Audio: Sink::try_new(handle) + repeat_infinite()
        Audio-->>App: Ok 或 Err
        alt 播放失败
            App->>Item: set_checked(false)
        end
    else 未勾选，说明刚才被切换为关闭
        App->>Audio: stop(slug)
        Audio->>Audio: remove(slug) + sink.stop()
    end
```

这里有一个关键约定：muda 的 `CheckMenuItem` 在触发点击事件前已经翻转了自身勾选状态，并同步到平台背景对象和 DBusMenu 快照。因此 `App::handle_sound` 读取到的是**切换后的新状态**。新状态为真时播放，为假时停止。这样事件处理是幂等的，不需要自己再翻转一次勾选。

### 6.3 Reset 与 Quit 流程

```mermaid
flowchart TD
    ResetEvent[Reset 事件<br/>菜单或 SIGHUP] --> StopAll[AudioEngine::stop_all<br/>drain playing 并停止每个 Sink]
    StopAll --> Uncheck[遍历 check_items<br/>已勾选项 set_checked false]
    Uncheck --> DoneReset[状态全部归零]

    QuitEvent[Quit 事件<br/>菜单或 SIGINT/SIGTERM] --> ResetPath[执行 Reset 流程]
    ResetPath --> LogBye[记录 Bye!]
    LogBye --> Exit[退出事件循环或事件循环 exit]
```

Linux 下 `App::handle(MenuAction::Quit)` 返回 `true`，主循环 `break`。桌面平台下 `handle_menu` 返回 `true` 后调用 `event_loop.exit()`。信号线程只发送带类型的消息或事件，不直接触碰菜单和音频对象。

### 6.4 信号处理流程

- Linux：主线程启动后创建一个命名线程 `rnoizy-signals`，使用 `signal-hook` 监听 SIGHUP、SIGINT、SIGTERM。线程把 `(signal, SignalAction)` 发送到 `crossbeam_channel`，主循环通过 `select!` 与菜单事件统一消费。
- macOS：winit 事件循环的 `EventLoopProxy` 负责转发，Unix 信号线程发送 `UserEvent::Reset` 或 `UserEvent::Quit`。
- Windows：使用 `ctrlc` 注册控制台中断处理，发送 `UserEvent::Quit`。

## 7. 并发与线程模型

| 线程或执行上下文 | 责任 | 持有状态 |
|---|---|---|
| 主线程（UI 事件循环） | 处理菜单事件、信号消息、更新菜单、调用音频引擎 | `TrayIcon`、`App`、`CheckMenuItem`、`AudioEngine` |
| Linux 信号线程 | 阻塞读取 Unix 信号并发送通道消息 | 仅持有 `signal_tx` 与 `Signals` |
| 平台托盘内部线程 | `tray-icon` 的 ksni 后端在后台运行 D-Bus 服务并维护菜单快照 | crate 内部状态，不向业务模块暴露 |
| 音频回调线程 | `rodio` 与 `cpal` 在音频设备回调中混音并输出 PCM | crate 内部音频缓冲与混音器 |

共享策略如下：

- 业务层没有共享可变状态，也没有业务层互斥锁。
- 菜单事件由 `muda::MenuEvent::receiver()` 的全局通道传递，Linux 主循环直接从该通道读取。
- 桌面平台通过 `MenuEvent::set_event_handler` 把事件转成 `winit` 的用户事件，保证所有菜单状态更新仍发生在主线程。
- 音效数据是 `&'static [u8]` 只读切片，可在多线程间安全共享，不存在拷贝和写竞争。

## 8. 状态模型

业务状态不是一组散落的布尔变量，而是由三类结构共同表达：

| 结构 | 表达的状态 | 所有者 |
|---|---|---|
| `HashMap<&'static str, Sink>` | 当前正在播放的音效集合，键为 slug | `AudioEngine` |
| `HashMap<&'static str, CheckMenuItem>` | 菜单项的勾选状态，键为 slug | `App` |
| `HashMap<MenuId, MenuAction>` | 菜单 ID 到语义动作的映射 | 平台事件循环 |

核心不变量：

1. 对每个音效，菜单项 `is_checked() == true` 当且仅当该音效正在播放。
2. 播放失败时，`play()` 不向 `playing` 插入 Sink，`App` 立即把菜单项设回未勾选，恢复不变量。
3. Reset 同时清空 `playing` 和所有勾选状态，幂等。
4. 重复调用 `play(slug)` 会先停止旧 Sink，不会产生同一 slug 的重复播放。

单个音效的显式状态机：

```mermaid
stateDiagram-v2
    [*] --> Stopped
    Stopped --> Playing: 菜单项切换为已勾选 / play 成功
    Stopped --> Stopped: 菜单项切换为已勾选 / play 失败并回滚勾选
    Playing --> Stopped: 菜单项取消勾选 / stop(slug)
    Playing --> Stopped: Reset 或 Quit / stop_all()
    Playing --> Playing: play(slug) 内部防御性重启
```

## 9. 数据设计

### 9.1 静态音效目录

```rust
pub struct Sound {
    pub slug: &'static str,
    pub title: &'static str,
    pub data: &'static [u8],
}

pub struct Category {
    pub name: &'static str,
    pub sounds: &'static [&'static str],
}
```

- `slug` 是小写连字符标识，与 `sounds/<slug>.ogg` 文件名一致。
- `title` 是菜单展示名称。
- `data` 是 `include_bytes!` 嵌入的 OGG 原始字节，编译后位于只读段。
- 分类只保存 slug 数组，避免标题与文件信息重复定义。
- 30 个音效按原版顺序分成 10 类，共 172 MB 源文件。

### 9.2 菜单 ID 协议

| 菜单 ID | 对应 `MenuAction` | 产生位置 |
|---|---|---|
| `sound:<slug>` | `MenuAction::Sound(&'static Sound)` | `tray::build` 为每个音效生成 |
| `reset` | `MenuAction::Reset` | 全局 Reset 项 |
| `quit` | `MenuAction::Quit` | 全局 Quit 项 |

`MenuId` 是字符串包装类型，可哈希，作为 `HashMap` 键映射到强类型动作。平台循环只负责查表，不解析动作细节。

### 9.3 资源嵌入

- 音频路径由 `concat!("../sounds/", $slug, ".ogg")` 在编译期展开。
- 图标通过 `include_bytes!("../assets/icon.png")` 嵌入，运行时由 `image` crate 解码成 RGBA，再传给 `tray_icon::Icon::from_rgba`。
- 文件缺失、slug 写错或路径错误会在编译期报错，不会推迟到运行期。

## 10. 平台适配设计

| 平台 | 入口模块 | 托盘后端 | 事件循环 | 信号处理 |
|---|---|---|---|---|
| Linux、BSD 等非 Windows、非 macOS 系统 | `platform/linux.rs` | `tray-icon` 的 `ksni` 后端，通过 D-Bus StatusNotifierItem 和 DBusMenu 暴露 | 主线程阻塞在 `crossbeam_channel::select!` | `signal-hook` 线程 + 通道 |
| macOS | `platform/desktop.rs` | `tray-icon` 原生 macOS 后端 | `winit` 0.30 `ApplicationHandler` | `signal-hook` 线程 + `EventLoopProxy` |
| Windows | `platform/desktop.rs` | `tray-icon` 原生 Windows 后端 | `winit` 0.30 `ApplicationHandler` | `ctrlc` + `EventLoopProxy` |

平台选择只在 `src/platform/mod.rs` 和 `src/main.rs::run` 使用 `#[cfg(...)]`。`tray.rs`、`state.rs`、`audio.rs`、`catalog.rs` 不包含平台条件编译。

桌面平台必须在事件循环运行后创建托盘。`Desktop::resumed` 是生命周期中的初始化时机，代码在该回调里执行 `start()`，避免 macOS 在事件循环未运行前创建托盘导致全屏行为异常。

Linux 的托盘后端选择 `ksni`，不依赖 GTK 事件循环，因此无需引入 GTK 主循环，也避免了 libappindicator 动态库依赖。

## 11. 技术选型与决策记录

| 决策 | 选择 | 备选 | 理由与代价 |
|---|---|---|---|
| 托盘库 | `tray-icon 0.28` + `muda 0.22` | 继续使用 Go Fyne；使用 GTK 托盘库 | 跨平台统一 API，支持原生菜单项勾选；Linux 需托盘宿主 |
| Linux 后端 | `ksni` feature | 默认 `libappindicator` + GTK | 纯 Rust D-Bus，无需 GTK 事件循环和系统库；依赖 StatusNotifierItem 宿主 |
| 音频库 | `rodio 0.20.1`，仅启用 `vorbis` 特性 | `beep`、`cpal` 手写混音 | 内置 OGG Vorbis 解码与 Sink 混音，减少胶水代码；版本固定在 0.20.1 |
| 事件循环（桌面） | `winit 0.30` | `tao` | 与 `tray-icon` 官方示例一致，用于 Windows 和 macOS 主线程事件循环 |
| 音频解码 | `rodio::Decoder::new_vorbis` + `repeat_infinite` | 预解码成 PCM 缓存 | 按需解码，降低启动时间和常驻内存；代价是每次播放重新初始化解码器 |
| 音频嵌入 | `include_bytes!` + `'static` 切片 | 运行时目录扫描 | 单文件分发，路径错误在编译期暴露；代价是二进制体积约 176 MB |
| 错误处理 | `anyhow::Result` + `Context` | 自定义错误枚举 | 边界层快速附带上下文，代码量低；库内部未区分细粒度错误类型 |
| 日志 | `log` + `env_logger` | `tracing` | 需求只有简单 stderr 日志，`env_logger` 依赖小，支持 `RUST_LOG` |
| 信号 | `signal-hook`（Unix）、`ctrlc`（Windows） | 自写信号处理 | 标准库无跨平台信号 API，crate 封装安全迭代器与回调 |
| 菜单标签转义 | 将 `&` 替换为 `&&` | 去掉 `&` | muda 把单个 `&` 当助记符，`&&` 才能显示字面量 `&` |

## 12. 质量属性实现

| 质量属性 | 实现手段 |
|---|---|
| 可修改性 | 新增音效只需添加音频文件、在 `SOUNDS` 注册，并在分类中引用 slug |
| 可测试性 | 目录完整性与解码测试不依赖显示器和音频设备 |
| 可靠性 | 播放错误路径回滚勾选；退出路径先停止全部音效再结束事件循环 |
| 性能 | 30 个音效不预解码，Sink 仅存在于正在播放的音效 |
| 安全与隐私 | 无网络权限需求，无文件写入，无动态加载外部代码 |
| 可移植性 | 平台逻辑隔离在 `platform/`，构建依赖按目标平台条件声明 |

## 13. 已知限制与技术债

- Windows 和 macOS 代码路径未在本次 Linux 环境中实际编译和运行，只完成代码审查。
- 没有单实例锁，重复启动会出现多个托盘图标和音频输出流。
- 播放状态不持久化，退出后不会恢复上次勾选的音效。
- 缺少音量控制和淡入淡出，每个 Sink 使用默认音量。
- 音频设备在运行中被热拔插时，后续 `play()` 会返回错误并回滚勾选，但不会自动重建 `OutputStream`。
- 图标解码失败、资源缺失属于编译期或启动期错误，直接终止启动。
- 源仓库包含 172 MB 音频文件，Git 仓库体积较大。
- `main.rs` 的命令行解析是手写首个参数匹配，只支持单个查询参数，不解析组合参数或未知参数的提示。

## 14. 扩展点

| 扩展需求 | 建议落点 |
|---|---|
| 音量控制 | 在 `AudioEngine` 中为每个 Sink 或全局设置音量，菜单增加滑块或预设项 |
| 淡入淡出 | 在 `AudioEngine::play` 与 `stop` 中包一层音量渐变 Source |
| 单实例限制 | 在 `main.rs` 启动前增加文件锁或 D-Bus 单实例检查 |
| 状态持久化 | 新增 `config` 模块，在 `App` 重置或播放时记录勾选集合，启动时恢复 |
| 自定义音效目录 | 将 `catalog::SOUNDS` 从完全静态改为静态内置与运行时索引合并 |
| 更加结构化的 CLI | 将 `main.rs` 的手工匹配替换为 `clap`，并定义 `list`、`version` 子命令 |
| 平台集成测试 | 在 CI 中增加 Windows 和 macOS 构建检查，增加 Linux D-Bus 集成测试脚本 |

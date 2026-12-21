# 详细设计文档

## 1. 文档说明

本文档描述 rnoizy 每个模块的职责、数据结构、关键算法、状态流转、错误处理和测试设计。面向熟悉 Go、C++ 或 Java，但没有 Rust 开发经验的工程师。

建议先阅读本文第 2 节的 Rust 语言速览，再按第 9 节的阅读顺序查看源码。

## 2. Rust 语言速览

### 2.1 模块与可见性

- `mod audio;` 声明子模块，对应 `src/audio.rs`。
- `pub` 表示对外公开。结构体字段也可以单独标记 `pub`。
- `use crate::catalog::Sound;` 从当前 crate 根路径导入类型。`crate` 类似 Go 模块内根包。
- `Cargo.toml` 相当于 `go.mod` 加构建配置，`Cargo.lock` 锁定精确依赖版本。

### 2.2 结构体、枚举与模式匹配

Rust 没有类和继承。数据用 `struct` 表达，互斥状态用 `enum` 表达，行为通过 `impl` 块绑定到类型。

```rust
pub enum MenuAction {
    Sound(&'static Sound),
    Reset,
    Quit,
}
```

`enum` 的每个分支可以携带数据，类似带标签的联合类型。`match` 必须覆盖所有分支，编译器会检查遗漏。

### 2.3 所有权、借用与生命周期

Rust 没有垃圾回收器。每个值有唯一所有者，所有者离开作用域时值自动释放，等价于 C++ RAII 的强制执行版本。

| 写法 | 含义 | 类比 |
|---|---|---|
| `value: T` | 拥有 `T` | Go 中保存对象值 |
| `value: &T` | 不可变借用，只读 | 只读指针或引用 |
| `value: &mut T` | 可变借用，独占写权限 | 非共享可变引用 |
| `'static` | 生命周期覆盖整个程序 | 指向静态数据或全局常量的引用 |

`&'static [u8]` 表示指向程序整个生命周期内有效字节切片的借用。rnoizy 用它表示编译期嵌入的音效数据，不复制、不释放，可在作用域外长期使用。

同一时刻只能有一个可变借用，或者多个不可变借用。这个规则在编译期消除了数据竞争和悬空指针，因此业务层不需要手动加锁。

### 2.4 `Option` 与 `Result`

- `Option<T>` 表示可能有值也可能没有值，对应 `None` 和 `Some(value)`，替代空指针和部分异常场景。
- `Result<T, E>` 表示成功 `Ok(value)` 或失败 `Err(error)`。
- `?` 运算符在失败时提前返回 `Err`，在成功时取出 `Ok` 内部值。
- `anyhow::Result<T>` 是 `Result<T, anyhow::Error>` 的别名。`Context` trait 为底层错误附加字符串上下文，例如 `OutputStream::try_default().context("failed to open audio output device")?`。

### 2.5 Trait 与动态分发

`trait` 类似 Java 接口或 Go 接口，用来描述共享行为。rnoizy 中的例子：

```rust
let menu_box: Box<dyn ContextMenu> = Box::new(menu);
```

`Box<T>` 是堆上唯一所有权指针。`Box<dyn ContextMenu>` 是 trait object，表示任意实现了 `ContextMenu` 的类型，调用时通过虚表分发。`TrayIconBuilder::with_menu` 接受该类型，从而把菜单所有权交给托盘对象。

`ApplicationHandler` 也是 trait，`Desktop` 通过 `impl ApplicationHandler<UserEvent> for Desktop` 实现 winit 回调。

### 2.6 闭包、线程与通道

- `move |event| { ... }` 创建闭包，并把捕获的变量所有权移入闭包。用于把事件循环代理或通道发送端交给其他线程。
- `std::thread::spawn` 创建系统线程。rnoizy 只用独立线程监听 Unix 信号。
- `crossbeam_channel` 提供多生产者单消费者通道。发送方 `Sender` 与接收方 `Receiver` 可跨线程使用，消息传递代替共享内存。

### 2.7 宏

Rust 宏在编译期展开，调用时带感叹号。rnoizy 用到：

| 宏 | 作用 |
|---|---|
| `include_bytes!("../sounds/brook.ogg")` | 把文件原始字节嵌入可执行文件，返回 `&'static [u8]` |
| `concat!("../sounds/", $slug, ".ogg")` | 编译期拼接字符串 |
| `format!("sound:{slug}")` | 运行时格式化字符串，返回 `String` |
| `env!("CARGO_PKG_VERSION")` | 读取 Cargo 包版本到编译期常量 |
| `macro_rules! embedded_sound` | 自定义宏，生成 `Sound` 结构体字面量 |
| `select!` | `crossbeam_channel` 提供的多通道阻塞选择宏 |

### 2.8 条件编译与资源释放

- `#[cfg(any(windows, target_os = "macos"))]` 只在目标平台匹配时编译对应模块或代码。
- `#[cfg(test)]` 只在 `cargo test` 时编译测试模块，不进入发布二进制。
- 实现了 `Drop` trait 的值在离开作用域时自动执行清理。`TrayIcon`、`OutputStream`、`Sink` 都依赖这一机制释放系统资源。
- 字段名以下划线开头（如 `_stream`、`_tray_icon`）告诉编译器该字段有意不直接读取，但它仍然被结构体持有，不会提前释放。

## 3. 入口模块 `src/main.rs`

### 3.1 函数职责

| 函数或常量 | 职责 |
|---|---|
| `BANNER` | 启动横幅模板，含 `__VERSION__` 占位符 |
| `init_logging()` | 用 `env_logger` 初始化 stderr 日志，默认级别 debug，时间戳精确到秒 |
| `print_banner()` | 把版本字符串替换进横幅并写入 stderr |
| `print_list()` | 按分类输出音效标题和 slug，写入失败时忽略，避免管道关闭触发 panic |
| `print_help()` | 输出用法、应用描述和选项说明 |
| `handle_cli(args)` | 匹配第一个参数，返回 `true` 表示已处理并应退出 |
| `run()` | 根据目标平台调用 `platform::linux::run` 或 `platform::desktop::run` |
| `main()` | 初始化日志、打印横幅、处理命令行、启动应用并映射退出码 |

### 3.2 启动控制流

```text
main()
  ├─ init_logging()
  ├─ print_banner()
  ├─ args = 跳过 argv[0] 后的参数集合
  ├─ if handle_cli(args) 返回 true
  │    └─ return ExitCode::SUCCESS
  ├─ debug!("Initialize runner")
  └─ match run()
       ├─ Ok(())   -> ExitCode::SUCCESS
       └─ Err(err) -> error!("{err:#}") 后返回 ExitCode::FAILURE
```

`handle_cli` 只检查第一个参数：

| 参数 | 行为 | 退出码 |
|---|---|---|
| `--list` | 输出分类与音效列表 | 0 |
| `-h` 或 `--help` | 输出帮助 | 0 |
| `-V` 或 `--version` | 输出 `rnoizy 0.1.0` | 0 |
| 无参数或未知参数 | 继续启动托盘应用 | 运行结果决定 |

注意：未知参数当前按无参数处理，这是第一版的简化行为。

## 4. 常量模块 `src/branding.rs`

```rust
pub const APP_NAME: &str = "rnoizy";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_DESCRIPTION: &str = "A drop-in replacement to Apple Hearing - Background Sounds";
```

版本号来自 `Cargo.toml` 的 `package.version`，在编译期展开。修改版本只需要改 `Cargo.toml`，横幅、`--version` 输出和菜单底部信息会同步变化。

## 5. 音效目录模块 `src/catalog.rs`

### 5.1 数据结构

- `Sound`：`slug`、`title`、`data` 三个字段，均为 `'static` 引用。
- `Category`：`name` 与 `sounds: &'static [&'static str]`，其中 `sounds` 保存 slug 列表。
- `SOUNDS`：长度 30 的静态切片，元素由 `embedded_sound!` 宏生成。
- `CATEGORIES`：长度 10 的静态切片，定义菜单分类顺序和分类内音效顺序。

### 5.2 宏展开机制

调用：

```rust
embedded_sound!("brown-noise", "Brown Noise")
```

展开为：

```rust
Sound {
    slug: "brown-noise",
    title: "Brown Noise",
    data: include_bytes!(concat!("../sounds/", "brown-noise", ".ogg")),
}
```

`concat!` 在编译期生成路径 `../sounds/brown-noise.ogg`，`include_bytes!` 把文件内容读入二进制只读数据段。路径错误或文件缺失会导致编译失败。

### 5.3 查询接口

```rust
pub fn sound_by_slug(slug: &str) -> Option<&'static Sound> {
    SOUNDS.iter().find(|sound| sound.slug == slug)
}
```

复杂度为 O(n)，当前 n=30。托盘构建与命令行列表使用该函数。返回 `None` 表示 slug 不存在，调用方必须显式处理。

### 5.4 数据不变量与测试

| 不变量 | 测试 |
|---|---|
| 每个分类的 slug 都能在 `SOUNDS` 中找到 | `every_category_sound_exists_in_catalog` |
| 每个 `SOUNDS` 中的音效都至少属于一个分类 | `every_catalog_sound_is_in_a_category` |
| slug 两两唯一，title 两两唯一 | `slugs_and_titles_are_unique` |
| 每个内嵌文件以 `OggS` 魔数开头 | `embedded_sounds_are_ogg_vorbis` |

这组测试不依赖显示器、D-Bus 或音频设备，适合持续集成。

## 6. 托盘构建模块 `src/tray.rs`

### 6.1 输出结构

```rust
pub struct MenuBindings {
    pub actions: HashMap<MenuId, MenuAction>,
    pub check_items: HashMap<&'static str, CheckMenuItem>,
}
```

`build()` 返回 `(TrayIcon, MenuBindings)`：

- `TrayIcon` 由调用方持有，必须存活到程序退出，否则托盘图标消失。
- `actions` 把菜单事件 ID 映射到语义动作。
- `check_items` 把音效 slug 映射到可勾选菜单项句柄，用于播放失败回滚和 Reset 取消勾选。

### 6.2 菜单树结构

```text
Background Sounds (Submenu)
├─ Noise Sounds (Submenu)
│  ├─ ☐ Brown Noise
│  ├─ ☐ Pink Noise
│  └─ ☐ White Noise
├─ Water Sounds (Submenu)
│  └─ ...
├─ ... 共 10 个分类
└─ ...
──────────
rnoizy 0.1.0        (disabled)
──────────
Reset
Quit
```

### 6.3 构建步骤

1. 创建 `Menu::new()` 和两个空映射。
2. 创建顶级子菜单 `Background Sounds`。
3. 遍历 `catalog::CATEGORIES`，为每个分类创建 `Submenu`。
4. 遍历分类中的 slug，调用 `catalog::sound_by_slug`。
5. 生成 `MenuId::new(format!("sound:{slug}"))`，创建未勾选的 `CheckMenuItem`。
6. 把菜单项追加到分类子菜单，并登记到 `actions` 和 `check_items`。
7. 追加分类子菜单到 `Background Sounds`，再追加到根菜单。
8. 追加分隔符、禁用状态的应用信息项、分隔符、`Reset` 项和 `Quit` 项。
9. 解码内嵌 PNG 图标为 RGBA，调用 `Icon::from_rgba`。
10. 用 `TrayIconBuilder` 设置菜单、提示、标题、图标并构建托盘。
11. 返回托盘对象和菜单绑定。

每一步都使用 `with_context` 或 `context` 包装错误，失败时错误链中包含具体菜单项或阶段信息。

### 6.4 菜单标签转义

`muda` 约定菜单文本中的 `&` 是助记符前缀，单个 `&` 会被转换为下划线或快捷键标记。`menu_label` 把每个 `&` 替换成 `&&`：

```rust
fn menu_label(text: &str) -> String {
    text.replace('&', "&&")
}
```

该函数应用于分类名和音效标题，因此 `Coastal & Ocean` 在 DBusMenu 中显示为字面量 `Coastal & Ocean`。`menu_label` 由单元测试覆盖。

### 6.5 所有权细节

`Menu` 通过 `Box<dyn ContextMenu>` 交给 `TrayIconBuilder::with_menu`，所有权随后由 `TrayIcon` 持有。调用方只保留 `TrayIcon` 以及从菜单派生的 `CheckMenuItem` 克隆句柄。

`CheckMenuItem` 内部通过引用计数共享状态，克隆开销低。修改任意克隆的勾选状态会更新菜单快照，ksni 后端的菜单监听线程随后刷新 DBusMenu。

## 7. 状态协调模块 `src/state.rs`

### 7.1 动作模型

```rust
pub enum MenuAction {
    Sound(&'static Sound),
    Reset,
    Quit,
}
```

菜单事件先经过平台层查表转换成 `MenuAction`，再由 `App` 处理。`App` 不理解菜单 ID 和 UI 框架，只理解业务动作。

### 7.2 `App` 结构

```rust
pub struct App {
    audio: AudioEngine,
    check_items: HashMap<&'static str, CheckMenuItem>,
}
```

`App` 占用主线程，无需 `Send` 或 `Sync`。`muda::CheckMenuItem` 内部不是线程安全的，放在主线程结构体中满足其使用约束。

### 7.3 事件处理算法

`App::handle(&mut self, action) -> bool` 返回值表示是否请求退出：

```text
handle(action)
  ├─ Sound(sound) -> handle_sound(sound)，返回 false
  ├─ Reset        -> 记录 info 日志，调用 reset()，返回 false
  └─ Quit         -> 记录 warn 日志，调用 quit()，返回 true
```

`handle_sound` 算法：

```text
handle_sound(sound)
  ├─ 从 check_items 取 menu_item；找不到则记录 error 并返回
  ├─ 如果 menu_item.is_checked() 为 true
  │    ├─ 记录 debug "Play sound: <title>"
  │    ├─ 调用 audio.play(sound)
  │    └─ 若返回 Err：记录 error，menu_item.set_checked(false)
  └─ 否则
       ├─ 记录 debug "Stop sound: <title>"
       └─ 调用 audio.stop(sound.slug)
```

关键点：`CheckMenuItem` 的 checked 状态在点击时已经由 muda 翻转，`is_checked()` 返回的是目标状态。`App` 根据目标状态执行播放或停止，而不是再次取反。

`reset()` 算法：

```text
reset()
  ├─ 记录 debug "Stopping all played sounds"
  ├─ audio.stop_all()
  └─ 遍历 check_items，对所有 is_checked() 为 true 的项调用 set_checked(false)
```

`quit()` 先调用 `reset()`，再记录 `Bye!`。它不直接结束进程，退出控制权交给平台事件循环。

## 8. 音频引擎模块 `src/audio.rs`

### 8.1 结构

```rust
pub struct AudioEngine {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    playing: HashMap<&'static str, Sink>,
}
```

| 字段 | 作用 |
|---|---|
| `_stream` | 持有底层输出流。若丢弃该值，音频输出停止，`handle` 也失效 |
| `handle` | `OutputStreamHandle` 轻量克隆句柄，用于创建新 Sink |
| `playing` | slug 到 Sink 的映射，记录正在播放的音效并拥有其生命周期 |

`OutputStream::try_default()` 选择系统默认输出设备，失败时尝试其他输出设备（由 rodio 内部实现），全部失败则返回错误。

### 8.2 `play` 流程

```text
play(sound)
  ├─ self.stop(sound.slug)                 // 防御性停止同 slug 旧播放
  ├─ source = Decoder::new_vorbis(Cursor::new(sound.data))
  ├─ sink = Sink::try_new(&self.handle)
  ├─ sink.append(source.repeat_infinite()) // 无限循环同一音源
  ├─ sink.play()
  ├─ playing.insert(sound.slug, sink)
  └─ Ok(())
```

关键实现点：

- `Cursor<&[u8]>` 把字节切片包装成可 Seek 的内存读取器，满足解码器读取头部和跳转的需求，不复制音频数据。
- `Decoder::new_vorbis` 解析 OGG Vorbis，按需流式解码。
- `repeat_infinite()` 把解码器包装成永不结束的 `Source`，模拟原版 `beep.Loop(-1, streamer)`。
- 每次播放创建一个独立 `Sink`，所有 Sink 都连接到同一个 `OutputStream` 混音器，因此多个音效可以同时输出。
- 同一 slug 在 `playing` 中最多存在一个 Sink。

### 8.3 `stop` 与 `stop_all`

```rust
pub fn stop(&mut self, slug: &str) {
    if let Some(sink) = self.playing.remove(slug) {
        sink.stop();
    }
}
```

`remove` 同时把 Sink 移出映射并取得所有权；`sink.stop()` 标记停止；函数结束时 Sink 离开作用域并释放资源。重复停止不存在的 slug 是安全的空操作。

`stop_all` 使用 `drain()` 清空映射并逐个停止。清空映射后，即使后续某个 `sink.stop()` 发生异常中断，也不会留下已经停止的旧映射项。

### 8.4 错误路径

- `Decoder::new_vorbis` 失败：返回带 slug 上下文的错误，不插入 Sink。
- `Sink::try_new` 失败：返回带 `failed to create audio sink` 上下文的错误，不插入 Sink。
- 调用方 `App::handle_sound` 捕获错误，记录日志并把菜单项恢复为未勾选。

`play` 先调用 `stop(sound.slug)`。当前交互只在取消勾选时停止、勾选时播放，所以正常流程不会在播放函数里遇到旧 Sink。防御性停止保证未来直接调用 `play` 时仍然保持单实例不变量。

## 9. 平台事件循环

### 9.1 Linux 模块 `src/platform/linux.rs`

执行步骤：

1. 调用 `tray::build()` 获取 `_tray_icon` 和菜单绑定。
2. 记录 `Initialize audio output`，调用 `AudioEngine::new()`。
3. 创建 `App::new(audio, menu.check_items)`。`menu.actions` 留在 `run` 函数中供事件查表。
4. 创建无界通道 `(signal_tx, signal_rx)`。
5. 用 `Signals::new([SIGHUP, SIGINT, SIGTERM])` 注册信号。
6. 启动名为 `rnoizy-signals` 的线程，循环读取信号并发送 `(signal, SignalAction)`。
7. 记录 `All set! pid=<pid>`。
8. 主循环对 `MenuEvent::receiver()` 与 `signal_rx` 使用 `select!`：
   - 菜单事件：按 `event.id` 查 `menu.actions`，调用 `app.handle(action)`；返回 `true` 时退出循环。
   - SIGHUP：记录 `Hang up. Resetting...`，调用 `app.reset()`。
   - SIGINT、SIGTERM：记录 `Quitting... signal=<n>`，调用 `app.quit()`，退出循环。
9. 函数返回 `Ok(())`，局部变量按逆序自动释放：`_tray_icon`、音频引擎等。

主循环是单线程阻塞模型，不使用 GTK 主循环，因为 `ksni` 后端在独立 D-Bus 工作线程中服务托盘协议。

### 9.2 桌面模块 `src/platform/desktop.rs`

该模块编译于 Windows 和 macOS，包含四个类型：

| 类型 | 作用 |
|---|---|
| `UserEvent` | winit 用户事件枚举：`Menu(MenuEvent)`、`Reset`、`Quit` |
| `Running` | 运行期状态：`_tray_icon`、`App`、动作映射 |
| `Desktop` | 实现 `ApplicationHandler<UserEvent>` 的事件循环处理器，持有可选的 `Running` |
| `ApplicationHandler` 实现 | 处理 `resumed`、`user_event`、`window_event` |

生命周期：

```mermaid
sequenceDiagram
    participant Run as desktop::run
    participant Loop as winit EventLoop
    participant Desktop as Desktop
    participant Proxy as EventLoopProxy
    participant Muda as muda MenuEvent

    Run->>Loop: EventLoop::with_user_event().build()
    Run->>Proxy: create_proxy()
    Run->>Muda: set_event_handler(Arc 闭包)
    Note over Muda,Proxy: 菜单点击时闭包调用 proxy.send_event(UserEvent::Menu(event))
    Run->>Desktop: 构造 running = None
    Run->>Loop: run_app(&mut desktop)
    Loop->>Desktop: resumed()
    Desktop->>Desktop: start(): tray::build + AudioEngine + App
    Muda->>Proxy: MenuEvent
    Proxy->>Desktop: user_event(UserEvent::Menu)
    Desktop->>Desktop: handle_menu -> app.handle
    alt 返回 true 或收到 Quit
        Desktop->>Loop: event_loop.exit()
    end
```

`resumed` 只在 `running` 为空时初始化一次，防止重复构建托盘。初始化失败时记录错误并调用 `std::process::exit(1)`。

菜单事件回调需要满足 `Send + Sync + 'static`，因此用 `Arc` 包装闭包，内部持有可克隆、可跨线程的 `EventLoopProxy`。业务状态只在事件循环主线程的 `user_event` 回调中修改。

信号处理按平台选择：

- macOS（Unix）：`signal-hook` 线程监听 SIGHUP、SIGINT、SIGTERM，通过 `EventLoopProxy` 发送 `Reset` 或 `Quit`。
- Windows：`ctrlc::set_handler` 捕获控制台 Ctrl+C，发送 `Quit`。

`window_event` 处理 `CloseRequested` 并退出事件循环，为未来可能存在的窗口或系统关闭请求留出入口。

## 10. 错误处理矩阵

| 失败点 | 处理方式 | 进程是否退出 | 日志级别 |
|---|---|---|---|
| 命令行参数未知 | 忽略并进入正常启动 | 否 | 无 |
| 内嵌音效缺失或 slug 错误 | 编译失败 | — | 编译错误 |
| 托盘菜单项追加失败 | `build()` 返回带上下文错误，向上传播 | 是 | error |
| 图标解码失败 | `build()` 返回错误 | 是 | error |
| 创建托盘失败 | `build()` 返回错误 | 是 | error |
| 音频设备打开失败 | `AudioEngine::new()` 返回错误 | 是 | error |
| 信号注册失败 | `run()` 返回错误 | 是 | error |
| 信号监听线程创建失败 | `run()` 返回错误 | 是 | error |
| 音效解码失败 | `play()` 返回错误，菜单项取消勾选 | 否 | error |
| 创建 Sink 失败 | `play()` 返回错误，菜单项取消勾选 | 否 | error |
| 菜单项找不到对应绑定 | 记录错误，不执行播放 | 否 | error |

## 11. 日志规范

日志使用 `log` facade，后端为 `env_logger`，输出到 stderr。

| 级别 | 典型内容 |
|---|---|
| debug | `Initialize runner`、`Play sound: <title>`、`Stop sound: <title>`、`Stopping all played sounds` |
| info | `Initialize audio output`、`All set! pid=<pid>`、`Reset menu item clicked`、`Bye!` |
| warn | `Quit menu item clicked`、`Hang up. Resetting...`、`Quitting... signal=<n>` |
| error | 启动失败、播放失败、菜单绑定缺失 |

默认过滤器为 debug。环境变量 `RUST_LOG` 可以覆盖过滤规则，例如 `RUST_LOG=info rnoizy` 只显示 info 及以上日志。

## 12. 测试设计

| 测试 | 所在文件 | 验证行为 | 是否需要外部环境 |
|---|---|---|---|
| `every_category_sound_exists_in_catalog` | `catalog.rs` | 分类引用不悬空 | 否 |
| `every_catalog_sound_is_in_a_category` | `catalog.rs` | 无遗漏音效 | 否 |
| `slugs_and_titles_are_unique` | `catalog.rs` | 标识与展示名唯一 | 否 |
| `embedded_sounds_are_ogg_vorbis` | `catalog.rs` | 内嵌格式魔数正确 | 否 |
| `every_embedded_sound_decodes` | `audio.rs` | 30 个音效均可被 rodio 解码并产出样本 | 否 |
| `ampersand_is_escaped_for_muda_menus` | `tray.rs` | `&` 被正确转义为 `&&` | 否 |

测试全部为行为级断言，不依赖私有实现细节，不启动托盘或音频设备。

## 13. 代码阅读路线

建议按以下顺序阅读：

1. `Cargo.toml`：了解依赖与目标平台条件。
2. `src/main.rs`：掌握入口和平台分发。
3. `src/branding.rs` 与 `src/catalog.rs`：理解静态数据模型和编译期嵌入。
4. `src/audio.rs`：理解音频输出和多 Sink 混音。
5. `src/state.rs`：理解业务状态与菜单同步。
6. `src/tray.rs`：理解菜单树与托盘创建，对照状态模块。
7. `src/platform/linux.rs`：理解当前 Linux 主线事件循环。
8. `src/platform/desktop.rs`：理解 winit 适配与跨平台差异。

## 14. 常见修改指南

### 14.1 新增一个音效

1. 把 `<slug>.ogg` 放入 `sounds/`，文件名使用小写连字符。
2. 在 `src/catalog.rs` 的 `SOUNDS` 中增加 `embedded_sound!("<slug>", "<Title>")`。
3. 在 `CATEGORIES` 的对应分类 `sounds` 数组中加入 `"<slug>"`。
4. 运行 `cargo test`，目录完整性和解码测试会验证接入是否正确。

### 14.2 新增一个菜单动作

1. 在 `state.rs` 的 `MenuAction` 增加枚举分支。
2. 在 `App::handle` 中处理该分支，并明确返回值是否请求退出。
3. 在 `tray.rs::build` 中创建菜单项，生成稳定 `MenuId`，插入 `actions` 映射。
4. 如需初始化新状态，在 `App` 中增加字段并调整构造参数。
5. Linux 和桌面事件循环读取同一个 `MenuBindings`，通常无需修改平台模块。

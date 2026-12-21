# 构建与部署指南

## 1. 交付物

| 产物 | 路径 | 说明 |
|---|---|---|
| Rust 库代码 | `src/` | 9 个源文件 |
| 音效资源 | `sounds/*.ogg` | 30 个 OGG Vorbis 文件，编译期嵌入 |
| 托盘图标 | `assets/icon.png` | 编译期嵌入并解码为 RGBA |
| 锁定依赖 | `Cargo.lock` | 固定精确依赖版本 |
| Linux release 可执行文件 | `target/release/rnoizy` 或 `bin/rnoizy` | 单文件分发，约 176 MB |

项目不上传预编译二进制到发布页面。分发方式为源码构建后复制单个可执行文件。

## 2. 构建依赖

### 2.1 通用要求

- Rust 1.92 或更高版本，包含 `cargo`。
- 可访问 crates.io 或配置了可用的 Cargo 镜像。
- Git 仅在获取源码时需要，构建本身不依赖 Git。

安装 Rust 后确认版本：

```bash
rustc --version
cargo --version
```

### 2.2 Linux

Linux 音频输出使用 `cpal` 的 ALSA 后端，需要 ALSA 开发库。托盘使用 `ksni` 纯 Rust D-Bus 后端，不需要 GTK 或 libappindicator 开发库。

| 发行版 | 命令 |
|---|---|
| Arch Linux | `sudo pacman -S base-devel alsa-lib` |
| Debian 或 Ubuntu | `sudo apt install build-essential pkg-config libasound2-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config alsa-lib-devel` |

### 2.3 Windows

- 安装 Rust 工具链，默认 `stable-x86_64-pc-windows-msvc`。
- 安装 Visual Studio Build Tools，选择“使用 C++ 的桌面开发”工作负载。
- 不需要额外系统音频库，Windows 使用系统自带音频 API。

### 2.4 macOS

- 安装 Xcode Command Line Tools：`xcode-select --install`。
- 安装 Rust 工具链。
- 不需要额外系统音频库，macOS 使用系统 CoreAudio。

## 3. 构建

### 3.1 开发构建

```bash
cd /home/swq/Workspace/code/opensrc/rnoizy
cargo build
```

产物为 `target/debug/rnoizy`。调试构建编译更快，适合开发与 `cargo test`。

### 3.2 Release 构建

```bash
cargo build --release
```

或使用 Makefile：

```bash
make build
```

Makefile 先运行 `cargo build --release`，再把产物复制到 `bin/rnoizy`。

`Cargo.toml` 的 release profile 配置：

```toml
[profile.release]
strip = true
lto = true
codegen-units = 1
```

| 配置 | 作用 |
|---|---|
| `strip = true` | 移除符号表，减小可执行文件体积 |
| `lto = true` | 跨 crate 链接时优化，提升运行性能 |
| `codegen-units = 1` | 单代码生成单元，增加链接并行度代价，换取更充分优化 |

30 个音效共 172 MB，release 构建需要把资源嵌入目标文件，首次编译耗时明显高于普通小型 Rust 项目。当前环境实测约 1 分钟。

### 3.3 运行测试

```bash
cargo test
```

或：

```bash
make test
```

测试不依赖桌面托盘或音频设备，可以在无头环境运行。

## 4. 安装

### 4.1 单用户安装到 `~/.local/bin`

```bash
cd /home/swq/Workspace/code/opensrc/rnoizy
make build
install -Dm755 bin/rnoizy ~/.local/bin/rnoizy
```

确保 `~/.local/bin` 在 `PATH` 中：

```bash
export PATH="$HOME/.local/bin:$PATH"
rnoizy --version
```

### 4.2 使用 Cargo 安装

```bash
cd /home/swq/Workspace/code/opensrc/rnoizy
cargo install --path .
```

默认安装到 `~/.cargo/bin/rnoizy`。如果该目录已在 `PATH` 中，可以直接运行：

```bash
rnoizy
```

### 4.3 Windows 与 macOS 安装

Windows：

```powershell
cargo build --release
copy target\release\rnoizy.exe %USERPROFILE%\bin\rnoizy.exe
```

macOS：

```bash
cargo build --release
install -m 755 target/release/rnoizy /usr/local/bin/rnoizy
```

### 4.4 卸载

```bash
rm -f ~/.local/bin/rnoizy
# 如果通过 cargo install 安装
cargo uninstall rnoizy
```

## 5. 运行

### 5.1 启动托盘应用

```bash
rnoizy
```

正常启动时 stderr 输出横幅和以下日志：

```text
[2026-12-21T08:58:20Z DEBUG rnoizy] Initialize runner
[2026-12-21T08:58:20Z INFO  rnoizy::platform::linux] Initialize audio output
[2026-12-21T08:58:20Z INFO  rnoizy::platform::linux] All set! pid=1622630
```

进程保持前台运行并阻塞在事件循环。退出时日志包含 `Bye!`。

### 5.2 命令行选项

```bash
rnoizy --list      # 按分类列出 30 个音效及 slug
rnoizy --help      # 显示帮助
rnoizy --version   # 显示版本
```

### 5.3 托盘操作

1. 点击托盘图标打开菜单。
2. 打开 **Background Sounds**。
3. 选择分类，点击音效开启或关闭。
4. 点击 **Reset** 停止全部音效。
5. 点击 **Quit** 停止全部音效并退出。

### 5.4 信号

| 信号 | 行为 |
|---|---|
| `SIGHUP` | 停止全部音效，取消所有勾选，进程继续运行 |
| `SIGINT` | 停止全部音效并退出 |
| `SIGTERM` | 停止全部音效并退出 |

示例：

```bash
kill -HUP "$(pgrep -x rnoizy)"
kill -TERM "$(pgrep -x rnoizy)"
```

## 6. 运行时依赖与日志配置

### 6.1 Linux 运行时要求

- 可用的音频输出设备，通常通过 PipeWire、PulseAudio 或直接 ALSA 提供。
- 会话总线 `DBUS_SESSION_BUS_ADDRESS` 可用。
- 托盘宿主实现 StatusNotifierWatcher 和 DBusMenu，例如 KDE Plasma 面板、GNOME AppIndicator 扩展或 Waybar tray 模块。
- 不需要 GTK 运行时库和 libappindicator。

### 6.2 日志级别

日志输出到 stderr，默认过滤级别为 debug，不需要配置文件。

```bash
RUST_LOG=info rnoizy
RUST_LOG=warn rnoizy
RUST_LOG=rnoizy=debug rnoizy
```

`RUST_LOG` 使用 `env_logger` 过滤语法，可以按模块名设置不同级别。

## 7. 可选的自启动配置

程序本身不管理自启动。需要开机启动时，由桌面环境配置外部启动项。

Linux XDG Autostart 示例文件 `~/.config/autostart/rnoizy.desktop`：

```ini
[Desktop Entry]
Type=Application
Name=rnoizy
Exec=/home/<user>/.local/bin/rnoizy
X-GNOME-Autostart-enabled=true
```

macOS 可使用 LaunchAgent，Windows 可使用任务计划程序或启动文件夹快捷方式。配置时使用可执行文件绝对路径。

## 8. 排障

| 现象 | 可能原因 | 处理方式 |
|---|---|---|
| 启动报 `failed to open audio output device` | 没有音频设备、音频服务未运行或用户无权访问设备 | 检查 `aplay -l`、`wpctl status` 或 `pactl info` |
| Linux 上没有托盘图标 | 当前桌面环境没有 StatusNotifier 宿主 | 启用面板托盘模块或安装 AppIndicator 扩展 |
| 菜单显示 `Coastal _ Ocean` | 使用了未转义的旧版本菜单文本 | 确认 `tray.rs::menu_label` 存在并重新构建 |
| 点击音效后日志报 `Failed to play` | 音频文件损坏或输出流失效 | 查看错误上下文，重新运行 `cargo test` 验证解码 |
| 点击 Quit 后进程不退出 | 事件循环未收到退出动作或桌面平台异常 | 查看日志是否有 `Bye!`，必要时使用 `SIGTERM` 结束 |
| `--list` 管道到 `head` 没有 panic | 已对 BrokenPipe 做忽略处理 | 无需处理 |
| Windows 启动出现控制台窗口 | 当前入口未声明 `windows_subsystem` 为 GUI 子系统 | 属于已知限制，可通过添加 `#![cfg_attr(windows, windows_subsystem = "windows")]` 改进 |
| 构建找不到 `sounds/*.ogg` | 源文件缺失或 slug 与文件名不一致 | 检查 `sounds/` 和 `catalog.rs` 的 `embedded_sound!` 定义 |

## 9. 升级与回滚

### 9.1 升级

```bash
git pull
cargo test
make build
install -Dm755 bin/rnoizy ~/.local/bin/rnoizy
```

### 9.2 回滚

```bash
git log --oneline
git checkout <目标提交>
make build
install -Dm755 bin/rnoizy ~/.local/bin/rnoizy
```

音效文件与源码在同一个 Git 仓库中，回滚版本同时回滚音效资源。

## 10. 已知部署限制

- 第一版不发布预编译包，所有平台都需要源码构建。
- Windows 和 macOS 构建路径未在当前 Linux 环境验证。
- Windows release 未配置 GUI 子系统，可能显示控制台窗口。
- 可执行文件约 176 MB，主要体积来自 30 个内嵌音效。
- 音效目录在编译期固定，运行时不能加载外部音频文件。
- 需要用户自行配置托盘宿主和可选的自动启动项。

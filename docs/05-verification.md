# 验证与测试报告

## 1. 验证范围

| 项目 | 内容 |
|---|---|
| 代码基线 | `c3ee109 feat: rewrite noizy in Rust as rnoizy` |
| 应用版本 | `rnoizy 0.1.0` |
| 验证日期 | 2026-12-21 |
| 验证环境 | Linux x86_64，Arch Linux，Wayland 会话，PipeWire，KDE StatusNotifierWatcher |
| 验证对象 | debug 与 release 可执行文件 `bin/rnoizy` |

## 2. 测试策略

| 层次 | 方法 | 覆盖内容 |
|---|---|---|
| 编译期检查 | `cargo build`、`cargo test` 编译 | 类型安全、平台条件编译、内嵌资源路径 |
| 单元测试 | `cargo test` | 目录完整性、唯一性、OGG 魔数、30 个音效解码、菜单转义 |
| 命令行验证 | 执行 `--list`、`--help`、`--version` | 无托盘模式下的 CLI 行为与退出码 |
| 集成冒烟测试 | 实际启动应用，通过 D-Bus 读取 DBusMenu 并触发菜单事件 | 托盘注册、菜单结构、播放状态、Reset、Quit、SIGHUP |
| 系统观察 | 日志、DBusMenu 属性、PipeWire sink input | 外部可观察行为 |

## 3. 自动化单元测试

执行命令：

```bash
cd /home/swq/Workspace/code/opensrc/rnoizy
cargo test
```

结果：

```text
running 6 tests
test audio::tests::every_embedded_sound_decodes ... ok
test catalog::tests::embedded_sounds_are_ogg_vorbis ... ok
test catalog::tests::every_catalog_sound_is_in_a_category ... ok
test catalog::tests::every_category_sound_exists_in_catalog ... ok
test catalog::tests::slugs_and_titles_are_unique ... ok
test tray::tests::ampersand_is_escaped_for_muda_menus ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

| 测试 | 断言的行为 | 结果 |
|---|---|---|
| `every_category_sound_exists_in_catalog` | 分类不能引用不存在的 slug，分类不能为空 | 通过 |
| `every_catalog_sound_is_in_a_category` | 每个音效至少出现在一个分类 | 通过 |
| `slugs_and_titles_are_unique` | slug 与 title 均无重复 | 通过 |
| `embedded_sounds_are_ogg_vorbis` | 每个嵌入资源以 `OggS` 开头 | 通过 |
| `every_embedded_sound_decodes` | 30 个音效均能解码，且至少产出一个样本 | 通过 |
| `ampersand_is_escaped_for_muda_menus` | `Coastal & Ocean` 转为 `Coastal && Ocean` | 通过 |

## 4. 构建验证

| 命令 | 结果 |
|---|---|
| `cargo build` | 成功，无警告 |
| `make build` | release 构建成功，复制到 `bin/rnoizy` |
| `ls -lh bin/rnoizy` | 约 176 MB |
| `./bin/rnoizy --version` | 输出 `rnoizy 0.1.0`，退出码 0 |

release 配置启用 `strip`、`lto` 和 `codegen-units = 1`，首次构建实测约 56 秒。

## 5. 命令行验证

```bash
./bin/rnoizy --version
./bin/rnoizy --help
./bin/rnoizy --list
```

观察结果：

- `--version` 输出 `rnoizy 0.1.0`。
- `--list` 输出 10 个分类和 30 个音效条目，例如 `Brown Noise (brown-noise)`。
- `--list | head -8` 正常截断，不产生 BrokenPipe panic。
- 横幅输出到 stderr，CLI 结果输出到 stdout。

## 6. 托盘集成验证

### 6.1 启动与 D-Bus 注册

启动应用：

```bash
./bin/rnoizy > /tmp/rnoizy-run.log 2>&1 &
PID=$!
sleep 1
busctl --user list | grep rnoizy
```

观察结果：

- 进程日志包含 `All set! pid=<PID>`。
- 会话总线上出现 `org.kde.StatusNotifierItem-<PID>-1`。
- `org.kde.StatusNotifierWatcher` 的 `RegisteredStatusNotifierItems` 包含该托盘项。
- 托盘对象提供 `/StatusNotifierItem` 和 `/MenuBar` 两个路径。

### 6.2 菜单布局验证

通过 D-Bus 调用 `com.canonical.dbusmenu.GetLayout` 获取菜单树，观察结果：

- 根菜单下存在 `Background Sounds` 子菜单。
- 存在 10 个分类子菜单。
- 存在 30 个 `toggle-type = checkmark` 的菜单项。
- 底部存在禁用的应用信息项、`Reset` 和 `Quit`。
- 分类标签显示 `Coastal & Ocean`，说明 `&` 转义正确。
- 音效标题和顺序与原版 noizy 对应。

### 6.3 播放与多音效状态

通过 DBusMenu `Event` 方法触发 `Brown Noise` 和 `Brook` 的 `clicked` 事件，观察结果：

- 日志按顺序出现 `Play sound: Brown Noise` 和 `Play sound: Brook`。
- 两个菜单项的 `toggle-state` 属性均变为 1。
- PipeWire 出现应用名为 `PipeWire ALSA [rnoizy]` 的输出流。
- 由于 rodio 使用一个 `OutputStream` 混音多个 Sink，PipeWire 只显示一个进程级输出流，无法按音效数量计数。

再次点击同一个 `Brown Noise` 菜单项，观察结果：

- 日志出现 `Stop sound: Brown Noise`。
- 该项 `toggle-state` 从 1 回到 0。
- 进程继续运行。

### 6.4 Reset 验证

通过 DBusMenu 触发 `Reset`，观察结果：

- 日志出现 `Reset menu item clicked` 和 `Stopping all played sounds`。
- 所有已播放菜单项的 `toggle-state` 回到 0。
- 程序保持运行，托盘仍可用。

### 6.5 SIGHUP 验证

在 release 二进制运行期间先点击 `Brown Noise`，确认 `toggle-state = 1`，再执行：

```bash
kill -HUP "$PID"
```

观察结果：

- 日志出现 `Hang up. Resetting...` 和 `Stopping all played sounds`。
- `toggle-state` 从 1 变为 0。
- 进程继续运行。
- 随后发送 SIGTERM，日志出现 `Quitting... signal=15` 和 `Bye!`，进程正常退出。

### 6.6 Quit 验证

通过 DBusMenu 触发 `Quit`，观察结果：

- 日志出现 `Quit menu item clicked`、`Stopping all played sounds` 和 `Bye!`。
- 进程退出，托盘项从 D-Bus 注销。
- PipeWire 对应输出流消失。

## 7. 验证期间发现并修复的问题

| 问题 | 发现方式 | 修复 |
|---|---|---|
| 分类名 `Coastal & Ocean` 在 DBusMenu 中显示为 `Coastal _ Ocean` | 读取 `GetLayout` 输出 | 在 `tray.rs` 增加 `menu_label`，把 `&` 转义为 `&&`，并增加单测 |
| `--list | head` 触发 stdout BrokenPipe panic | CLI 管道冒烟测试 | 输出函数改为 `writeln!` 并忽略写入错误 |
| 首次编译缺少 `Source` trait 导入导致 `repeat_infinite` 不可用 | `cargo build` | 在 `audio.rs` 导入 `rodio::Source` |

## 8. 需求验收对照

| 需求 | 状态 | 证据 |
|---|---|---|
| FR-01 启动并创建托盘 | 已验证 | 日志 `All set!`，StatusNotifierItem 注册成功 |
| FR-02 展示音效目录 | 已验证 | 目录单测，DBusMenu 30 个可勾选菜单项 |
| FR-03 多音效循环播放 | 部分验证 | 两个音效点击日志和勾选状态成功；循环与混音由 rodio 实现，未做长时间听感测试 |
| FR-04 单音效开关 | 已验证 | 点击播放使勾选变为 1；再次点击同一音效日志出现 `Stop sound: Brown Noise` 且勾选回到 0 |
| FR-05 播放失败回滚 | 代码审查 | `state.rs::handle_sound` 错误分支调用 `set_checked(false)` |
| FR-06 Reset | 已验证 | 菜单 Reset 与 SIGHUP 均将状态清零 |
| FR-07 Quit | 已验证 | 菜单 Quit 与 SIGTERM 正常退出并输出 `Bye!` |
| FR-08 信号处理 | 已验证 | SIGHUP 重置；SIGTERM 退出；SIGINT 与 SIGTERM 走同一分支 |
| FR-09 单文件分发 | 已验证 | 可执行文件独立启动，无运行时读取 `sounds/` |
| FR-10 命令行查询 | 已验证 | `--list`、`--help`、`--version` 实测 |
| FR-11 日志输出 | 已验证 | stderr 日志格式与级别实测 |
| FR-12 跨平台适配 | 部分验证 | Linux 实测；Windows 与 macOS 仅代码审查 |
| FR-13 菜单文本转义 | 已验证 | 单测与 DBusMenu 标签实测 |
| FR-14 应用信息与全局动作 | 已验证 | DBusMenu 布局检查 |

## 9. 未验证项与后续建议

| 项目 | 原因 | 建议 |
|---|---|---|
| Windows 构建与运行 | 当前环境为 Linux | 在 Windows CI 执行 `cargo build --release` 并做托盘冒烟测试 |
| macOS 构建与运行 | 当前环境为 Linux | 在 macOS CI 执行构建，验证托盘创建、菜单点击和退出 |
| 实际听感与混音质量 | 自动化只验证输出流存在 | 人工试听单个音效和多个音效叠加，确认循环点和音量平衡 |
| 长时间播放稳定性 | 未做长稳测试 | 运行至少数小时，观察内存、CPU 和音频是否中断 |
| 音频设备热拔插 | 未模拟 | 切换默认输出设备后点击音效，验证错误日志与勾选回滚 |
| 并发多次快速点击 | 未做压力测试 | 在 D-Bus 层连续触发同一菜单项，确认状态始终一致 |
| SIGHUP 多音效混合场景 | 只在单音效上验证 | 同时播放多个音效后发送 SIGHUP，确认全部勾选清零 |
| 单实例行为 | 未设计 | 启动两个实例观察是否冲突，后续增加单实例锁 |

## 10. 复现方法

完整复现步骤见 [04-build-deployment.md](04-build-deployment.md)。最小验证命令：

```bash
cd /home/swq/Workspace/code/opensrc/rnoizy
cargo test
make build
./bin/rnoizy --version
./bin/rnoizy --list
timeout 3 ./bin/rnoizy
```

最后一条命令会启动托盘应用并在 3 秒后发送 SIGTERM，预期日志包含 `All set!`、`Quitting... signal=15` 和 `Bye!`。

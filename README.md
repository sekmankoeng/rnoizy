# rnoizy

```
 ___  _ _         rnoizy
| x \| \ |___<*>.___ _ _
|   /|   / x \ | / /| | |
|_\_\|_\_\___/_|/___'_. |
                    <___'
```

A Rust rewrite of [noizy](https://github.com/dwisiswant0/noizy): a drop-in replacement for Apple Hearing - Background Sounds with 30 background sounds packed into a single binary.

## Features

- **Drop-in replacement** for noizy's system tray workflow
- Compatible with **Windows**, **Linux**, and macOS
- **30 background sounds** embedded into the executable, organized into the same 10 categories
- **Multiple sounds** can play simultaneously and loop until stopped
- **Reset** stops every playing sound; `SIGHUP` also resets
- `Quit` or `SIGINT`/`SIGTERM` stops playback and exits cleanly

## Documentation

Full design and requirements documents are in [docs/README.md](docs/README.md):

- [Software requirements specification](docs/01-requirements.md)
- [Architecture design](docs/02-architecture-design.md)
- [Detailed design and Rust primer](docs/03-detailed-design.md)
- [Build and deployment guide](docs/04-build-deployment.md)
- [Verification and test report](docs/05-verification.md)

## Installation

### Dependencies

- Rust **1.92+**
- Linux: ALSA development library (`libasound2-dev` on Debian/Ubuntu, `alsa-lib-devel` on Fedora, `alsa-lib` on Arch) and a StatusNotifier host for the tray icon (for example, a desktop panel or Waybar with the tray module)
- Linux uses the pure Rust `ksni` tray backend over D-Bus; GTK and libappindicator are not required
- macOS and Windows: standard Rust build toolchain (Windows needs MSVC build tools)

### Build from source

```bash
cargo build --release
./target/release/rnoizy
```

or with the Makefile:

```bash
make build
./target/release/rnoizy
```

## Usage

Run the binary with no arguments to start the tray application:

```bash
rnoizy
```

Open the tray menu, then **Background Sounds**, pick a category, and click a sound to start or stop it. Click multiple sounds to layer them. Use **Reset** to stop all sounds and **Quit** to exit.

Additional CLI options:

```bash
rnoizy --list      # list every sound and exit
rnoizy --version   # print version and exit
rnoizy --help      # print help and exit
```

### Linux tray notes

The `ksni` backend registers a StatusNotifierItem on the session bus and exposes the menu through DBusMenu. Any StatusNotifier host (KDE Plasma, GNOME with an AppIndicator extension, Waybar, etc.) will show it.

### Signals

- `SIGHUP`: stop all playing sounds (same as **Reset**)
- `SIGINT` / `SIGTERM`: stop playback and exit

## Project layout

```
src/
  main.rs          entry point, CLI flags, banner and logging
  branding.rs      app name, version and description
  catalog.rs       sound registry, embedded OGG bytes and categories
  audio.rs         rodio playback engine with multi-sound mixing
  state.rs         menu action handling and checked-state synchronization
  tray.rs          system tray icon and menu construction
  platform/
    linux.rs       D-Bus tray event loop and Unix signal handling
    desktop.rs     winit event loop for Windows and macOS
sounds/            embedded OGG Vorbis files from noizy
assets/icon.png    tray icon
```

## Tests

```bash
cargo test
```

Tests verify that every category references a real sound, every sound belongs to a category, slugs and titles are unique, embedded files are OGG Vorbis, and every embedded sound decodes with rodio.

## License

rnoizy is released under the terms of GNU GPL-v3. See [LICENSE](LICENSE).

The sounds embedded into this project are copyrighted by [Stéphane Pigeon](https://stephanepigeon.com) and intended solely for personal use.

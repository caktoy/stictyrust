# StictyRust 📝

A lightweight, modern sticky-notes widget for Windows — built with
[Tauri 2](https://tauri.app) (Rust) instead of Electron, so it runs on a
fraction of the RAM and disk footprint of the usual notes-widget app while
still feeling fast and native.

Each note is its own small, borderless, always-on-top-capable window. A
background tray icon keeps everything running and lets you manage every note
from one place, even with all of them hidden.

## Features

- **Multiple independent note windows** — drag, resize, and position each
  one freely; create more from the "+" button or the tray menu.
- **Rich text editing** — bold / italic / underline, and paste images
  directly into a note (automatically compressed to a 50KB cap so note files
  stay small).
- **Privacy "Protect" mode** — select any text and blur it on demand, for
  passwords or anything else you don't want visible at a glance.
- **Floating context menu** — right-click gets its own small OS window
  instead of a cramped in-page popup, so it always renders in full even on a
  tiny note window, and opens instantly (the window is created once at
  startup and reused, not rebuilt on every click).
- **Pin to top**, 6 pastel note colors, and a **dark appearance** toggle
  (available from both the tray and the context menu) that applies live to
  every open note.
- **Close ≠ delete** — closing a note's window only hides it (its content is
  preserved); permanently removing a note is a separate, deliberate action
  from the context menu or the tray's "Delete Note" submenu.
- **Tray-first design** — a "Notes" submenu lists every note so you can
  show/hide them individually, plus "Show All" / "Hide All" shortcuts.
- **Launch at startup** toggle, straight from the tray.
- Notes persist to a small JSON file on disk; no database, no network calls,
  no telemetry.

## Installing

Grab the latest installer from the
[Releases](../../releases) page:

- `StictyRust_<version>_x64-setup.exe` — NSIS installer (recommended)
- `StictyRust_<version>_x64_en-US.msi` — MSI installer

Run it, and StictyRust starts in your system tray. Right-click the tray icon
to create your first note.

## Building from source

### Prerequisites

- [Rust](https://rustup.rs/) (stable, MSVC toolchain on Windows)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
  with the "Desktop development with C++" workload (needed for the MSVC
  linker on Windows)
- [Tauri CLI](https://v2.tauri.app/reference/cli/): `cargo install tauri-cli --locked`

### Build

```bash
# Debug build + run
cargo tauri dev

# Release build (binary only)
cargo build --release

# Release build + installers (NSIS/MSI under target/release/bundle/)
cargo tauri build
```

> **Windows + git-bash note:** if your shell is git-bash/MSYS, its bundled
> coreutils `link.exe` can shadow the MSVC linker on `PATH`. Run builds from
> an actual "Developer Command Prompt for VS" (or via `vcvarsall.bat`) if you
> hit a `link: extra operand` error.

## Project layout

```
src/            Rust backend (Tauri commands, tray, note storage)
ui/             Plain HTML/CSS/JS frontend (no bundler, no Node dependency)
capabilities/   Tauri 2 permission grants for the note/menu windows
icons/          App icon set (multi-resolution .ico + PNGs)
```

No React, no Vite, no `node_modules` — the frontend is static HTML/CSS/JS
served directly from `ui/`, kept intentionally simple to match the app's
"lightweight" goal.

## Data & privacy

Notes are stored locally as JSON under your Windows user profile
(`%APPDATA%/io.github.caktoy.stictyrust/`). Nothing is sent anywhere.

## License

[MIT](LICENSE)

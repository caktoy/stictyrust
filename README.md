# StictyRust 📝

<p align="center">
  <img src="docs/screenshots/hero-banner.png" alt="StictyRust banner" width="100%">
</p>

<p align="center">
  <a href="https://github.com/caktoy/stictyrust/releases/latest"><img src="https://img.shields.io/github/v/release/caktoy/stictyrust?label=release" alt="Latest release"></a>
  <a href="https://github.com/caktoy/stictyrust/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/caktoy/stictyrust/release.yml?label=build" alt="Build status"></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-informational" alt="Platforms">
  <img src="https://img.shields.io/badge/built%20with-Tauri%202-24c8db" alt="Built with Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/caktoy/stictyrust" alt="License"></a>
</p>

A lightweight, modern sticky-notes widget for **Windows, macOS, and Linux** —
built with [Tauri 2](https://tauri.app) (Rust) instead of Electron, so it runs
on a fraction of the RAM and disk footprint of the usual notes-widget app
while still feeling fast and native.

Each note is its own small, borderless, always-on-top-capable window. A
background tray icon keeps everything running and lets you manage every note
from one place, even with all of them hidden.

## Contents

- [Features](#features)
- [Screenshots](#screenshots)
- [Installing](#installing)
- [Building from source](#building-from-source)
- [Project layout](#project-layout)
- [Data & privacy](#data--privacy)
- [License](#license)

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

## Screenshots

**Floating context menu** — its own small OS window, opened at the cursor,
created once and reused, so right-click feels instant and native:

<img src="docs/screenshots/context-menu.png" alt="Floating context menu" width="220">

**Light notes & dark appearance**, side by side:

<img src="docs/screenshots/light-vs-dark.png" alt="Light vs dark mode" width="100%">

## Installing

Grab the latest installer for your platform from the
[Releases](../../releases) page:

| Platform | File |
| --- | --- |
| Windows | `StictyRust_<version>_x64-setup.exe` (NSIS, recommended) or `StictyRust_<version>_x64_en-US.msi` |
| macOS (Apple Silicon) | `StictyRust_<version>_aarch64.dmg` |
| macOS (Intel) | `StictyRust_<version>_x64.dmg` |
| Linux (Debian/Ubuntu) | `StictyRust_<version>_amd64.deb` |
| Linux (Fedora/RHEL) | `StictyRust-<version>-1.x86_64.rpm` |
| Linux (portable) | `StictyRust_<version>_amd64.AppImage` |

Run it, and StictyRust starts in your system tray (menu bar on macOS).
Right-click the tray icon to create your first note.

> On macOS, since these builds aren't notarized/signed yet, you may need to
> right-click the app → **Open** the first time (or run
> `xattr -d com.apple.quarantine /Applications/StictyRust.app` after moving
> it there) to bypass Gatekeeper.

## Building from source

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [Tauri CLI](https://v2.tauri.app/reference/cli/): `cargo install tauri-cli --locked`
- **Windows:** [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
  with the "Desktop development with C++" workload (MSVC linker)
- **Linux:** `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`,
  `patchelf`, `libgtk-3-dev` (Debian/Ubuntu package names; see
  [Tauri's prerequisites guide](https://v2.tauri.app/start/prerequisites/)
  for your distro)
- **macOS:** Xcode Command Line Tools

### Build

```bash
# Debug build + run
cargo tauri dev

# Release build (binary only)
cargo build --release

# Release build + installers (under target/release/bundle/)
cargo tauri build
```

> **Windows + git-bash note:** if your shell is git-bash/MSYS, its bundled
> coreutils `link.exe` can shadow the MSVC linker on `PATH`. Run builds from
> an actual "Developer Command Prompt for VS" (or via `vcvarsall.bat`) if you
> hit a `link: extra operand` error.

### Cross-platform CI

[`.github/workflows/release.yml`](.github/workflows/release.yml) builds and
publishes native installers for Windows, macOS (Intel + Apple Silicon), and
Linux automatically whenever a `v*` tag is pushed, via
[`tauri-apps/tauri-action`](https://github.com/tauri-apps/tauri-action). It
can also be triggered manually (`workflow_dispatch`) against an existing tag
to backfill platforms onto a release.

## Project layout

```
src/            Rust backend (Tauri commands, tray, note storage)
ui/             Plain HTML/CSS/JS frontend (no bundler, no Node dependency)
capabilities/   Tauri 2 permission grants for the note/menu windows
icons/          App icon set (.ico, .icns, and PNGs for every platform)
.github/        CI workflow for cross-platform release builds
```

No React, no Vite, no `node_modules` — the frontend is static HTML/CSS/JS
served directly from `ui/`, kept intentionally simple to match the app's
"lightweight" goal.

## Data & privacy

Notes are stored locally as JSON in your OS's standard app-data location
(e.g. `%APPDATA%/io.github.caktoy.stictyrust/` on Windows,
`~/Library/Application Support/io.github.caktoy.stictyrust/` on macOS,
`~/.local/share/io.github.caktoy.stictyrust/` on Linux). Nothing is sent
anywhere.

## License

[MIT](LICENSE)

<div align="center">

<img src="assets/images/icon.png" alt="FMeow" width="88">

# FMeow

A multi-platform desktop proxy client written entirely in Rust, driven by the Meow kernel.

**English** · [简体中文](README_zh_CN.md)

[![Nightly](https://img.shields.io/badge/nightly-releases-8A2BE2?style=flat-square)](https://github.com/Lanliy-Sama/FMeow/releases/tag/Nightly)
[![License](https://img.shields.io/github/license/Lanliy-Sama/FMeow?style=flat-square)](LICENSE)

[Download](#download) · [Build from source](#build-from-source) · [Porting notes](PORTING.md)

</div>

## Features

- **Pure Rust**: the interface is built with [gpui](https://crates.io/crates/gpui) — no Flutter, no web view, no
  scripting language anywhere in the app.
- **Meow kernel** with rule, global and direct routing, proxy groups, per-group latency tests, system proxy and TUN.
- **Dashboard you can edit**: fourteen widget slots you can hide, reorder and re-show from a built-in slot sheet.
- **Subscriptions** from a link, added and edited in the app, applied by the kernel immediately.
- **Live views**: connections with per-connection closes, level-filtered logs with pause, memory and rule counts.
- **Traffic usage** from the kernel's ledger: a trend per day, week or month, a summary ring and host rankings.
- **Themes**: HCT-derived palettes in eight seeds, light and dark, pure black, persisted through the kernel's
  `/storage` KV store.
- **Prism-style design tokens** ported one-to-one from the [prism_ui](https://github.com/chen08209/prism_ui)
  component library: typography, corners, shadows and the dashboard's grid.

## Download

Automated builds land in the [Nightly release](https://github.com/Lanliy-Sama/FMeow/releases/tag/Nightly) after every
push:

| Platform | Artifact |
| --- | --- |
| Windows | `fmeow-gpui-windows` |
| macOS | `fmeow-gpui-macos` |
| Linux | `fmeow-gpui-linux` |

## Build from source

You need only a [Rust](https://rustup.rs/) toolchain. On Linux, gpui also needs the usual system libraries:

```bash
sudo apt-get install -y libfontconfig1-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcb1-dev libxkbcommon-x11-dev libvulkan-dev libgl1-mesa-dev
```

```bash
git clone https://github.com/Lanliy-Sama/FMeow.git
cd FMeow/gpui
cargo build --release   # or: make build from the repository root
```

The binary lands in `gpui/target/release/fmeow-gpui`. It talks to the Meow kernel's external controller at
`http://127.0.0.1:9090` (override with `MEOW_ENDPOINT`, authenticate with `MEOW_SECRET`), and can launch the kernel
itself from `MEOW_BIN` with `MEOW_CONFIG` and `MEOW_HOME`.

`services/helper` holds a small Rust helper crate used by tooling. `make help` lists the remaining build and check
targets.

## License

FMeow is released under the [GPL-3.0 license](LICENSE).

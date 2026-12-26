<div align="center">

<img src="assets/images/icon.png" alt="FMeow" width="88">

# FMeow

一个完全用 Rust 编写的多平台桌面代理客户端，由 Meow 内核驱动。

[English](README.md) · **简体中文**

[![Nightly](https://img.shields.io/badge/nightly-releases-8A2BE2?style=flat-square)](https://github.com/Lanliy-Sama/FMeow/releases/tag/Nightly)
[![License](https://img.shields.io/github/license/Lanliy-Sama/FMeow?style=flat-square)](LICENSE)

[下载](#下载) · [从源码构建](#从源码构建) · [移植说明](PORTING.md)

</div>

## 特性

- **纯 Rust**：界面基于 [gpui](https://crates.io/crates/gpui) 构建——没有 Flutter、没有 WebView、没有任何脚本语言。
- **Meow 内核**：规则/全局/直连分流、策略组、分组延迟测试、系统代理与 TUN。
- **可编辑的仪表盘**：十四个卡片槽位，可在内置槽位表中隐藏、排序、恢复。
- **订阅**：一条链接即可添加，应用内直接编辑，内核立即生效。
- **实时视图**：连接（可单条关闭）、按级别筛选可暂停的日志、内存与规则计数。
- **流量使用**：来自内核 ledger 的日/周/月趋势、汇总环与主机排行。
- **主题**：八种种子的 HCT 派生色板、明暗两套、纯黑模式，通过内核的 `/storage` KV 持久化。
- **Prism 风格设计令牌**：字号、圆角、阴影与仪表盘网格均从
  [prism_ui](https://github.com/chen08209/prism_ui) 组件库逐一移植。

## 下载

每次推送后，自动构建会进入 [Nightly release](https://github.com/Lanliy-Sama/FMeow/releases/tag/Nightly)：

| 平台 | 产物 |
| --- | --- |
| Windows | `fmeow-gpui-windows` |
| macOS | `fmeow-gpui-macos` |
| Linux | `fmeow-gpui-linux` |

## 从源码构建

只需要 [Rust](https://rustup.rs/) 工具链。Linux 上 gpui 还需要常规系统库：

```bash
sudo apt-get install -y libfontconfig1-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcb1-dev libxkbcommon-x11-dev libvulkan-dev libgl1-mesa-dev
```

```bash
git clone https://github.com/Lanliy-Sama/FMeow.git
cd FMeow/gpui
cargo build --release   # 或在仓库根目录执行 make build
```

产物在 `gpui/target/release/fmeow-gpui`。应用通过 Meow 内核的外部控制器
`http://127.0.0.1:9090` 通信（`MEOW_ENDPOINT` 可覆盖，`MEOW_SECRET` 鉴权），也可以用
`MEOW_BIN`、`MEOW_CONFIG`、`MEOW_HOME` 自行启动内核。

`services/helper` 是工具链使用的小型 Rust 辅助 crate。`make help` 列出其余构建与检查目标。

## 许可

FMeow 以 [GPL-3.0](LICENSE) 发布。

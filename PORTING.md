# FMeow → GPUI + Meow 移植方案（工作稿）

## 目标
1. Flutter 前端 → GPUI，像素级还原（同一套设计常量）。
2. 内核 Mihomo/Concord → meow-rs（REST external controller，默认 `127.0.0.1:9090`）。
3. 每次构建自动上传 Release 的 `Nightly` tag。

## 分层
```
gpui/                    # 新前端（当前实现）
  src/theme.rs           # 设计令牌：颜色/字号/圆角/行高/断点（1:1 移植）
  src/theme/schemes.rs   # HCT 预计算色板：8 个种子 × 明暗 × 36 字段
  src/icons.rs           # 24 网格矢量 glyph（canvas 路径 + 描边端帽圆点），60+ 枚
  src/ui.rs              # 共享控件：Card/Switch/Chip/TonalButton/IconButton/SegmentedControl/Divider
  src/app.rs             # 外壳：48/220 侧栏 + 80 底栏 + 窗口栏 + 八页路由
  src/meow/client.rs     # REST 客户端（Bearer secret，10s 超时）
  src/meow/ws.rs         # WS 订阅（/traffic /logs /memory /connections）
  src/meow/api.rs        # CoreApi 面 → Meow 端点映射
  src/meow/process.rs    # 引擎生命周期（子进程 meow -f config -d home + /version 探活）
  src/meow/convert.rs    # 流量/计数格式化（fixed(1)、K/M compact、delay 色阶）
  src/meow/models.rs     # serde 类型 + statistics/ledger 扩展模型
  src/meow/snapshot.rs   # 每秒不可变快照（替代 Riverpod providers）+ Command
  src/meow/runtime.rs    # 后台线程 tokio 轮询 /version /configs /proxies /connections /statistics /rules /providers /subscriptions /ledger，WS 日志与内存泵
  src/views/dashboard.rs # 桌面 4 列网格 + 双列流式 + 手机列表；状态/速率/出站/接管/槽位卡 + 连接表 + 组卡
  src/views/proxies.rs   # 1–3 泳道组列表 + 节点卡网格 + delay 药丸 + 组测速/折叠
  src/views/profiles.rs  # 订阅卡片网格（300 min，≤3 列）
  src/views/requests.rs  # 连接表（主机/规则/链路/流量/时间 + 单条关闭，maxRequests 2000）
  src/views/logs.rs      # 日志表（40 行高，等级筛选，全部/调试/信息/警告/错误）
  src/views/usage.rs     # 日/周/月趋势柱 + 汇总环 + 主机排行（ledger 数据源）
  src/views/resources.rs # 内核数字瓦片 + 提供者表 + 内核信息
  src/views/tools.rs     # 工具枢纽 + 常规（内核开关）+ 主题（外观/纯黑/种子）+ 关于
.github/workflows/nightly.yml  # 三平台构建 + Nightly release 上传
```

## 当前状态（2026-12-26）
- **构建全绿（Linux + Windows；macOS runner 排队时发布容错跳过）**：`Nightly`
  prerelease 由 Actions 自动发布，产物随当次成功平台而定。
- 一次原子提交 `1af455eb` 落库全部 18 个文件（blob SHA 逐一校验）+ 删除 5 个过渡模块；
  七轮编译修复收敛（194 → 48 → 1 → 6 → 5 → 0 → 6 → 5 → 3 → 0）。
- 功能批次：
  - A（`8cab54d6`）：日志暂停/清空、系统代理落地 OS（Windows 注册表 / Linux
    gsettings / macOS networksetup，`process::set_system_proxy`）
  - B（`36f10268`）：订阅添加对话框——名称/URL 两个 ASCII 行编辑器（`key_char`
    键入、Tab/Enter/Esc、`POST /api/subscriptions`），ADD 按钮已接通
  - C（`d37d2565`）：仪表盘编辑模式——`SLOTS` 注册表（14 槽位）、编辑态卡片
    角标移除、「添加卡片」入口、右侧槽位表弹层（开关各槽位）
  - D/E/F（`af8bab38` → `82b7b121`）：设置持久化（`GET/PUT /storage/fmeow`，
    启动加载、变更即存：主题/纯黑/种子/槽位/日志级别）；订阅**编辑与删除**
    （对话框预填 + `DELETE /api/subscriptions/{name}`，卡片新增编辑/删除按钮）；
    槽位**排序**（槽位表内上移/下移，`effective_order` 驱动网格）
  - 实测反馈（`e0e439e2`）：内核**自动启动**——二进制取应用旁或 PATH，
    `<home>/config.yaml` 缺失时写入启动配置（mixed-port 7890 + controller
    9090），控制器无响应即拉起；状态卡直接显示内核错误原文；设置面对齐
    Meow 真实 PATCH 面（`tcp-concurrent`、`find-process-mode`，移除
    Meow 不支持的 allow-lan 假开关，新增**开机自启**：注册表/autostart/
    LaunchAgent）；对话框与槽位表接入 gpui `Animation`（200ms ease_out_quint）
- 待办（按优先级）：
  - 配置预览页（profiles/preview：展示订阅贡献的节点/分组——需要把
    `/providers/proxies/{name}` 拉进快照）
  - 工具页其余子页（access/backup/developer/hotkey/navigation/font 等——多数
    需要内核配置文件编辑面，Meow REST 未暴露）
  - 对话框的 IME/中文输入（当前行编辑器仅 ASCII，URL 足够；中文需接
    gpui InputHandler/组合输入）
  - 槽位拖拽排序的拖拽形态（现为上移/下移按钮）

## 像素级还原的锚点（已从 Flutter 源码采集）
- `DashboardCorner`: desktopCard 32 / mobileCard 34 / block 20 / mobileBlock 22 / tab 16 / tableHeader 12 / badge 14
- 行高（标准/紧凑）：top 208/176、control 64/56、middle 176/152、summary 120/112（×textScale）
- 布局阈值：desktop 640、四列 860、标准四列 1040、标准高 824、移动列宽 560、maxColumnWidth 440
- ViewMode：mobile ≤600、laptop ≤840、desktop 更宽；cardSpacing 8/12/16
- 代理列：ceil(w/250)（tight +1 / loose −1，min 2）；profiles 列：300 min，≤3 列
- 编辑态遮罩：alpha 0.55
- 主色：0xFFF44847 + iOS 系统色板 8 色
- 流量文案：1 位小数 + B/KB/MB/GB/TB/PB；计数 <100000 千分位，否则英文 K/M
- 延迟色：<0 error、<600 success、其余 warning
- 窗口栏：Windows 32 高 / 46 宽按钮；macOS 28 高、红绿灯区 78×32
- 日志表（views/logs.dart）：行高 40、单元格内边距 10、列宽 time 100 / level 104 / source 152、表头圆角 12
- 用量页（views/usage/usage.dart）：双列阈值 840、排行条高 4 / 垂直内边距 11
- 用量汇总（usage_summary.dart）：汇总环 76、柱列宽 28/44、选中淡出 0.35、柱最小高 3、间距 (3,6)/(14,28)
- 测速（constant.dart）：超时档 [500,1000,2000,5000,8000] 默认 8000、守卫 30s、并发上限 32
- 工具页（views/tools.dart）：设置/其他两个 section 的入口清单

## JSON-RPC → Meow REST 映射（深度适配的核心）
| FMeow RPC | Meow 端点 |
|---|---|
| `config.general` | `GET /configs` |
| `config.patch` | `PATCH /configs` |
| `config.apply` | `PUT /configs?force=true` `{path}` |
| `proxy.watch`(快照) | `GET /proxies` |
| `proxy.select` | `PUT /proxies/{group}` `{name}` |
| `proxy.definition` | `GET /proxies/{name}` |
| `delay.test` | `GET /proxies/{name}/delay?timeout=&url=` |
| 组批量测速 | `GET /group/{name}/delay?timeout=&url=` → `{member: delay}`（无通过 504） |
| 解除固定 | `DELETE /proxies/{name}`（URLTest/Fallback unfix） |
| `provider.list/update` | `GET/PUT /providers/proxies[/{name}]`、`GET/PUT /providers/rules[/{name}]`、`GET /providers/proxies/{name}/healthcheck` |
| `rule.list` | `GET /rules` |
| `traffic.watch` | `WS /traffic`（周期 `{up,down}` 增量）+ `GET /statistics` 会话总量 |
| 用量页(drift DB) | `GET /traffic/ledger?by=host\|app\|policy\|interface&from=&to=`（62 天留存） |
| `connection.watch` | `GET /connections`（每秒轮询） |
| `connection.close` | `DELETE /connections/{id}` / `DELETE /connections` |
| `log.watch` | `WS /logs?level=` |
| 事件历史 | `GET /logbook?level=&kind=&subject=`（7 天留存） |
| `dns.clearCache` | `POST /cache/dns/flush` |
| `engine.state` | `GET /configs` + `GET /version`（探活） |
| 引擎重启 | 进程重启 + `PUT /configs?force=true` 重载 |
| meow 扩展 | `/statistics` `/traffic/ledger` `/logbook` `/api/subscriptions/*` |

WS 鉴权：upgrade 带 `Authorization: Bearer <secret>`，或 `?token=<secret>` 查询参数。
鉴权失败返回 `{"message":"Unauthorized"}`。

## CI / Nightly
- Rust Nightly + Cranelift 后端（`dtolnay/rust-toolchain@nightly` +
  `rustc-codegen-cranelift-preview`，`gpui/.cargo/config.toml` 启用
  `codegen-backend`，profile 取 `opt-level=2` / `panic=abort` / `strip` 的速度体积平衡档）。
- 内置内核：动态解析 `meow-rs/meow-rs` 最新预发布（Nightly 等价物，`Prerelease-Alpha`
  的 `meow-alpha-<sha>-<target>` 产物），与应用二进制同目录安装。
- 安装包（每平台仅出安装器，无便携包）：Windows Inno Setup `FMeow-setup-*.exe`、
  macOS `FMeow-*-macos.dmg`、Linux `fmeow_*_amd64.deb` + `.rpm` + `.AppImage`。
- `nightly.yml`：push 到任意分支触发（同分支新推送取消旧跑）；artifact 只收安装包文件，
  发布 job 统一 `gh release delete Nightly --cleanup-tag || true` +
  `gh release create Nightly ... --prerelease --target $GITHUB_SHA`；macOS 排队取消时容错跳过。

## 落库顺序
协作邀请已于 2026-12-20 接受（`PATCH /user/repository_invitations/352713061`，`push=True`）。
首版草稿一次提交落库；正式端口（theme/schemes/icons/ui/snapshot/runtime/app + 8 页面）以
Git Data API 单次原子提交落库（blob SHA 校验），此后每轮编译修复一个提交。

## 去 Flutter 化（`880923e8`，2026-12-26）
移植完成后，原 Flutter 前端一次性移除，使仓库尽可能保持 100% 纯 Rust：
- 删除 `lib/ test/ integration_test/ arb/ android/ linux/ macos/ windows/ plugins/`
  （含 Flutter↔Rust 桥接插件 rust_api 与 prism_ui 子模块）、`concord` 子模块
  （concord-net，C#）、`.run/`、`tool/` 下的全部 `.dart` 脚本与 `tool/src/`，以及
  `pubspec*`、`analysis_options.yaml`、`build*.yaml`、`lint_options.yaml`、`l10n.yaml`、
  `.metadata`、`.gitmodules`、Flutter 发布流水线 `.github/workflows/build.yaml`。
- 重写 `README.md` / `README_zh_CN.md` / `AGENTS.md` / `Makefile`（纯 Rust 目标：
  `make build` = `cargo build --release --manifest-path gpui/Cargo.toml`）与
  `.pre-commit-config.yaml`（去掉 dart 钩子）。
- 保留：`gpui/`、`services/helper`（Rust）、`assets*`（图像数据）、`site/` +
  `tool/` 的 shell/JS 站点脚本、`changelog*`、AI 配置目录。

## 与原版逐项对照报告（2026-12-30 审计）

对照 `lib/` 下 140 个视图文件、8 个页面与设置项逐项核验：

| 原版特性 | GPUI 状态 |
|---|---|
| 导航（`PageLabel` 9 项：dashboard/proxies/profiles/tools/logs/requests/resources/usage/dns） | 8 页已实现；`dns` 在原版中仅为未启用标签（`navigation.dart` 不产生该导航项），故不缺 |
| 仪表盘 4 列网格 / 双列流式 / 手机列表 + 行高/断点/间距 | 1:1 还原（`theme.rs` 常量直接采自 `layout.dart`） |
| 仪表盘 12 类卡片（status/networkSpeed/outboundMode/vpnButton/networkTakeover/serviceStatus/profiles/proxyGroups/connectionStats/intranetIp/memoryInfo/usageToday） | 全部实现，含 `usageToday` 今日流量与 7 日柱图；槽位显隐/排序/替换表可用 |
| 代理页 tab/list 双模式、组标签条、节点卡、延迟测试、排序/密度/隐藏超时 | 泳道+节点卡+测速+折叠已完成；排序/布局/隐藏超时菜单已补齐；tab 模式与标签条未做 |
| 配置页订阅卡网格、添加/编辑/删除/刷新 | 全部实现（含 `POST`/`DELETE /api/subscriptions`） |
| 请求页连接表、单条关闭、全部关闭 | 已实现；请求详情/HTTP 抓包/DNS 记录子页未做 |
| 日志页表格、等级筛选、暂停/清空 | 已实现；来源筛选与堆叠卡视图未做 |
| 流量使用页日/周/月、汇总环、趋势柱、主机/策略/接口三维度排行 | 全部实现 |
| 资源页、关于页 | 已实现 |
| 工具枢纽设置项（语言/主题/热键/备份恢复/高级配置/常规/免责声明/开发者/关于） | 全部实现；TUN 子页额外对齐 Meow 真实 PATCH 面 |
| 常规设置 6 组（启动与后台/请求/入站/连接/核心/日志） | 按原版重新分组，真实 Meow 字段全部接通；Meow REST 不暴露的字段（端口热改、allow-lan、认证账号）如实不提供假开关 |
| 主题设置 9 项（模式/纯黑/主题色/导航栏/标签动画/液态玻璃/侧栏模糊/列表图标/字体/字号） | 模式/纯黑/8 种子/导航栏/标签动画/玻璃三档/侧栏模糊/实心图标已实现；字体与字号滑块未做 |
| 动画 | 页面切换滑动/淡入、对话框与槽位表 200ms 淡入、侧栏 250ms 展开；原版卡片微交互（edit sway/lift）未做 |
| 液态玻璃 | `WindowBackgroundAppearance::Blurred` + 半透明表面 + 三档开关 + 持久化 |
| 内核与启动 | 自动拉起内置 meow-rs 预发布内核、CREATE_NO_WINDOW 无黑框、启动中友好文案 |
| 打包 | Inno / DMG / deb / rpm / AppImage 安装器，永久 Rust Nightly + Cranelift |

未达 100% 的部分（Meow REST 无法提供或属次级编辑面）：
- 配置编辑器/预览、自定义代理/规则/脚本/MITM/Tailscale 编辑页（原版约 60 个 Dart 文件，依赖 Concord 私有 RPC 与配置文件写入）
- 字体选择、字号滑块、标签条 tab 模式、请求详情抓包、槽位拖拽手势（现为按钮排序）
- 免责声明首次启动强制同意弹窗（现为工具页可查看）
- `gpui` crate 版本与平台依赖（Linux 需要 vulkan/fontconfig 等）在 Action 里以 apt 步骤解决。
- meow-rs 扩展端点（/statistics /traffic/ledger /logbook 等）已按官方文档核对；如 kernel 版本变动需回归。
- macOS runner 排队慢：发布 job 已容忍单平台缺席（`if: always()`），产物可能只有两平台。

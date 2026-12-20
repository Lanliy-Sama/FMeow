# FMeow → GPUI + Meow 移植方案（工作稿）

## 目标
1. Flutter 前端 → GPUI，像素级还原（同一套设计常量）。
2. 内核 Mihomo/Concord → meow-rs/meow-rs（REST external controller，默认 `127.0.0.1:9090`）。
3. 每次构建自动上传 Release 的 `Nightly` tag。

## 分层
```
gpui/                    # 新前端（本工作稿的实现目录）
  src/theme.rs           # 设计令牌：corner/row heights/breakpoints/颜色（1:1 移植）
  src/meow/client.rs     # REST 客户端（Bearer secret，10s 超时）
  src/meow/ws.rs         # WS 订阅（/traffic /logs /memory /connections）
  src/meow/api.rs        # CoreApi 面 → Meow 端点映射
  src/meow/engine.rs     # 引擎生命周期（子进程 meow -f config -d home + /version 探活）
  src/meow/convert.rs    # 流量/计数格式化（fixed(1)、K/M compact、delay 色阶）
  src/meow/models.rs     # serde 类型 + statistics/ledger 扩展模型
  src/meow/state.rs      # MeowState：流量采样/日志/连接/选择（maxLogs 1024 等）
  src/meow/subscriptions.rs # flume 泵：WS 帧 → MeowState
  src/views/dashboard.rs # 桌面 4 列网格 + 手机流式 + 编辑遮罩
  src/views/proxies.rs   # 组/节点网格 + delay 文案
  src/views/connections.rs # 请求表（7 列，maxRequests 2000）
  src/views/logs.rs      # 日志表（桌面表格/移动堆叠，等级筛选）
  src/views/profiles.rs  # 配置卡片网格（≤3 列，订阅用量副标题）
  src/views/usage.rs     # 日/周/月用量 + 三维度排行（ledger 数据源）
  src/views/tools.rs     # 设置/其他 section 入口清单（tools.dart 骨架）
  src/views/general.rs   # 常规设置：PATCH /configs 可达字段的开关/值行
  src/app.rs             # 侧栏(260/72)/底栏外壳 + 五页路由
.github/workflows/nightly.yml  # 三平台构建 + Nightly release 上传
```

## 像素级还原的锚点（已从 Flutter 源码采集）
- `DashboardCorner`: desktopCard 32 / mobileCard 34 / block 20 / mobileBlock 22 / tab 16 / tableHeader 12 / badge 14
- 行高（标准/紧凑）：top 208/176、control 64/56、middle 176/152、summary 120/112（×textScale）
- 布局阈值：desktop 640、四列 860、标准四列 1040、标准高 824、移动列宽 560、maxColumnWidth 440
- ViewMode：mobile ≤600、laptop ≤840、desktop 更宽；cardSpacing 8/12/16
- 代理列：ceil(w/250)（tight +1 / loose −1，min 2）；profiles 列：300 min，≤3 列
- 编辑态遮罩：alpha 0.55，200ms
- 主色：0xFFF44847 + iOS 系统色板 8 色
- 流量文案：1 位小数 + B/KB/MB/GB/TB/PB；计数 <100000 千分位，否则英文 K/M
- 延迟色：<0 error、<600 success、其余 warning
- 窗口栏：Windows 32 高 / 46 宽按钮；macOS 28 高、红绿灯区 78×32
- 日志表（views/logs.dart）：行高 40、单元格内边距 10、列宽 time 100 / level 104 / source 152、表头圆角 12
- 用量页（views/usage/usage.dart）：双列阈值 840、分段控件宽 300、排行条高 4 / 垂直内边距 11 / 最小填充 0.02
- 用量汇总（usage_summary.dart）：汇总环 76、柱列宽 28/44、选中淡出 0.35、柱最小高 3、间距 (3,6)/(14,28)
- 组标签条（proxies/group_tabs.dart）：条内边距 16、tab 间距 8、tab 内边距 16、渐隐 24
- 代理网格（proxies/list.dart）：表头内边距 10、网格间距 8、末行增长 10−8
- 测速（constant.dart）：超时档 [500,1000,2000,5000,8000] 默认 8000、守卫 30s、并发上限 32
- 工具页（views/tools.dart）：设置/其他两个 section 的入口清单 + 语言值行（跟随系统）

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
| `connection.watch` | `WS /connections`（快照在首帧） |
| `connection.close` | `DELETE /connections/{id}` / `DELETE /connections` |
| `log.watch` | `WS /logs?level=` |
| 事件历史 | `GET /logbook?level=&kind=&subject=`（7 天留存） |
| `dns.clearCache` | `POST /cache/dns/flush` |
| `engine.state` | `GET /configs` + `GET /version`（`{"hello":"meow"}` 探活） |
| 引擎重启 | 进程重启 + `PUT /configs?force=true` 重载 |
| meow 扩展 | `/statistics` `/traffic/ledger` `/logbook` `/dns/query` `/dns/results` `/metrics` `/storage/{key}` `/api/subscriptions/*` |

WS 鉴权：upgrade 带 `Authorization: Bearer <secret>`，或 `?token=<secret>` 查询参数
（`ws_url` 自动选择正确的 `?`/`&` 分隔符）。鉴权失败返回 `{"message":"Unauthorized"}`。

`CoreStateSync` 的 seq 对账在 Meow 下退化为「REST 写入 + WS 回读确认」：
选择写入后拉 `GET /proxies` 验证 `now`，替代 seq 通道。

## CI / Nightly
- `nightly.yml`：push 到任意分支触发；windows-2022 / ubuntu-latest / macos-latest 三平台 `cargo build --release`；artifact 上传后统一 `gh release delete Nightly --cleanup-tag || true` + `gh release create Nightly ... --prerelease --target $GITHUB_SHA`。

## 落库顺序
协作邀请已于 2026-12-20 接受（`PATCH /user/repository_invitations/352713061`，`push=True`）。
`.github/workflows/nightly.yml` + `gpui/`（全部草稿）+ 本文档按一次提交落库，
让首跑 CI 就能构建完整 crate；之后按 views 移植进度继续推送。

## 风险
- `gpui` crate 版本与平台依赖（Linux 需要 vulkan/fontconfig 等）在 Action 里以 apt 步骤解决。
- meow-rs 扩展端点（/statistics /traffic/ledger /logbook 等）已按官方文档核对；如 kernel 版本变动需回归。

# BMM BookMarkManager

macOS 上的 Chrome 书签死链检测工具。从本地 Chrome 书签文件读取 URL，通过 HTTP 请求判断链接是否失效，并在桌面应用中展示扫描进度、历史记录与聚合状态。

**版本：** 0.2.0  
**平台：** macOS + Google Chrome（Default 配置文件）

---

## 目录

- [项目能做什么](#项目能做什么)
- [整体架构](#整体架构)
- [端到端数据流](#端到端数据流)
- [核心功能逻辑](#核心功能逻辑)
  - [1. 书签读取与解析](#1-书签读取与解析)
  - [2. 死链检测](#2-死链检测)
  - [3. 扫描任务（桌面端）](#3-扫描任务桌面端)
  - [4. 历史记录与聚合](#4-历史记录与聚合)
  - [5. 「跳过已检测」](#5-跳过已检测)
  - [6. 桌面界面](#6-桌面界面)
  - [7. CLI 模式](#7-cli-模式)
- [数据存储](#数据存储)
- [如何运行](#如何运行)
- [打包为 macOS App](#打包为-macos-app)
- [已知限制](#已知限制)
- [开发与贡献](#开发与贡献)

---

## 项目能做什么

| 能力 | 说明 |
|------|------|
| 读取 Chrome 书签 | 解析 `Bookmarks` JSON，递归提取所有 URL |
| 死链检测 | HEAD 优先，必要时降级 GET；统一状态码判定 |
| 批量扫描 | 桌面端并发 5 路检测，独立进度弹窗 |
| 扫描历史 | 持久化到 `~/.bmm/`，最多保留 20 次 |
| 书签聚合视图 | 将当前书签与历史最新结果合并展示 |
| 智能跳过 | 仅跳过「上次检测为有效」的 URL |
| CLI 快速检测 | 终端扫描前 10 条并输出结果 |

---

## 整体架构

项目采用 **核心库 + 双入口** 结构：业务逻辑集中在 `mark-marker-mm`，CLI 与 Tauri 桌面应用共用同一套检测与解析代码。

```
┌─────────────────────────────────────────────────────────┐
│                     用户入口                             │
├──────────────────────────┬──────────────────────────────┤
│  CLI (src/main.rs)       │  Tauri 桌面 (src-tauri/)     │
│  终端输出，扫前 10 条     │  GUI + 历史 + 并发扫描        │
├──────────────────────────┴──────────────────────────────┤
│              mark-marker-mm 核心库 (src/)                │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐      │
│  │ bookmarks   │  │ checker     │  │ cli         │      │
│  │ 书签解析     │  │ HTTP 检测   │  │ 终端格式化   │      │
│  └─────────────┘  └─────────────┘  └─────────────┘      │
├─────────────────────────────────────────────────────────┤
│  Tauri 扩展层 (src-tauri/src/)                          │
│  lib.rs — Tauri 命令、扫描线程、全局进度                  │
│  history.rs — 历史聚合、skip 过滤逻辑                     │
└─────────────────────────────────────────────────────────┘
```

---

## 端到端数据流

```mermaid
flowchart TD
  ChromeFile["Chrome Bookmarks 文件"]
  Parse["bookmarks::extract_all_urls"]
  Filter["filter_bookmarks_for_scan\n可选: 跳过已有效 URL"]
  Scan["LinkChecker::check\n并发 5 路"]
  Progress["SCAN_PROGRESS 全局状态"]
  History["~/.bmm/scan_history.json"]
  Aggregate["get_aggregated_bookmarks\n按 URL 取最新结果"]
  UI["桌面 UI / CLI 输出"]

  ChromeFile --> Parse --> Filter --> Scan
  Scan --> Progress
  Scan --> History
  History --> Aggregate
  Progress --> UI
  Aggregate --> UI
  Parse --> Aggregate
```

**一次完整扫描的路径：**

1. 读取 Chrome 书签 JSON → 得到 `(名称, URL)` 列表  
2. 按用户选项过滤待扫 URL（数量上限 + 是否跳过已有效）  
3. 后台线程分批并发检测，实时写入 `ScanProgress`  
4. 扫描结束 → 写入历史文件 → 主界面刷新聚合列表  

---

## 核心功能逻辑

### 1. 书签读取与解析

**模块：** `src/bookmarks.rs`

**数据源路径（固定）：**

```
~/Library/Application Support/Google/Chrome/Default/Bookmarks
```

**解析逻辑：**

- Chrome 书签是 JSON，根结构包含三个区域：
  - `bookmark_bar`（书签栏）
  - `other_bookmarks`（其他书签）
  - `synced`（已同步）
- 节点类型：`folder`（文件夹，可嵌套）或 `url`（书签条目）
- `extract_all_urls()` 对三个区域递归遍历，收集所有 `(name, url)` 对

**输出：** 扁平化的书签 URL 列表，供扫描与聚合视图使用。

---

### 2. 死链检测

**模块：** `src/checker.rs`  
**核心类型：** `LinkChecker`（复用单个 HTTP Client，超时 20 秒）

**检测流程：**

```
对每个 URL:
  1. 发送 HEAD 请求
  2. 若 HEAD 成功且状态码可直接判定 → 返回结果
  3. 若 HEAD 失败，或返回 400–499（404/410/401/403 除外需直接判定的情况）→ 降级 GET
  4. GET 结果经 classify_status 统一判定
  5. 网络错误 / 超时 → 判定为失效
```

**状态码判定规则（`classify_status`）：**

| HTTP 状态码 | 判定 | 说明 |
|-------------|------|------|
| 200–399 | 有效 | 正常响应或重定向成功 |
| 401、403 | 有效 | 资源存在但访问受限，书签本身可能仍有效 |
| 404、410 | 失效 | 明确不存在 |
| 其他 4xx | 失效 | 如 400、405 等，通常表示 URL 不可用 |
| 5xx | 失效 | 服务端错误，不应标记为健康 |
| 网络/超时错误 | 失效 | 无法建立连接 |

**设计要点：**

- 404 在 HEAD 阶段直接判定，不再发 GET（避免 HEAD 404 但 GET 200 的误判）
- 405 等「HEAD 不支持」的情况会降级 GET 再判定
- 桌面扫描与 CLI 均在循环外创建 **一个** `LinkChecker`，线程内 `clone()` 复用连接池

---

### 3. 扫描任务（桌面端）

**模块：** `src-tauri/src/lib.rs` — 命令 `start_scan(count, skip_scanned)`

**启动前检查：**

- 若已有扫描在运行（`ScanProgress.is_running == true`）→ 拒绝重复启动
- 读取书签文件；失败则返回错误

**待扫 URL 选择：**

- `skip_scanned == false`：取书签列表前 `count` 条
- `skip_scanned == true`：调用 `filter_bookmarks_for_scan`（见下文）

**扫描执行：**

1. 初始化全局 `SCAN_PROGRESS`（总数、已检数、失效数、当前项等）
2. 打开 `scan-popup.html` 进度弹窗（680×520）
3. 后台线程启动，**并发数 = 5**：
   - 每批最多 5 个 URL 并行检测（`std::thread::scope`）
   - 每完成一批，结果追加到 `ScanProgress.items`
   - 支持 `abort_scan` 中止（`SCAN_ABORT` 原子标志）
4. 扫描结束：
   - `is_running = false`
   - 将本次结果写入历史（含用时 `elapsed_secs`）

**进度轮询：**

- 弹窗每 250ms 调用 `get_scan_progress` 刷新 UI
- 主界面每 1s 检测扫描是否结束，结束后刷新历史与聚合列表

---

### 4. 历史记录与聚合

**持久化路径：** `~/.bmm/scan_history.json`  
**保留策略：** 最多 20 条，新记录插入头部，超出截断

**单条历史结构（`HistoryEntry`）：**

| 字段 | 含义 |
|------|------|
| `id` | 自增 ID |
| `timestamp` | Unix 秒级时间戳 |
| `total` / `checked` / `dead_count` | 本次扫描统计 |
| `items` | 每条 URL 的检测结果（名称、URL、状态、是否失效、状态码） |
| `elapsed_secs` | 扫描耗时（秒） |

**聚合逻辑（`history::latest_scan_by_url`）：**

- 遍历全部历史记录
- 对每个 URL，保留 **时间戳最新** 的那条 `ScanItem` 作为当前状态
- `get_aggregated_bookmarks` 将 Chrome 当前书签列表与上述最新结果合并：
  - 有历史 → 显示最近检测状态、状态码、检测时间
  - 无历史 → 标记为「尚未检测」

---

### 5. 「跳过已检测」

**模块：** `src-tauri/src/history.rs` — `filter_bookmarks_for_scan`

**语义（重要）：**

勾选「跳过已检测」时，**不是**跳过「历史上出现过的所有 URL」，而是：

> 仅跳过 **最新聚合结果为有效（`is_dead == false`）** 的 URL。

因此以下 URL **仍会进入待扫队列**：

- 从未扫描过的书签  
- 上次检测为失效的书签（便于重扫验证是否恢复）

**空队列提示：**

若所有书签均已检测且均为有效 → 返回错误：  
`所有 N 个书签均已检测且均为有效，无需重复扫描`

---

### 6. 桌面界面

**主窗口（`frontend/index.html`）：**

| 区域 | 功能 |
|------|------|
| 书签信息 | 显示总书签数、Chrome 书签文件路径 |
| 扫描控制 | 指定数量、勾选跳过已检测、启动扫描 / 扫描全部 |
| 书签列表 | 聚合视图：按状态筛选（全部/失效/有效/未检测）、排序、点击 URL 复制 |
| 扫描历史 | 时间/状态筛选、点击查看某次扫描详情、清除历史 |

**进度弹窗（`frontend/scan-popup.html`）：**

- 实时进度条、有效/失效计数、耗时
- 逐条展示每个 URL 的检测状态
- 支持「取消扫描」「关闭」

**Tauri 命令一览：**

| 命令 | 作用 |
|------|------|
| `get_bookmarks_info` | 书签总数与文件路径 |
| `start_scan` | 启动后台扫描 |
| `get_scan_progress` | 获取当前扫描进度 |
| `abort_scan` | 中止扫描 |
| `get_scan_history` | 历史摘要列表 |
| `get_scan_history_detail` | 单条历史完整数据 |
| `get_scanned_urls` | 最新结果为有效的 URL 列表 |
| `get_aggregated_bookmarks` | 书签 + 最新检测状态 |
| `close_popup` | 关闭进度弹窗 |
| `clear_scan_history` | 清空历史 |

---

### 7. CLI 模式

**入口：** `cargo run`（根目录 `src/main.rs`）

**流程：**

1. 打印标题与 Chrome 书签路径  
2. 读取并解析书签  
3. 取前 **10** 条 URL  
4. 创建单个 `LinkChecker`，逐条检测并打印进度（✅ 有效 / ❌ 失效）  
5. 输出汇总与失效链接列表  

CLI 不写入历史文件，适合快速抽样验证。

---

## 数据存储

```
~/.bmm/
└── scan_history.json    # 扫描历史（JSON 数组，最多 20 条）
```

历史文件由桌面端扫描完成后自动创建/更新；清除历史通过界面「清除历史」按钮或 `clear_scan_history` 命令。

---

## 如何运行

### 开发模式（桌面 GUI）

```bash
cd src-tauri && cargo tauri dev
```

### CLI 快速检测

```bash
cargo run
```

### 测试与 Lint

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

---

## 打包为 macOS App

项目已启用 Tauri 打包（`bundle.active: true`）。Release 构建：

```bash
cd src-tauri
cargo tauri build
```

产物典型路径：

```
src-tauri/target/release/bundle/macos/BMM Debug.app
```

双击 `.app` 即可运行；也可生成 `.dmg` 便于分发。首次打开未签名构建时，若被 macOS 拦截，可右键 →「打开」。

---

## 已知限制

| 限制 | 说明 |
|------|------|
| 仅 Chrome Default | 不支持 Firefox、Safari，不支持多 Profile 切换 |
| 401/403 视为有效 | 无法区分「页面存在」与「需要登录才能访问」 |
| 无书签写回 | 仅检测与展示，不会自动删除或修改 Chrome 书签 |
| 并发固定为 5 | 大批量扫描可能触发目标站点限速 |
| 检测基于 HTTP | 不执行 JavaScript，SPA 或强 JS 依赖页面可能误判 |

---

## 开发与贡献

- 模块结构、Tauri 命令细节、测试说明见 [README-DEV.md](README-DEV.md)
- AI 辅助开发配置见 [CLAUDE.md](CLAUDE.md)

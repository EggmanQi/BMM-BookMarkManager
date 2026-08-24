# Mark Marker-MM - 开发指南

## 项目结构

```
BMM-BookMarkManager/
├── Cargo.toml                  # 工作空间根配置（mark-marker-mm 0.2.0）
├── src/
│   ├── lib.rs                  # 核心库入口
│   ├── main.rs                 # CLI 二进制入口
│   ├── bookmarks.rs            # Chrome 书签解析
│   ├── checker.rs              # 死链检测（LinkChecker + classify_status）
│   └── cli.rs                  # CLI 输出格式
├── src-tauri/
│   ├── Cargo.toml              # 桌面应用 0.2.0
│   ├── tauri.conf.json
│   ├── frontend/
│   │   ├── index.html          # 主界面
│   │   └── scan-popup.html     # 扫描进度弹窗
│   └── src/
│       ├── lib.rs              # Tauri 命令
│       ├── history.rs          # 历史聚合与 skip 逻辑
│       └── main.rs
├── README.md
└── README-DEV.md
```

## 架构

```
┌──────────────────────────────────────┐
│  CLI (main.rs)  │  Tauri (src-tauri) │
├──────────────────────────────────────┤
│  mark-marker-mm (lib)                │
│  ├── bookmarks.rs                    │
│  ├── checker.rs (LinkChecker)        │
│  └── cli.rs                          │
└──────────────────────────────────────┘
```

## 运行

```bash
# CLI
cargo run

# 桌面
cd src-tauri && cargo tauri dev

# 测试
cargo test --workspace

# Lint
cargo clippy --workspace --all-targets -- -D warnings
```

## checker 模块

- `LinkChecker`：复用 `reqwest::blocking::Client`，扫描时应只创建一次并 `clone()` 到工作线程
- `classify_status(code, method)`：统一 HTTP 状态码判定
- `is_dead_link(url)`：进程内 `LazyLock<LinkChecker>` 的兼容包装

判定规则摘要：

| 状态码 | is_dead |
|--------|---------|
| 200-399 | false |
| 401, 403 | false |
| 404, 410 | true |
| 其他 4xx | true |
| 500-599 | true |

## Tauri 命令

| 命令 | 说明 |
|------|------|
| `get_bookmarks_info` | 书签总数与文件路径 |
| `start_scan` | 后台扫描（`count`, `skip_scanned`） |
| `get_scan_progress` | 扫描进度（弹窗轮询） |
| `abort_scan` | 中止扫描 |
| `get_scan_history` | 历史摘要列表 |
| `get_scan_history_detail` | 单条历史详情 |
| `get_scanned_urls` | 最新结果为有效的 URL |
| `get_aggregated_bookmarks` | 书签 + 最新检测状态 |
| `close_popup` | 关闭进度窗 |
| `clear_scan_history` | 清空历史 |

## skip_scanned 语义

`history::urls_with_latest_alive` 按 URL 取历史中**最新**一条结果；仅当 `is_dead == false` 时跳过。曾失效或未扫描的 URL 会进入待扫队列。

## 测试

- `bookmarks` / `checker::tests`：单元测试
- `checker::http_tests`：wiremock 集成测试（`tokio::test` + `spawn_blocking` 调用 blocking client）
- `history::tests`：skip 过滤逻辑

## 后续计划

- 多浏览器 / Profile 路径配置
- 书签删除与导出
- 可配置并发数与超时

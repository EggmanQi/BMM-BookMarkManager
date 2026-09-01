# BMM BookMarkManager

<div align="center">

<img src="assets/logo.png" width="128" height="128" alt="BMM Logo">

📚 智能书签管理工具 - 自动检测失效链接并同步删除到 Chrome

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL%203.0-blue.svg)](LICENSE)
[![Chrome Extension: MIT](https://img.shields.io/badge/Extension-MIT-green.svg)](extension/LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2.x-orange)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-1.80+-orange)](https://www.rust-lang.org)

macOS 上的 Chrome 书签死链检测与同步工具

</div>

---

## ✨ 功能特性

### 🔍 书签检测
- 📊 批量扫描 Chrome 书签
- ⚡ 异步并发检测（可配置并发数）
- 🎯 智能过滤（跳过已检测的有效链接）
- 📈 实时进度展示
- 💾 历史记录持久化

### 🗑️ 智能删除 & 同步（v0.3.0 新增）
- ✅ 批量选择失效书签
- 🔒 三层安全确认机制
- 🔄 **自动同步到 Chrome**
- ☁️ **Google 账户云端同步**
- 📝 删除历史记录留痕

### 📊 数据管理
- 📅 历史记录管理（扫描 + 删除）
- 🔍 多维度筛选（时间、状态、类型）
- 📈 统计数据可视化
- 💾 JSON 格式持久化存储

---

## 🏗️ 架构设计

```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri 桌面应用 (GPL-3.0)                   │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  前端 UI (HTML/JS)                                    │  │
│  │  - 书签列表展示 & 批量选择                             │  │
│  │  - 删除按钮 & 确认对话框                              │  │
│  │  - 历史记录管理（扫描/删除）                           │  │
│  └────────────────┬─────────────────────────────────────┘  │
│                   │ Tauri IPC                               │
│  ┌────────────────▼─────────────────────────────────────┐  │
│  │  Rust 后端                                            │  │
│  │  - 异步 HTTP 检测 (reqwest)                          │  │
│  │  - SSRF 防护                                          │  │
│  │  - 结构化日志 (tracing)                              │  │
│  │  - delete_bookmarks 命令                             │  │
│  └────────────────┬─────────────────────────────────────┘  │
│                   │ HTTP (localhost:37521)                  │
│  ┌────────────────▼─────────────────────────────────────┐  │
│  │  HTTP 服务器 (warp)                                   │  │
│  │  - GET /pending  → 获取待处理删除请求                 │  │
│  │  - POST /result  → 接收删除结果                       │  │
│  │  - GET /status   → 健康检查                           │  │
│  └────────────────┬─────────────────────────────────────┘  │
└───────────────────┼─────────────────────────────────────────┘
                    │ HTTP 轮询 (Chrome Alarms API)
┌───────────────────▼─────────────────────────────────────────┐
│            Chrome Extension (MIT License)                   │
│  ┌──────────────────────────────────────────────────────┐  │
│  │  Service Worker (background.js)                      │  │
│  │  - Chrome Alarms API（自动启动 & 持久化）            │  │
│  │  - 书签索引 (URL → Chrome Bookmark ID)               │  │
│  │  - chrome.bookmarks.remove() 删除                    │  │
│  └──────────────────────────────────────────────────────┘  │
└───────────────────┬─────────────────────────────────────────┘
                    │
┌───────────────────▼─────────────────────────────────────────┐
│              Chrome 书签数据库                               │
│              + Google 账户云同步                             │
└─────────────────────────────────────────────────────────────┘
```

---

## 🚀 快速开始

### 环境要求

- **Rust**: 1.80+
- **Chrome**: 最新版本
- **操作系统**: macOS（Windows/Linux 部分支持）

### 1. 克隆仓库

```bash
git clone git@github.com:EggmanQi/BMM-BookMarkManager.git
cd BMM-BookMarkManager
```

### 2. 安装 Chrome Extension

1. 打开 Chrome：`chrome://extensions/`
2. 启用 **"开发者模式"**（右上角）
3. 点击 **"加载已解压的扩展程序"**
4. 选择项目中的 **`extension/`** 目录
5. 确认权限：`书签`、`设置闹钟`

📖 详细说明：[extension/INSTALL.md](extension/INSTALL.md)

### 3. 运行桌面应用

```bash
# 开发模式
cd src-tauri
cargo tauri dev

# 生产构建
cargo tauri build
```

### 4. 使用流程

#### 扫描书签

1. 设置扫描数量（或扫描全部）
2. 勾选 "跳过已检测"（可选）
3. 点击 "启动扫描"
4. 查看实时进度

#### 删除失效书签（新功能）

1. ☑️ 勾选要删除的书签
2. 🗑️ 点击 "删除选中 (N)"
3. ✅ 确认对话框中核对列表
4. 🔄 点击 "删除" → 自动同步到 Chrome
5. ☁️ Google 账户自动云同步到所有设备

#### 查看历史

- 切换到 "扫描历史" 标签
- 查看扫描和删除记录
- 点击记录查看详情

---

## ⚙️ 配置选项

通过环境变量配置（或创建 `.env` 文件）：

```bash
# HTTP 请求配置
BMM_TIMEOUT_SECS=10              # 请求超时时间（秒）
BMM_MAX_REDIRECTS=5              # 最大重定向次数
BMM_USER_AGENT="BMM/1.0"         # User-Agent

# 并发控制
BMM_DESKTOP_CONCURRENCY=5        # 桌面应用并发数

# 历史记录
BMM_MAX_HISTORY_ENTRIES=100      # 最大历史记录条数

# SSRF 防护
BMM_ALLOW_PRIVATE_IPS=false      # 是否允许私有 IP
BMM_ALLOWED_SCHEMES=http,https   # 允许的协议
```

---

## 📁 项目结构

```
BMM-BookMarkManager/
├── src/                          # Rust 核心库
│   ├── bookmarks.rs              # Chrome 书签解析
│   ├── checker.rs                # HTTP 链接检测
│   ├── config.rs                 # 配置管理
│   └── lib.rs                    # 库入口
│
├── src-tauri/                    # Tauri 桌面应用 (GPL-3.0)
│   ├── src/
│   │   ├── lib.rs                # Tauri 主逻辑
│   │   ├── history.rs            # 历史记录管理
│   │   └── bookmark_server.rs    # HTTP 服务器
│   ├── frontend/
│   │   ├── index.html            # 主界面
│   │   └── scan-popup.html       # 扫描进度窗口
│   └── Cargo.toml
│
├── extension/                    # Chrome Extension (MIT)
│   ├── manifest.json             # Extension 配置
│   ├── background.js             # Service Worker
│   ├── INSTALL.md                # 安装指南
│   ├── PRODUCTION_TEST.md        # 生产测试指南
│   └── LICENSE                   # MIT License
│
├── DEBUG_GUIDE.md                # 调试指南
├── FEATURE_SUMMARY.md            # 功能总结
├── LICENSE                       # GPL-3.0 (桌面应用)
└── README.md                     # 本文件
```

---

## 🔒 安全特性

### 1. SSRF 防护
- ✅ 阻止内网 IP 访问（10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16）
- ✅ 阻止本地回环地址（127.0.0.0/8, ::1）
- ✅ 协议白名单（仅允许 http/https）

### 2. 删除安全（三层确认）
- ✅ UI 勾选框确认
- ✅ 删除按钮点击
- ✅ 确认对话框二次确认
- ✅ 历史记录留痕（可追溯）

### 3. Chrome Extension 安全
- ✅ Manifest V3（最新标准）
- ✅ 最小权限原则（仅 bookmarks + alarms）
- ✅ localhost 限制（仅允许 localhost:37521）

### 4. 日志系统
- ✅ 结构化日志（tracing）
- ✅ 环境变量控制日志级别（`RUST_LOG=debug`）
- ✅ 敏感信息过滤

---

## 🧪 测试

### 桌面应用测试

```bash
cd src-tauri
cargo test
```

### Extension 生产测试

参考：[extension/PRODUCTION_TEST.md](extension/PRODUCTION_TEST.md)

**验收标准：**
- [ ] Chrome 重启后自动工作（无需打开 DevTools）
- [ ] Service Worker 休眠后自动恢复
- [ ] 删除成功率 > 95%
- [ ] 平均响应时间 < 5 秒

---

## 📊 性能指标

- **并发检测**: 5 个链接/次（可配置）
- **平均响应**: < 5 秒/批次
- **删除同步**: < 2 秒
- **内存占用**: ~50MB（桌面应用）
- **Extension 轮询**: 每 6 秒（Chrome Alarms API）

---

## 🗺️ 版本历史

### v0.3.0 (当前) - 2026-08-27
- ✅ **新增**：批量删除书签功能
- ✅ **新增**：Chrome Extension 集成
- ✅ **新增**：自动同步到 Chrome + Google 云端
- ✅ **新增**：删除历史记录
- ✅ **修复**：Chrome Alarms API 持久化机制
- ✅ **优化**：HTTP 服务器通信

### v0.2.0 - 2024-06-16
- ✅ 书签检测核心功能
- ✅ 历史记录管理
- ✅ 聚合视图
- ✅ 跳过已检测功能

### 路线图

#### v0.4.0 (计划中)
- [ ] 导出备份功能
- [ ] 撤销删除
- [ ] Extension 更新通知
- [ ] 删除统计报表

#### v0.5.0 (未来)
- [ ] Edge / Firefox 支持
- [ ] 云端备份
- [ ] 定时自动扫描

---

## 🤝 贡献指南

欢迎贡献代码！请遵循以下步骤：

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

### 代码规范

- Rust: `cargo fmt` + `cargo clippy`
- JavaScript: ESLint + Prettier
- Git Commit: Conventional Commits

---

## 📄 许可证

本项目采用 **双许可证** 模式：

### 桌面应用（`/src-tauri`, `/src`）
- **GPL-3.0** - 详见 [LICENSE](LICENSE)
- 衍生作品必须开源
- 保护用户自由和软件自由

### Chrome Extension（`/extension`）
- **MIT License** - 详见 [extension/LICENSE](extension/LICENSE)
- 宽松许可，可自由使用
- 便于集成和分发

---

## 🙏 致谢

- [Tauri](https://tauri.app) - 跨平台桌面应用框架
- [Reqwest](https://github.com/seanmonstar/reqwest) - HTTP 客户端
- [Warp](https://github.com/seanmonstar/warp) - Web 框架
- [Tracing](https://github.com/tokio-rs/tracing) - 日志系统
- Chrome Extensions API - 浏览器集成
- [Recraft.ai](https://www.recraft.ai) - Logo 设计与 AI 生成

---

## 📞 联系方式

- **作者**: EggmanQi
- **GitHub**: [@EggmanQi](https://github.com/EggmanQi)
- **问题反馈**: [Issues](https://github.com/EggmanQi/BMM-BookMarkManager/issues)

---

## 🔗 相关文档

- [Extension 安装指南](extension/INSTALL.md)
- [生产环境测试](extension/PRODUCTION_TEST.md)
- [调试指南](DEBUG_GUIDE.md)
- [功能总结](FEATURE_SUMMARY.md)

---

<div align="center">

**如果觉得有用，请给个 ⭐️ Star！**

Made with ❤️ and Rust

</div>

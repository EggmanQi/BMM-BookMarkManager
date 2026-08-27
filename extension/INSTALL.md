# BMM Chrome Extension 安装指南

## 功能说明

BMM Bookmark Sync Helper 是一个 Chrome Extension，用于与 BMM 桌面应用通信，实现书签删除的自动同步。

## 安装步骤

### 1. 加载 Extension

1. 打开 Chrome 浏览器，在地址栏输入：`chrome://extensions/`
2. 右上角启用"开发者模式"（Developer mode）
3. 点击"加载已解压的扩展程序"（Load unpacked）
4. 选择项目中的 `extension/` 目录
5. 确认 Extension 已启用（绿色勾选）

### 2. 验证安装

1. 在 Extension 页面，你应该能看到：
   - 名称：**BMM Bookmark Sync Helper**
   - 版本：1.0.0
   - 状态：已启用
   
2. 打开 Chrome 开发者工具（F12），切换到 Console 标签
3. 你应该能看到日志：
   ```
   [BMM] Bookmark Sync Helper 已加载
   [BMM] 正在初始化书签索引...
   [BMM] 索引完成，共 XXX 个书签
   [BMM HTTP] 开始轮询 HTTP 服务器
   ```

## 工作原理

### HTTP 通信模式

1. **Extension 启动**
   - 扫描所有 Chrome 书签，建立 URL → Bookmark ID 映射
   - 监听书签变化，自动更新索引
   - 每 2 秒轮询一次 `http://localhost:37521/pending`

2. **删除流程**
   - 用户在 BMM 桌面应用中选择失效书签并点击"删除"
   - 桌面应用将删除请求发送到 HTTP 服务器的队列
   - Extension 轮询到请求，调用 `chrome.bookmarks.remove()` 删除书签
   - Extension 将结果发送回 `http://localhost:37521/result`
   - 桌面应用收到结果，更新历史记录

3. **云端同步**
   - Chrome 自动将书签变更同步到 Google 账户
   - 所有登录同一账户的设备会自动同步删除

## 常见问题

### Q: Extension 无法连接到桌面应用？

**A:** 确保：
1. BMM 桌面应用正在运行
2. HTTP 服务器已启动（端口 37521）
3. 查看桌面应用日志：应显示 "HTTP 服务器启动在 http://localhost:37521"

### Q: 删除操作超时？

**A:** 可能原因：
1. Extension 未安装或未启用
2. Chrome 没有运行
3. 网络防火墙阻止了 localhost 连接

打开 Extension 的 Service Worker 控制台查看详细日志。

### Q: 如何查看 Extension 日志？

**A:** 
1. 打开 `chrome://extensions/`
2. 找到 "BMM Bookmark Sync Helper"
3. 点击 "Service Worker" 下的 "查看视图"
4. 在弹出的开发者工具中查看 Console 日志

## 技术细节

- **Manifest Version**: 3
- **权限**: `bookmarks`, `http://localhost:37521/*`
- **轮询间隔**: 2000ms
- **通信协议**: HTTP JSON
- **索引方式**: 内存映射 (URL → Chrome Bookmark ID)

## 卸载

如果不再需要此 Extension：

1. 打开 `chrome://extensions/`
2. 找到 "BMM Bookmark Sync Helper"
3. 点击"移除"按钮
4. 确认删除

注意：卸载 Extension 后，桌面应用将无法删除 Chrome 书签。

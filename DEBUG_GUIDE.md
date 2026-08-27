# 删除功能调试指南

## 问题排查流程

### Step 1: 检查 Tauri 应用

1. 运行 `cargo tauri dev`
2. 查看终端输出，应该看到：
   ```
   INFO mark_marker_mm_desktop: BMM BookMarkManager Desktop 启动
   INFO 正在启动 HTTP 服务器，端口: 37521
   INFO HTTP 服务器启动在 http://localhost:37521
   ```

3. 如果看不到 "HTTP 服务器启动在..."，说明服务器启动失败

### Step 2: 检查 Chrome Extension

1. 打开 `chrome://extensions/`
2. 找到 "BMM Bookmark Sync Helper"
3. 确认：
   - ✅ 已启用（开关是蓝色）
   - ✅ Service Worker 状态显示 "正在运行" 或有 "查看" 链接

4. 点击 "Service Worker" 下的 "查看视图"（inspect views）
5. 在弹出的 DevTools 中，查看 Console 标签页
6. 应该看到：
   ```
   [BMM] Bookmark Sync Helper 已加载
   [BMM] 正在初始化书签索引...
   [BMM] 索引完成，共 XXX 个书签
   [BMM HTTP] 开始轮询 HTTP 服务器
   ```

7. **如果看不到这些日志**，说明 Extension 没有正确启动
   - 尝试禁用后重新启用
   - 或者点击 "重新加载"（刷新图标）

### Step 3: 测试 HTTP 连接

在 Extension 的 DevTools Console 中，每 2 秒应该看到轮询日志（可能被静默）。

**手动测试连接：**

在 Extension DevTools Console 中输入：

```javascript
fetch('http://localhost:37521/status')
  .then(r => r.json())
  .then(d => console.log('Server响应:', d))
  .catch(e => console.error('连接失败:', e))
```

应该看到：
```
Server响应: {status: "ok"}
```

**如果看到错误**：
- `net::ERR_CONNECTION_REFUSED` → 服务器没有运行
- `CORS error` → 服务器运行了但 CORS 配置有问题
- `Failed to fetch` → 网络或防火墙问题

### Step 4: 测试删除流程

1. 在 Tauri 应用中：
   - 扫描书签（如果还没有）
   - 勾选 1-2 个书签（建议先测试非重要书签）
   - 点击 "删除选中" 按钮
   - 确认对话框出现 ✅
   - 点击 "删除" 按钮

2. 观察 Tauri 应用终端日志：
   ```
   INFO 已提交删除请求: req_XXXXX
   ```

3. 观察 Extension DevTools Console：
   ```
   [BMM HTTP] 收到删除请求: {request_id: "req_XXXXX", ...}
   [BMM HTTP] 成功删除: https://example.com
   [BMM HTTP] 删除完成: {deleted: 1, errors: []}
   [BMM HTTP] 结果已发送到服务器
   ```

4. 观察 Tauri 应用终端日志：
   ```
   INFO 收到 Extension 删除结果: DeleteResponse { request_id: "req_XXXXX", deleted: 1, ... }
   ```

5. 前端应该弹出提示：
   ```
   ✅ 成功删除 1 个书签
   ```

## 常见问题

### Q1: Extension DevTools 看不到任何日志

**解决方案：**
1. 确认 Extension 已启用
2. 重新加载 Extension
3. 刷新 DevTools（关闭后重新打开）
4. 检查 `extension/background.js` 是否正确加载

### Q2: 提示 "删除请求超时"

**可能原因：**
1. Extension 未安装或未启用
2. Extension 无法连接到 localhost:37521
3. Extension 轮询失败

**解决方案：**
- 按 Step 3 测试 HTTP 连接
- 检查浏览器是否阻止了 localhost 访问

### Q3: 删除后书签仍然存在

**可能原因：**
1. Extension 找不到书签 ID（URL 不匹配）
2. Chrome API 调用失败

**调试方法：**

在 Extension DevTools Console 中检查索引：
```javascript
// 查看索引中有多少书签
console.log('索引数量:', Object.keys(urlToIdMap).length)

// 查找特定 URL
console.log('测试URL的ID:', urlToIdMap['https://example.com'])
```

### Q4: 删除提示成功但 Chrome 书签还在

**可能原因：**
- Extension 返回了 success 但实际删除失败
- Chrome 同步延迟

**解决方案：**
1. 打开 `chrome://bookmarks/` 手动刷新
2. 检查 Extension 日志中是否有 `chrome.runtime.lastError`
3. 重启 Chrome

## 获取完整日志

### Tauri 应用日志

```bash
cd src-tauri
RUST_LOG=debug cargo tauri dev > tauri.log 2>&1
```

### Extension 日志

1. 打开 Extension DevTools
2. 右键 Console 区域
3. 选择 "Save as..." 保存日志

## 手动测试删除 API

### 1. 测试 /pending 端点

```bash
curl http://localhost:37521/pending
```

应该返回 `null`（无待处理请求）

### 2. 模拟删除请求

在 Tauri 应用的 DevTools Console 中：

```javascript
await window.__TAURI_INTERNALS__.invoke('delete_bookmarks', {
  bookmarkUrls: ['https://example.com'],
  bookmarkNames: ['Example']
})
```

观察：
- Tauri 终端应该显示 "已提交删除请求"
- Extension 应该收到请求并处理
- 30 秒后返回结果或超时

## 需要帮助？

如果以上步骤无法解决问题，请提供：

1. **Tauri 启动日志**（完整输出）
2. **Extension DevTools Console 截图**
3. **错误信息**（如果有）
4. **你在哪一步卡住了**

这样我可以更准确地定位问题。

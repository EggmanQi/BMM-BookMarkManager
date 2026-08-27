# 生产环境测试指南

## ✅ 修改内容

已添加 Chrome Alarms API 支持，确保 Service Worker 能够：
- ✅ Chrome 启动时自动激活
- ✅ 定期自动唤醒（每 6 秒）
- ✅ 休眠后自动恢复
- ✅ 无需手动打开 DevTools

## 📦 更新 Extension

### 1. 重新加载 Extension

1. 打开 `chrome://extensions/`
2. 找到 **"BMM Bookmark Sync Helper"**
3. 点击 **"重新加载"** 按钮（刷新图标）
4. 等待 2-3 秒

### 2. 验证权限

在 Extension 卡片上，应该看到：
```
权限：书签、设置闹钟
```

如果只看到 "权限：书签"，说明没有重新加载成功，需要：
1. 删除 Extension
2. 重新加载 extension/ 目录

## 🧪 测试步骤

### Test 1: 验证自动启动

**目标：** 确认 Extension 在 Chrome 重启后能自动工作

1. **完全关闭 Chrome**
   - Mac: `Cmd+Q`
   - Windows: 右键任务栏图标 → 退出

2. **重新启动 Chrome**

3. **不要打开 DevTools**，直接测试：
   - 打开 BMM 桌面应用（`cargo tauri dev`）
   - 扫描书签
   - 选择 1-2 个书签
   - 点击"删除选中" → 确认删除

4. **观察 Tauri 终端日志**：
   ```
   INFO 已提交删除请求: req_XXXXX
   INFO 收到 Extension 删除结果: DeleteResponse { ... }
   ```

5. **预期结果：**
   - ✅ 无需打开 DevTools
   - ✅ 删除成功
   - ✅ 前端弹出 "✅ 成功删除 X 个书签"

### Test 2: 验证 Service Worker 休眠恢复

**目标：** 确认 Service Worker 休眠后能自动恢复

1. **打开 Extension DevTools**（只是为了观察）
   - `chrome://extensions/` → 点击 "service worker"

2. **观察 Console 日志**：
   ```
   [BMM HTTP] Service Worker 启动，初始化 Alarm
   [BMM HTTP] 已设置 Alarm 定时器，间隔: 0.1 分钟
   [BMM HTTP] Alarm 触发，执行轮询
   ```

3. **等待 30-60 秒不操作**

4. **Service Worker 会显示 "已停用"**（这是正常的）

5. **在 BMM 应用中触发删除操作**

6. **观察：**
   - Service Worker 自动恢复为 "活动"
   - 删除请求被处理
   - ✅ 功能正常工作

### Test 3: 端到端测试（推荐）

**目标：** 模拟真实使用场景

**场景：** 用户每天早上打开电脑，使用 BMM 清理书签

1. **第一天早上（首次使用）**
   - 启动 Chrome
   - 启动 BMM 应用
   - 扫描并删除失效书签
   - 验证 Chrome 书签已同步删除

2. **关闭所有应用**
   - 完全退出 Chrome
   - 关闭 BMM 应用

3. **第二天早上（模拟）**
   - 重启电脑（可选）
   - 启动 Chrome
   - 启动 BMM 应用
   - 再次扫描并删除书签
   - ✅ 应该无需任何额外操作即可正常工作

## 🔍 故障排查

### 问题：删除超时（30 秒后提示错误）

**可能原因：**
- Alarm 没有正确创建
- Service Worker 无法被唤醒

**检查方法：**

1. 打开 Extension DevTools
2. 在 Console 中执行：
   ```javascript
   chrome.alarms.getAll(alarms => {
     console.log('当前 Alarms:', alarms);
   });
   ```
3. 应该看到：
   ```javascript
   当前 Alarms: [{name: "bmm-poll-alarm", ...}]
   ```

4. 如果为空，手动创建：
   ```javascript
   chrome.alarms.create('bmm-poll-alarm', {
     delayInMinutes: 0.1,
     periodInMinutes: 0.1
   });
   ```

### 问题：Chrome 启动时 Extension 未激活

**解决方案：**

1. 确认 manifest.json 中有 "alarms" 权限
2. 在 `chrome://extensions/` 查看 Extension 权限
3. 如果没有 "设置闹钟" 权限：
   - 删除 Extension
   - 重新加载 extension/ 目录

### 问题：Alarm 间隔太长

Chrome 对 Alarm 间隔有最小限制（约 30 秒或 1 分钟）。

如果发现轮询太慢，可以调整：

```javascript
// background.js 中修改
const ALARM_INTERVAL = 0.5; // 改为 0.5 分钟（30 秒）
```

## 📊 监控和日志

### 生产环境建议

1. **简化日志输出**（减少 Console 噪音）
   - 只在必要时输出日志
   - 使用 `chrome.storage.local` 记录统计数据

2. **添加错误上报**（可选）
   - 记录删除失败次数
   - 记录连接失败次数

3. **用户通知**（可选）
   - 使用 `chrome.notifications` 在删除成功时通知用户

## ✅ 验收标准

生产环境就绪的条件：

- [ ] Chrome 启动后，无需手动操作，Extension 自动激活
- [ ] Service Worker 休眠后能自动恢复
- [ ] 删除操作成功率 > 95%
- [ ] 平均响应时间 < 5 秒
- [ ] 连续 3 天测试无故障

## 📝 上线后监控

建议监控以下指标（通过日志分析）：

1. **删除成功率**
   - 目标：> 95%
   - 统计：`deleted / total_requested`

2. **平均响应时间**
   - 目标：< 5 秒
   - 统计：从提交请求到收到响应的时间

3. **Service Worker 唤醒频率**
   - 目标：Alarm 每 6 秒触发一次
   - 检查：DevTools Console 日志频率

4. **错误类型分布**
   - NOT_FOUND（书签不存在）
   - EXTENSION_ERROR（Chrome API 错误）
   - CONNECTION_REFUSED（服务器未启动）

## 🚀 性能优化（可选）

如果发现性能问题，可以考虑：

1. **增加 Alarm 间隔**
   - 从 0.1 分钟改为 0.5 或 1 分钟
   - 减少 Service Worker 唤醒频率

2. **批量删除优化**
   - 一次删除多个书签时，使用 `Promise.all`
   - 避免串行删除导致超时

3. **索引优化**
   - 使用 Map 代替普通对象
   - 减少内存占用

## 📚 相关文档

- Chrome Alarms API: https://developer.chrome.com/docs/extensions/reference/alarms/
- Service Worker 生命周期: https://developer.chrome.com/docs/extensions/mv3/service_workers/
- Manifest V3 迁移指南: https://developer.chrome.com/docs/extensions/mv3/intro/

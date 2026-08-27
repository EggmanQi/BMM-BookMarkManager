# BMM Bookmark Sync Helper Extension

## 安装步骤

1. 打开 Chrome 浏览器，输入 `chrome://extensions/`
2. 右上角启用"开发者模式"
3. 点击"加载已解压的扩展程序"
4. 选择 `extension/` 目录
5. 确认扩展已启用（绿色勾选）

## 测试 Extension

安装后，打开浏览器控制台（F12），切换到 "Service Workers" 或 "扩展程序" 标签，查看日志：

```
[BMM] Extension 已安装/更新
[BMM] 正在初始化书签索引...
[BMM] 索引完成，共 XXX 个书签
```

## 手动测试删除功能

在浏览器控制台中运行：

```javascript
// 获取当前所有书签
chrome.bookmarks.getTree((tree) => console.log(tree));

// 手动触发删除（测试）
chrome.runtime.sendMessage({
  action: 'delete_bookmarks',
  bookmarks: [
    {url: 'https://example.com', name: 'Test Bookmark'}
  ],
  request_id: 'test-123',
  timestamp: Date.now()
}, (response) => {
  console.log('删除响应:', response);
});
```

## 当前状态

✅ 已实现：
- 书签索引构建
- 删除逻辑（通过 chrome.bookmarks.remove）
- 批量删除支持
- 错误处理

⏳ 待集成：
- 与 Tauri 应用的 HTTP 通信
- 前端 UI 触发

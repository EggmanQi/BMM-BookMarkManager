// BMM Bookmark Sync Helper - Background Service Worker
// 负责：
// 1. 建立并维护 URL → Chrome Bookmark ID 映射
// 2. 监听来自 Tauri 应用的删除请求（Native Messaging）
// 3. 调用 chrome.bookmarks.remove() 删除书签
// 4. 返回删除结果

// URL → Bookmark ID 映射索引
let urlToIdMap = {};

// 递归构建索引
function buildIndex(node, map) {
  if (node.url) {
    // 这是一个书签节点（不是文件夹）
    map[node.url] = node.id;
  }
  
  if (node.children) {
    // 递归遍历子节点
    node.children.forEach(child => buildIndex(child, map));
  }
}

// 初始化：扫描所有书签并建立索引
function initializeIndex() {
  chrome.bookmarks.getTree((tree) => {
    console.log('[BMM] 正在初始化书签索引...');
    urlToIdMap = {};
    tree.forEach(node => buildIndex(node, urlToIdMap));
    console.log(`[BMM] 索引完成，共 ${Object.keys(urlToIdMap).length} 个书签`);
  });
}

// 扩展安装/更新时初始化
chrome.runtime.onInstalled.addListener(() => {
  console.log('[BMM] Extension 已安装/更新');
  initializeIndex();
});

// 扩展启动时初始化
chrome.runtime.onStartup.addListener(() => {
  console.log('[BMM] Extension 启动');
  initializeIndex();
});

// 监听书签变化，同步索引
chrome.bookmarks.onCreated.addListener((id, bookmark) => {
  if (bookmark.url) {
    urlToIdMap[bookmark.url] = id;
    console.log(`[BMM] 新增书签: ${bookmark.url}`);
  }
});

chrome.bookmarks.onRemoved.addListener((id, removeInfo) => {
  // 查找并删除索引中的对应项
  for (const [url, bookmarkId] of Object.entries(urlToIdMap)) {
    if (bookmarkId === id) {
      delete urlToIdMap[url];
      console.log(`[BMM] 删除书签: ${url}`);
      break;
    }
  }
});

chrome.bookmarks.onChanged.addListener((id, changeInfo) => {
  if (changeInfo.url) {
    // URL 变化，需要更新索引
    // 先删除旧 URL，再添加新 URL
    for (const [url, bookmarkId] of Object.entries(urlToIdMap)) {
      if (bookmarkId === id) {
        delete urlToIdMap[url];
        break;
      }
    }
    urlToIdMap[changeInfo.url] = id;
    console.log(`[BMM] 更新书签 URL: ${changeInfo.url}`);
  }
});

// 处理来自 Tauri 应用的删除请求
// 注意：这里需要通过 Native Messaging 通信
// Chrome Extension Manifest V3 使用 onMessageExternal
chrome.runtime.onMessageExternal.addListener((request, sender, sendResponse) => {
  console.log('[BMM] 收到删除请求:', request);
  
  if (request.action !== 'delete_bookmarks') {
    sendResponse({
      request_id: request.request_id || '',
      status: 'error',
      deleted: 0,
      errors: [{ reason: 'INVALID_ACTION', message: '无效的操作类型' }]
    });
    return true;
  }
  
  const results = {
    request_id: request.request_id || '',
    status: 'success',
    deleted: 0,
    errors: []
  };
  
  // 处理每个书签删除请求
  const deletePromises = request.bookmarks.map((bookmark) => {
    return new Promise((resolve) => {
      const bookmarkId = urlToIdMap[bookmark.url];
      
      if (!bookmarkId) {
        results.errors.push({
          name: bookmark.name,
          url: bookmark.url,
          reason: 'NOT_FOUND',
          message: '书签不存在或已被删除'
        });
        resolve();
        return;
      }
      
      // 调用 Chrome API 删除书签
      chrome.bookmarks.remove(bookmarkId, () => {
        if (chrome.runtime.lastError) {
          results.errors.push({
            name: bookmark.name,
            url: bookmark.url,
            reason: 'EXTENSION_ERROR',
            message: chrome.runtime.lastError.message
          });
        } else {
          results.deleted++;
          delete urlToIdMap[bookmark.url];
          console.log(`[BMM] 成功删除: ${bookmark.url}`);
        }
        resolve();
      });
    });
  });
  
  // 等待所有删除操作完成
  Promise.all(deletePromises).then(() => {
    // 根据结果确定状态
    if (results.errors.length === 0) {
      results.status = 'success';
    } else if (results.deleted > 0) {
      results.status = 'partial';
    } else {
      results.status = 'error';
    }
    
    console.log('[BMM] 删除完成:', results);
    sendResponse(results);
  });
  
  // 返回 true 表示异步响应
  return true;
});

// 健康检查
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
  if (request.action === 'ping') {
    sendResponse({
      request_id: request.request_id || '',
      status: 'ok',
      version: '1.0.0',
      indexed_bookmarks: Object.keys(urlToIdMap).length
    });
    return true;
  }
});

console.log('[BMM] Bookmark Sync Helper 已加载');

// ========== HTTP 通信模块 ==========

// 服务器配置
const SERVER_URL = 'http://localhost:37521';
const POLL_INTERVAL = 2000; // 2 秒轮询一次

// 当前正在处理的请求 ID（避免重复处理）
let processingRequestId = null;

// 轮询 HTTP 服务器检查是否有待处理的删除请求
async function pollForRequests() {
  try {
    const response = await fetch(`${SERVER_URL}/pending`, {
      method: 'GET',
      headers: { 'Content-Type': 'application/json' }
    });
    
    if (!response.ok) {
      // 服务器未启动或无待处理请求
      return;
    }
    
    const request = await response.json();
    
    // 检查是否有新请求
    if (request && request.request_id && request.request_id !== processingRequestId) {
      console.log('[BMM HTTP] 收到删除请求:', request);
      processingRequestId = request.request_id;
      
      // 处理删除请求
      const result = await handleDeleteRequest(request);
      
      // 发送结果回服务器
      await sendResultToServer(result);
      
      processingRequestId = null;
    }
  } catch (error) {
    // 忽略网络错误（服务器未启动）
    // console.log('[BMM HTTP] 轮询失败:', error.message);
  }
}

// 处理删除请求
async function handleDeleteRequest(request) {
  const results = {
    request_id: request.request_id || '',
    status: 'success',
    deleted: 0,
    errors: []
  };
  
  const deletePromises = request.bookmarks.map((bookmark) => {
    return new Promise((resolve) => {
      const bookmarkId = urlToIdMap[bookmark.url];
      
      if (!bookmarkId) {
        results.errors.push({
          name: bookmark.name,
          url: bookmark.url,
          reason: 'NOT_FOUND',
          message: '书签不存在或已被删除'
        });
        resolve();
        return;
      }
      
      // 调用 Chrome API 删除书签
      chrome.bookmarks.remove(bookmarkId, () => {
        if (chrome.runtime.lastError) {
          results.errors.push({
            name: bookmark.name,
            url: bookmark.url,
            reason: 'EXTENSION_ERROR',
            message: chrome.runtime.lastError.message
          });
        } else {
          results.deleted++;
          delete urlToIdMap[bookmark.url];
          console.log(`[BMM HTTP] 成功删除: ${bookmark.url}`);
        }
        resolve();
      });
    });
  });
  
  // 等待所有删除操作完成
  await Promise.all(deletePromises);
  
  // 根据结果确定状态
  if (results.errors.length === 0) {
    results.status = 'success';
  } else if (results.deleted > 0) {
    results.status = 'partial';
  } else {
    results.status = 'error';
  }
  
  console.log('[BMM HTTP] 删除完成:', results);
  return results;
}

// 发送结果回服务器
async function sendResultToServer(result) {
  try {
    const response = await fetch(`${SERVER_URL}/result`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(result)
    });
    
    if (response.ok) {
      console.log('[BMM HTTP] 结果已发送到服务器');
    }
  } catch (error) {
    console.error('[BMM HTTP] 发送结果失败:', error);
  }
}

// ========== Service Worker 持久化机制 ==========

// 使用 Alarms API 确保 Service Worker 定期唤醒
const ALARM_NAME = 'bmm-poll-alarm';
const ALARM_INTERVAL = 0.1; // 分钟（Chrome 最小值约 0.5，但我们用 0.1 尝试）

// 创建定时器
function setupAlarm() {
  chrome.alarms.create(ALARM_NAME, {
    delayInMinutes: 0.1,  // 首次延迟 6 秒
    periodInMinutes: ALARM_INTERVAL  // 每 6 秒一次
  });
  console.log('[BMM HTTP] 已设置 Alarm 定时器，间隔:', ALARM_INTERVAL, '分钟');
}

// 监听 Alarm 事件
chrome.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === ALARM_NAME) {
    console.log('[BMM HTTP] Alarm 触发，执行轮询');
    pollForRequests();
  }
});

// Chrome 启动时
chrome.runtime.onStartup.addListener(() => {
  console.log('[BMM] Chrome 启动，重新初始化');
  initializeIndex();
  setupAlarm();
});

// Extension 安装/更新时
chrome.runtime.onInstalled.addListener(() => {
  console.log('[BMM] Extension 安装/更新，初始化 Alarm');
  setupAlarm();
  // 立即执行一次
  pollForRequests();
});

// 初始化（Service Worker 首次加载）
console.log('[BMM HTTP] Service Worker 启动，初始化 Alarm');
setupAlarm();
pollForRequests(); // 立即执行一次

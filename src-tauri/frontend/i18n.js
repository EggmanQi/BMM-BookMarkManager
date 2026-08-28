/**
 * BMM Bookmark Manager - Internationalization (i18n)
 * Supports: zh-CN (Chinese), en-US (English), ja-JP (Japanese)
 */

const translations = {
  'zh-CN': {
    // App Info
    'app.title': 'BMM BookMarkManager',
    'app.subtitle': '书签死链检测 - 桌面调试工具',

    // Bookmark Info
    'bookmark.info': '书签信息',
    'bookmark.total': '总书签数',
    'bookmark.filePath': '文件路径',

    // Scan Control
    'scan.control': '扫描控制',
    'scan.count': '扫描数量',
    'scan.skipChecked': '跳过已检测',
    'scan.start': '启动扫描',
    'scan.startAll': '扫描全部',
    'scan.abort': '中止扫描',

    // Bookmark List
    'list.title': '书签列表',
    'list.filter.all': '全部',
    'list.filter.dead': '失效',
    'list.filter.alive': '有效',
    'list.filter.pending': '未检测',
    'list.sort.scanDesc': '最近扫描',
    'list.sort.scanAsc': '最早扫描',
    'list.sort.name': '名称 A-Z',
    'list.sort.deadFirst': '失效优先',
    'list.showing': '显示 {start}-{end} / 共 {total} 条（总计 {all}）',
    'list.empty': '没有匹配的书签',
    'list.selectAll': '全选',
    'list.deleteSelected': '删除选中',

    // Table Headers
    'table.name': '名称',
    'table.url': 'URL',
    'table.status': '状态',
    'table.code': '状态码',
    'table.lastScanned': '最近检测',
    'table.deletedAt': '删除时间',
    'table.reason': '原因',

    // Status
    'status': '状态',
    'sort': '排序',
    'status.alive': '有效',
    'status.dead': '失效',
    'status.pending': '未检测',
    'status.total': '共 {count} 条',
    'status.aliveCount': '有效 {count}',
    'status.deadCount': '失效 {count}',
    'status.pendingCount': '未检测 {count}',

    // Scan History
    'history.title': '扫描历史',
    'history.empty': '暂无扫描历史',
    'history.delete': '删除历史',
    'history.detail': '扫描历史详情',
    'history.deleteDetail': '删除历史详情',
    'history.back': '← 返回书签列表',
    'history.time': '时间',
    'history.totalBookmarks': '总书签',
    'history.checked': '已检测',
    'history.deadCount': '失效',
    'history.deletedCount': '成功删除',
    'history.healthRate': '健康率',
    'history.noData': '没有数据',
    'history.deletedBookmarks': '已删除书签：',
    'history.deleteFailed': '删除失败：',
    'history.deletedAt': '删除时间',
    'history.reason': '原因',
    'history.count': '个',
    'history.name': '名称',
    'history.url': 'URL',
    'history.status': '状态',
    'history.statusCode': '状态码',
    'history.aliveCount': '有效',
    'history.filter.hasDead': '有失效',
    'history.filter.allAlive': '全部有效',
    'history.filter.newest': '最近优先',
    'history.filter.oldest': '最早优先',
    'history.links': '个链接',
    'history.duration': '用时',

    // Delete Modal
    'delete.confirm': '确认删除',
    'delete.message': '将删除 {count} 个书签吗？',
    'delete.note': '删除后会自动同步到 Chrome（需安装 Extension）',
    'delete.success': '成功删除',
    'delete.failed': '删除失败',
    'delete.failedCount': '失败 {count}',
    'delete.cancel': '取消',
    'delete.execute': '确认删除',

    // Network Quality
    'network.title': '网络质量检测',
    'network.checking': '正在检测网络质量...',
    'network.checkFailed': '网络质量检测失败',
    'network.confirmContinue': '网络质量检测失败：{error}\n\n是否继续扫描？',
    'network.excellent': '网络质量优秀',
    'network.good': '网络质量良好',
    'network.fair': '网络质量一般',
    'network.poor': '网络质量差',
    'network.avgLatency': '平均延迟',
    'network.failRate': '连接失败率',
    'network.testedSites': '测试站点',
    'network.recommendation': '建议',
    'network.timeout': '超时时间',
    'network.concurrency': '并发数量',
    'network.current': '当前',
    'network.apply': '应用建议',
    'network.keepOriginal': '保持原参数',
    'network.continueAnyway': '我要继续',

    // Network Quality Messages
    'network.msg.excellent': '网络状况良好，可以直接开始扫描。',
    'network.msg.good': '网络稍有波动，建议增加超时时间到 {timeout} 秒。',
    'network.msg.fair': '网络质量一般（平均 {latency}ms，失败率 {failRate}%），建议：1) 增加超时到 {timeout} 秒 2) 降低并发到 {concurrency}',
    'network.msg.poor': '网络质量较差（平均 {latency}ms，失败率 {failRate}%）。建议：1) 稍后重试 2) 或使用保守参数（60秒超时 + 1并发）',

    // Time
    'time.today': '今天',
    'time.recent7days': '最近 7 天',
    'time.recent30days': '最近 30 天',
    'time.all': '全部时间',
    'time.seconds': '秒',

    // Pagination
    'pagination.first': '首页',
    'pagination.prev': '上一页',
    'pagination.next': '下一页',
    'pagination.last': '末页',
    'pagination.pageSize': '每页',
    'pagination.items': '条',

    // Actions
    'action.copy': '复制',
    'action.open': '打开',
    'action.close': '关闭',
    'action.confirm': '确定',
    'action.cancel': '取消',

    // Error Messages (keys returned from backend)
    'error.network.timeout': '网络质量检测超时（5秒）',
    'error.network.noConnection': '无法连接到任何测试站点，请检查网络连接',
    'error.request.failed': '请求失败',
    'error.scan.failed': '扫描失败',
    'error.delete.failed': '删除失败',
  },

  'en-US': {
    // App Info
    'app.title': 'BMM Bookmark Manager',
    'app.subtitle': 'Bookmark Dead Link Checker - Desktop Tool',

    // Bookmark Info
    'bookmark.info': 'Bookmark Info',
    'bookmark.total': 'Total Bookmarks',
    'bookmark.filePath': 'File Path',

    // Scan Control
    'scan.control': 'Scan Control',
    'scan.count': 'Scan Count',
    'scan.skipChecked': 'Skip Checked',
    'scan.start': 'Start Scan',
    'scan.startAll': 'Scan All',
    'scan.abort': 'Abort Scan',

    // Bookmark List
    'list.title': 'Bookmark List',
    'list.filter.all': 'All',
    'list.filter.dead': 'Dead',
    'list.filter.alive': 'Alive',
    'list.filter.pending': 'Pending',
    'list.sort.scanDesc': 'Recently Scanned',
    'list.sort.scanAsc': 'Oldest Scanned',
    'list.sort.name': 'Name A-Z',
    'list.sort.deadFirst': 'Dead First',
    'list.showing': 'Showing {start}-{end} / {total} ({all} total)',
    'list.empty': 'No matching bookmarks',
    'list.selectAll': 'Select All',
    'list.deleteSelected': 'Delete Selected',

    // Table Headers
    'table.name': 'Name',
    'table.url': 'URL',
    'table.status': 'Status',
    'table.code': 'Code',
    'table.lastScanned': 'Last Scanned',
    'table.deletedAt': 'Deleted At',
    'table.reason': 'Reason',

    // Status
    'status': 'Status',
    'sort': 'Sort',
    'status.alive': 'Alive',
    'status.dead': 'Dead',
    'status.pending': 'Pending',
    'status.total': 'Total {count}',
    'status.aliveCount': 'Alive {count}',
    'status.deadCount': 'Dead {count}',
    'status.pendingCount': 'Pending {count}',

    // Scan History
    'history.title': 'Scan History',
    'history.empty': 'No scan history',
    'history.delete': 'Delete History',
    'history.detail': 'Scan History Detail',
    'history.deleteDetail': 'Delete History Detail',
    'history.back': '← Back to Bookmark List',
    'history.time': 'Time',
    'history.totalBookmarks': 'Total',
    'history.checked': 'Checked',
    'history.deadCount': 'Dead',
    'history.deletedCount': 'Deleted',
    'history.healthRate': 'Health Rate',
    'history.noData': 'No data',
    'history.deletedBookmarks': 'Deleted Bookmarks:',
    'history.deleteFailed': 'Failed to Delete:',
    'history.deletedAt': 'Deleted At',
    'history.reason': 'Reason',
    'history.count': '',
    'history.name': 'Name',
    'history.url': 'URL',
    'history.status': 'Status',
    'history.statusCode': 'Status Code',
    'history.aliveCount': 'Alive',
    'history.filter.hasDead': 'Has Dead',
    'history.filter.allAlive': 'All Alive',
    'history.filter.newest': 'Newest First',
    'history.filter.oldest': 'Oldest First',
    'history.links': 'links',
    'history.duration': 'duration',

    // Delete Modal
    'delete.confirm': 'Confirm Delete',
    'delete.message': 'Delete {count} bookmark(s)?',
    'delete.note': 'Changes will sync to Chrome automatically (Extension required)',
    'delete.success': 'Successfully Deleted',
    'delete.failed': 'Delete Failed',
    'delete.failedCount': 'Failed {count}',
    'delete.cancel': 'Cancel',
    'delete.execute': 'Confirm Delete',

    // Network Quality
    'network.title': 'Network Quality Check',
    'network.checking': 'Checking network quality...',
    'network.checkFailed': 'Network quality check failed',
    'network.confirmContinue': 'Network quality check failed: {error}\n\nContinue scanning?',
    'network.excellent': 'Excellent Network Quality',
    'network.good': 'Good Network Quality',
    'network.fair': 'Fair Network Quality',
    'network.poor': 'Poor Network Quality',
    'network.avgLatency': 'Avg Latency',
    'network.failRate': 'Fail Rate',
    'network.testedSites': 'Tested Sites',
    'network.recommendation': 'Recommendation',
    'network.timeout': 'Timeout',
    'network.concurrency': 'Concurrency',
    'network.current': 'Current',
    'network.apply': 'Apply Recommendation',
    'network.keepOriginal': 'Keep Original',
    'network.continueAnyway': 'Continue Anyway',

    // Network Quality Messages
    'network.msg.excellent': 'Network is stable. You can start scanning immediately.',
    'network.msg.good': 'Network has minor fluctuations. Recommend increasing timeout to {timeout}s.',
    'network.msg.fair': 'Fair network quality (avg {latency}ms, {failRate}% fail rate). Recommendations: 1) Increase timeout to {timeout}s 2) Reduce concurrency to {concurrency}',
    'network.msg.poor': 'Poor network quality (avg {latency}ms, {failRate}% fail rate). Recommendations: 1) Retry later 2) Or use conservative settings (60s timeout + 1 concurrency)',

    // Time
    'time.today': 'Today',
    'time.recent7days': 'Last 7 Days',
    'time.recent30days': 'Last 30 Days',
    'time.all': 'All Time',
    'time.seconds': 'seconds',

    // Pagination
    'pagination.first': 'First',
    'pagination.prev': 'Prev',
    'pagination.next': 'Next',
    'pagination.last': 'Last',
    'pagination.pageSize': 'Per page',
    'pagination.items': '',

    // Actions
    'action.copy': 'Copy',
    'action.open': 'Open',
    'action.close': 'Close',
    'action.confirm': 'Confirm',
    'action.cancel': 'Cancel',

    // Error Messages
    'error.network.timeout': 'Network quality check timeout (5s)',
    'error.network.noConnection': 'Cannot connect to any test site, please check your network',
    'error.request.failed': 'Request failed',
    'error.scan.failed': 'Scan failed',
    'error.delete.failed': 'Delete failed',
  },

  'ja-JP': {
    // App Info
    'app.title': 'BMM ブックマークマネージャー',
    'app.subtitle': 'ブックマークデッドリンクチェッカー - デスクトップツール',

    // Bookmark Info
    'bookmark.info': 'ブックマーク情報',
    'bookmark.total': 'ブックマーク総数',
    'bookmark.filePath': 'ファイルパス',

    // Scan Control
    'scan.control': 'スキャン制御',
    'scan.count': 'スキャン数',
    'scan.skipChecked': 'チェック済みをスキップ',
    'scan.start': 'スキャン開始',
    'scan.startAll': '全てスキャン',
    'scan.abort': 'スキャン中止',

    // Bookmark List
    'list.title': 'ブックマークリスト',
    'list.filter.all': '全て',
    'list.filter.dead': '無効',
    'list.filter.alive': '有効',
    'list.filter.pending': '未チェック',
    'list.sort.scanDesc': '最近スキャン',
    'list.sort.scanAsc': '最も古いスキャン',
    'list.sort.name': '名前 A-Z',
    'list.sort.deadFirst': '無効を優先',
    'list.showing': '{start}-{end} / {total} 件表示（全{all}件）',
    'list.empty': '一致するブックマークがありません',
    'list.selectAll': '全て選択',
    'list.deleteSelected': '選択を削除',

    // Table Headers
    'table.name': '名前',
    'table.url': 'URL',
    'table.status': 'ステータス',
    'table.code': 'コード',
    'table.lastScanned': '最終チェック',
    'table.deletedAt': '削除日時',
    'table.reason': '理由',

    // Status
    'status': 'ステータス',
    'sort': 'ソート',
    'status.alive': '有効',
    'status.dead': '無効',
    'status.pending': '未チェック',
    'status.total': '合計 {count} 件',
    'status.aliveCount': '有効 {count}',
    'status.deadCount': '無効 {count}',
    'status.pendingCount': '未チェック {count}',

    // Scan History
    'history.title': 'スキャン履歴',
    'history.empty': 'スキャン履歴がありません',
    'history.delete': '削除履歴',
    'history.detail': 'スキャン履歴詳細',
    'history.deleteDetail': '削除履歴詳細',
    'history.back': '← ブックマークリストに戻る',
    'history.time': '時刻',
    'history.totalBookmarks': '総数',
    'history.checked': 'チェック済み',
    'history.deadCount': '無効',
    'history.deletedCount': '削除成功',
    'history.healthRate': 'ヘルス率',
    'history.noData': 'データがありません',
    'history.deletedBookmarks': '削除されたブックマーク：',
    'history.deleteFailed': '削除失敗：',
    'history.deletedAt': '削除時刻',
    'history.reason': '理由',
    'history.count': '件',
    'history.name': '名前',
    'history.url': 'URL',
    'history.status': 'ステータス',
    'history.statusCode': 'ステータスコード',
    'history.aliveCount': '有効',
    'history.filter.hasDead': '無効あり',
    'history.filter.allAlive': 'すべて有効',
    'history.filter.newest': '新しい順',
    'history.filter.oldest': '古い順',
    'history.links': 'リンク',
    'history.duration': '所要時間',

    // Delete Modal
    'delete.confirm': '削除確認',
    'delete.message': '{count} 件のブックマークを削除しますか？',
    'delete.note': 'Chromeに自動同期されます（拡張機能が必要）',
    'delete.success': '削除成功',
    'delete.failed': '削除失敗',
    'delete.failedCount': '失敗 {count}',
    'delete.cancel': 'キャンセル',
    'delete.execute': '削除実行',

    // Network Quality
    'network.title': 'ネットワーク品質チェック',
    'network.checking': 'ネットワーク品質をチェック中...',
    'network.checkFailed': 'ネットワーク品質チェック失敗',
    'network.confirmContinue': 'ネットワーク品質チェックが失敗しました：{error}\n\nスキャンを続行しますか？',
    'network.excellent': 'ネットワーク品質優秀',
    'network.good': 'ネットワーク品質良好',
    'network.fair': 'ネットワーク品質普通',
    'network.poor': 'ネットワーク品質不良',
    'network.avgLatency': '平均レイテンシ',
    'network.failRate': '接続失敗率',
    'network.testedSites': 'テストサイト',
    'network.recommendation': '推奨',
    'network.timeout': 'タイムアウト',
    'network.concurrency': '同時実行数',
    'network.current': '現在',
    'network.apply': '推奨を適用',
    'network.keepOriginal': '元のパラメータを維持',
    'network.continueAnyway': 'このまま続行',

    // Network Quality Messages
    'network.msg.excellent': 'ネットワークは安定しています。すぐにスキャンを開始できます。',
    'network.msg.good': 'ネットワークにわずかな変動があります。タイムアウトを{timeout}秒に増やすことをお勧めします。',
    'network.msg.fair': 'ネットワーク品質は普通です（平均{latency}ms、失敗率{failRate}%）。推奨：1) タイムアウトを{timeout}秒に増やす 2) 同時実行数を{concurrency}に減らす',
    'network.msg.poor': 'ネットワーク品質が不良です（平均{latency}ms、失敗率{failRate}%）。推奨：1) 後で再試行 2) または保守的な設定を使用（60秒タイムアウト + 1同時実行）',

    // Time
    'time.today': '今日',
    'time.recent7days': '最近7日間',
    'time.recent30days': '最近30日間',
    'time.all': '全期間',
    'time.seconds': '秒',

    // Pagination
    'pagination.first': '最初',
    'pagination.prev': '前へ',
    'pagination.next': '次へ',
    'pagination.last': '最後',
    'pagination.pageSize': 'ページあたり',
    'pagination.items': '件',

    // Actions
    'action.copy': 'コピー',
    'action.open': '開く',
    'action.close': '閉じる',
    'action.confirm': '確認',
    'action.cancel': 'キャンセル',

    // Error Messages
    'error.network.timeout': 'ネットワーク品質チェックタイムアウト（5秒）',
    'error.network.noConnection': 'テストサイトに接続できません。ネットワークを確認してください',
    'error.request.failed': 'リクエスト失敗',
    'error.scan.failed': 'スキャン失敗',
    'error.delete.failed': '削除失敗',
  }
};

// Current locale (default: follow system language)
let currentLocale = 'zh-CN';

/**
 * Get translation for a key with optional parameter substitution
 * @param {string} key - Translation key (e.g., 'app.title')
 * @param {Object} params - Optional parameters for substitution (e.g., {count: 5})
 * @returns {string} Translated text
 */
function t(key, params = {}) {
  let text = translations[currentLocale]?.[key]
    || translations['zh-CN'][key]
    || key; // Fallback to key itself if translation missing

  // Simple variable substitution: {count} → params.count
  Object.keys(params).forEach(k => {
    text = text.replace(new RegExp(`\\{${k}\\}`, 'g'), params[k]);
  });

  return text;
}

/**
 * Set current locale and persist to localStorage
 * @param {string} locale - Locale code ('zh-CN', 'en-US', 'ja-JP')
 */
function setLocale(locale) {
  if (!translations[locale]) {
    console.warn(`Locale ${locale} not supported, falling back to zh-CN`);
    locale = 'zh-CN';
  }
  currentLocale = locale;
  localStorage.setItem('bmm-locale', locale);

  // Update language switcher button states
  updateLanguageSwitcher();

  // Update HTML lang attribute
  document.documentElement.lang = locale;

  // Trigger UI re-render
  if (typeof renderUI === 'function') {
    renderUI();
  } else {
    // Fallback: reload page if renderUI not defined
    window.location.reload();
  }
}

/**
 * Update language switcher button active states
 */
function updateLanguageSwitcher() {
  document.querySelectorAll('.lang-btn').forEach(btn => {
    if (btn.dataset.lang === currentLocale) {
      btn.classList.add('active');
    } else {
      btn.classList.remove('active');
    }
  });
}

/**
 * Get current locale
 * @returns {string} Current locale code
 */
function getLocale() {
  return currentLocale;
}

/**
 * Initialize i18n system
 * Priority: localStorage > navigator.language > default (zh-CN)
 */
function initI18n() {
  // 1. Check localStorage
  const savedLocale = localStorage.getItem('bmm-locale');
  if (savedLocale && translations[savedLocale]) {
    currentLocale = savedLocale;
    return;
  }

  // 2. Detect from browser language
  const browserLang = navigator.language || navigator.userLanguage;
  if (browserLang.startsWith('en')) {
    currentLocale = 'en-US';
  } else if (browserLang.startsWith('ja')) {
    currentLocale = 'ja-JP';
  } else if (browserLang.startsWith('zh')) {
    currentLocale = 'zh-CN';
  } else {
    currentLocale = 'zh-CN'; // Default
  }

  // Save detected locale
  localStorage.setItem('bmm-locale', currentLocale);
}

// Auto-initialize on script load
initI18n();

// Update language switcher when DOM is ready
if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', updateLanguageSwitcher);
} else {
  updateLanguageSwitcher();
}

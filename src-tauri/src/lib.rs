mod history;
mod bookmark_server;

use history::{filter_bookmarks_for_scan, urls_with_latest_alive};
use mark_marker_mm::bookmarks::{self, extract_all_urls};
use mark_marker_mm::checker::{LinkChecker, extract_domain, check_domain_health};
use mark_marker_mm::network_quality::{NetworkQualityChecker, NetworkQualityReport};
use tauri::Manager;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};
use reqwest;

// ── 数据结构 ──────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScanItem {
    pub name: String,
    pub url: String,
    pub status: String,
    pub is_dead: bool,
    pub status_code: Option<u16>,

    // 新增字段：域名健康检测
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,              // 提取的域名
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_reachable: Option<bool>,      // 域名是否可达（仅对失效书签检测）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_checked_at: Option<u64>,      // 域名检测时间戳
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScanResult {
    pub total: usize,
    pub checked: usize,
    pub dead_count: usize,
    pub items: Vec<ScanItem>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HistoryEntry {
    pub id: u64,
    pub timestamp: u64,
    #[serde(default = "default_entry_type")]
    pub entry_type: String,  // "scan" | "deletion"

    // 扫描结果字段（entry_type == "scan" 时）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checked: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dead_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<ScanItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elapsed_secs: Option<u64>,

    // 删除结果字段（entry_type == "deletion" 时）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_items: Option<Vec<DeletedItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deletion_errors: Option<Vec<DeletionError>>,
}

fn default_entry_type() -> String {
    "scan".to_string()
}

// 重新导出 bookmark_server 的类型
pub use bookmark_server::DeletionError;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DeletedItem {
    pub name: String,
    pub url: String,
    pub deleted_at: u64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct BookmarksInfo {
    pub total_urls: usize,
    pub file_path: String,
    pub file_exists: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct DomainAggregation {
    pub domain: String,
    pub total_bookmarks: usize,
    pub alive_count: usize,
    pub dead_count: usize,
    pub domain_reachable: Option<bool>,
    pub bookmarks: Vec<ScanItem>,
}

// ── 全局扫描状态（后台扫描用） ────────────────────────

#[derive(Debug, Clone, serde::Serialize)]
pub struct ScanProgress {
    pub is_running: bool,
    pub total: usize,
    pub checked: usize,
    pub dead_count: usize,
    pub current_index: usize,
    pub current_name: String,
    pub items: Vec<ScanItem>,
}

static SCAN_PROGRESS: LazyLock<Mutex<Option<ScanProgress>>> =
    LazyLock::new(|| Mutex::new(None));
static SCAN_ABORT: AtomicBool = AtomicBool::new(false);

// ── 域名健康缓存（用于避免重复检测）────────────────────

#[derive(Debug, Clone)]
struct DomainHealth {
    domain: String,
    is_reachable: bool,
    checked_at: u64,
}

static DOMAIN_HEALTH_CACHE: LazyLock<Mutex<HashMap<String, DomainHealth>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

// ── HTTP 服务器状态（用于与 Chrome Extension 通信） ───────

static SERVER_STATE: LazyLock<bookmark_server::ServerState> =
    LazyLock::new(|| bookmark_server::ServerState::new());

// ── 历史记录持久化 ────────────────────────────────────

use mark_marker_mm::Config;

fn get_config() -> Config {
    Config::from_env()
}

fn history_dir() -> PathBuf {
    let mut path = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    path.push(".bmm");
    path
}

fn history_path() -> PathBuf {
    let mut path = history_dir();
    path.push("scan_history.json");
    path
}

fn load_history() -> Vec<HistoryEntry> {
    let path = history_path();
    if !path.exists() {
        return vec![];
    }
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_history(entries: &[HistoryEntry]) {
    let dir = history_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(entries) {
        let _ = std::fs::write(history_path(), json);
    }
}

fn add_history_entry(result: &ScanResult, elapsed_secs: u64) {
    let config = get_config();
    let mut entries = load_history();
    let id = entries.iter().map(|e| e.id).max().unwrap_or(0) + 1;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    entries.insert(
        0,
        HistoryEntry {
            id,
            timestamp,
            entry_type: "scan".to_string(),
            total: Some(result.total),
            checked: Some(result.checked),
            dead_count: Some(result.dead_count),
            items: Some(result.items.clone()),
            elapsed_secs: Some(elapsed_secs),
            deleted_count: None,
            deleted_items: None,
            deletion_errors: None,
        },
    );

    if entries.len() > config.max_history_entries {
        entries.truncate(config.max_history_entries);
    }
    save_history(&entries);
}

fn add_deletion_history(deleted_items: Vec<DeletedItem>, errors: Vec<DeletionError>) {
    let config = get_config();
    let mut entries = load_history();
    let id = entries.iter().map(|e| e.id).max().unwrap_or(0) + 1;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    entries.insert(
        0,
        HistoryEntry {
            id,
            timestamp,
            entry_type: "deletion".to_string(),
            total: None,
            checked: None,
            dead_count: None,
            items: None,
            elapsed_secs: None,
            deleted_count: Some(deleted_items.len()),
            deleted_items: Some(deleted_items),
            deletion_errors: Some(errors),
        },
    );

    if entries.len() > config.max_history_entries {
        entries.truncate(config.max_history_entries);
    }
    save_history(&entries);
}

// ── Tauri 命令 ────────────────────────────────────────

#[tauri::command]
fn get_bookmarks_info() -> Result<BookmarksInfo, String> {
    let path = bookmarks::get_chrome_bookmarks_path();
    let exists = path.exists();
    if !exists {
        return Ok(BookmarksInfo {
            total_urls: 0,
            file_path: path.to_string_lossy().to_string(),
            file_exists: false,
        });
    }
    match bookmarks::read_chrome_bookmarks(&path) {
        Ok(b) => {
            let urls = extract_all_urls(&b);
            Ok(BookmarksInfo {
                total_urls: urls.len(),
                file_path: path.to_string_lossy().to_string(),
                file_exists: true,
            })
        }
        Err(e) => Err(format!("读取书签失败: {}", e)),
    }
}

/// 检测网络质量
#[tauri::command]
async fn check_network_quality() -> Result<NetworkQualityReport, String> {
    let checker = NetworkQualityChecker::new();
    checker.check().await
}

/// 启动后台扫描（非阻塞）。创建弹出窗口逐条展示进度。
#[tauri::command]
async fn start_scan(
    app_handle: tauri::AppHandle,
    count: usize,
    skip_scanned: bool,
) -> Result<(), String> {
    // 检查是否已有扫描在运行
    if let Some(ref p) = *SCAN_PROGRESS.lock().unwrap() {
        if p.is_running {
            return Err("已有扫描正在进行中".into());
        }
    }

    // 解析书签
    let path = bookmarks::get_chrome_bookmarks_path();
    let bookmarks =
        bookmarks::read_chrome_bookmarks(&path).map_err(|e| format!("读取书签失败: {}", e))?;
    let all_urls = extract_all_urls(&bookmarks);

    let history = load_history();
    let (sample, skipped) =
        filter_bookmarks_for_scan(all_urls, &history, skip_scanned, count)?;
    if skipped > 0 {
        tracing::info!("跳过了 {} 个已检测且有效的链接", skipped);
    }

    let total = sample.len();

    // 初始化全局扫描状态
    *SCAN_PROGRESS.lock().unwrap() = Some(ScanProgress {
        is_running: true,
        total,
        checked: 0,
        dead_count: 0,
        current_index: 0,
        current_name: String::new(),
        items: Vec::with_capacity(total),
    });
    SCAN_ABORT.store(false, Ordering::SeqCst);

    // 创建弹出窗口（如果之前已打开过同标签窗口，先关闭）
    if let Some(old) = app_handle.get_webview_window("scan-popup") {
        let _ = old.close();
    }
    let _popup = tauri::WebviewWindowBuilder::new(
        &app_handle,
        "scan-popup",
        tauri::WebviewUrl::App("scan-popup.html".into()),
    )
    .title("扫描进度")
    .inner_size(680.0, 520.0)
    .resizable(true)
    .build()
    .map_err(|e| format!("创建弹窗失败: {}", e))?;

    // 后台异步任务执行扫描
    let config = get_config();
    let concurrency = config.desktop_concurrency;
    let start_time = std::time::Instant::now();

    let checker = LinkChecker::with_config(&config);
    tokio::spawn(async move {
        for chunk in sample.chunks(concurrency) {
            if SCAN_ABORT.load(Ordering::SeqCst) {
                break;
            }

            // 并发检测当前批次
            let mut tasks = Vec::with_capacity(chunk.len());
            for (idx_offset, (name, url)) in chunk.iter().enumerate() {
                // 更新正在检测的索引
                {
                    let mut prog = SCAN_PROGRESS.lock().unwrap();
                    if let Some(ref mut p) = *prog {
                        p.current_index = p.checked + idx_offset + 1;
                        p.current_name.clone_from(name);
                    }
                }

                let name = name.clone();
                let url = url.clone();
                let checker = checker.clone();

                tasks.push(tokio::spawn(async move {
                    if SCAN_ABORT.load(Ordering::SeqCst) {
                        return None;
                    }
                    let r = checker.check(&url).await;
                    Some(ScanItem {
                        name,
                        url,
                        status: r.message,
                        is_dead: r.is_dead,
                        status_code: r.status_code,
                        domain: None,              // 稍后对失效书签进行域名检测
                        domain_reachable: None,
                        domain_checked_at: None,
                    })
                }));
            }

            // 等待所有任务完成
            let results: Vec<ScanItem> = futures::future::join_all(tasks)
                .await
                .into_iter()
                .filter_map(|r| r.ok().flatten())
                .collect();

            // 将批次结果写入全局状态
            if !results.is_empty() {
                let mut prog = SCAN_PROGRESS.lock().unwrap();
                if let Some(ref mut p) = *prog {
                    for item in results {
                        p.checked += 1;
                        if item.is_dead {
                            p.dead_count += 1;
                        }
                        p.items.push(item);
                    }
                }
            }
        }

        // 对失效书签进行域名健康检测
        // 阶段1：收集需要检测的域名（在锁内）
        let domains_to_check: Vec<(usize, String)> = {
            let prog = SCAN_PROGRESS.lock().unwrap();
            if let Some(ref p) = *prog {
                p.items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| {
                        item.is_dead && (item.status_code == Some(404) || item.status_code == Some(410))
                    })
                    .filter_map(|(idx, item)| {
                        extract_domain(&item.url).map(|domain| (idx, domain))
                    })
                    .collect()
            } else {
                Vec::new()
            }
        };

        // 阶段2：异步检测域名（在锁外）
        if !domains_to_check.is_empty() {
            tracing::info!("开始检测 {} 个失效书签的域名健康状态", domains_to_check.len());

            let client = reqwest::Client::new();
            let current_timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            for (idx, domain) in domains_to_check {
                // 检查缓存
                let cached = {
                    let cache = DOMAIN_HEALTH_CACHE.lock().unwrap();
                    cache.get(&domain).cloned()
                };

                let is_reachable = if let Some(health) = cached {
                    // 缓存 5 分钟内有效
                    if current_timestamp - health.checked_at < 300 {
                        health.is_reachable
                    } else {
                        // 缓存过期，重新检测
                        check_domain_health(&domain, &client).await.unwrap_or(false)
                    }
                } else {
                    // 无缓存，执行检测
                    check_domain_health(&domain, &client).await.unwrap_or(false)
                };

                // 更新缓存
                {
                    let mut cache = DOMAIN_HEALTH_CACHE.lock().unwrap();
                    cache.insert(
                        domain.clone(),
                        DomainHealth {
                            domain: domain.clone(),
                            is_reachable,
                            checked_at: current_timestamp,
                        }
                    );
                }

                // 阶段3：更新结果（在锁内，每次检测后立即更新）
                {
                    let mut prog = SCAN_PROGRESS.lock().unwrap();
                    if let Some(ref mut p) = *prog {
                        if let Some(item) = p.items.get_mut(idx) {
                            item.domain = Some(domain);
                            item.domain_reachable = Some(is_reachable);
                            item.domain_checked_at = Some(current_timestamp);
                        }
                    }
                }
            }

            tracing::info!("域名健康检测完成");
        }

        // 计算用时并保存历史
        let elapsed = start_time.elapsed().as_secs();
        let final_state = {
            let mut prog = SCAN_PROGRESS.lock().unwrap();
            if let Some(ref mut p) = *prog {
                p.is_running = false;
                p.clone()
            } else {
                return;
            }
        };

        let result = ScanResult {
            total: final_state.total,
            checked: final_state.checked,
            dead_count: final_state.dead_count,
            items: final_state.items,
        };
        add_history_entry(&result, elapsed);
    });

    Ok(())
}

/// 带自定义参数启动扫描（用于网络质量检测后应用建议参数）
#[tauri::command]
async fn start_scan_with_params(
    app_handle: tauri::AppHandle,
    count: usize,
    skip_scanned: bool,
    timeout_secs: Option<u64>,
    concurrency: Option<usize>,
) -> Result<(), String> {
    // 检查是否已有扫描在运行
    if let Some(ref p) = *SCAN_PROGRESS.lock().unwrap() {
        if p.is_running {
            return Err("已有扫描正在进行中".into());
        }
    }

    // 解析书签
    let path = bookmarks::get_chrome_bookmarks_path();
    let bookmarks =
        bookmarks::read_chrome_bookmarks(&path).map_err(|e| format!("读取书签失败: {}", e))?;
    let all_urls = extract_all_urls(&bookmarks);

    let history = load_history();
    let (sample, skipped) =
        filter_bookmarks_for_scan(all_urls, &history, skip_scanned, count)?;
    if skipped > 0 {
        tracing::info!("跳过了 {} 个已检测且有效的链接", skipped);
    }

    let total = sample.len();

    // 初始化全局扫描状态
    *SCAN_PROGRESS.lock().unwrap() = Some(ScanProgress {
        is_running: true,
        total,
        checked: 0,
        dead_count: 0,
        current_index: 0,
        current_name: String::new(),
        items: Vec::with_capacity(total),
    });
    SCAN_ABORT.store(false, Ordering::SeqCst);

    // 创建弹出窗口
    if let Some(old) = app_handle.get_webview_window("scan-popup") {
        let _ = old.close();
    }
    let _popup = tauri::WebviewWindowBuilder::new(
        &app_handle,
        "scan-popup",
        tauri::WebviewUrl::App("scan-popup.html".into()),
    )
    .title("扫描进度")
    .inner_size(680.0, 520.0)
    .resizable(true)
    .build()
    .map_err(|e| format!("创建弹窗失败: {}", e))?;

    // 使用自定义配置或默认配置
    let mut config = get_config();
    if let Some(timeout) = timeout_secs {
        config.http_timeout = std::time::Duration::from_secs(timeout);
        tracing::info!("使用自定义超时: {} 秒", timeout);
    }
    let concurrency = concurrency.unwrap_or(config.desktop_concurrency);
    tracing::info!("使用并发数: {}", concurrency);

    let start_time = std::time::Instant::now();
    let checker = LinkChecker::with_config(&config);

    // 后台异步任务执行扫描
    tokio::spawn(async move {
        for chunk in sample.chunks(concurrency) {
            if SCAN_ABORT.load(Ordering::SeqCst) {
                break;
            }

            // 并发检测当前批次
            let mut tasks = Vec::with_capacity(chunk.len());
            for (idx_offset, (name, url)) in chunk.iter().enumerate() {
                // 更新正在检测的索引
                {
                    let mut prog = SCAN_PROGRESS.lock().unwrap();
                    if let Some(ref mut p) = *prog {
                        p.current_index = p.checked + idx_offset + 1;
                        p.current_name.clone_from(name);
                    }
                }

                let name = name.clone();
                let url = url.clone();
                let checker = checker.clone();

                tasks.push(tokio::spawn(async move {
                    if SCAN_ABORT.load(Ordering::SeqCst) {
                        return None;
                    }
                    let r = checker.check(&url).await;
                    Some(ScanItem {
                        name,
                        url,
                        status: r.message,
                        is_dead: r.is_dead,
                        status_code: r.status_code,
                        domain: None,              // 稍后对失效书签进行域名检测
                        domain_reachable: None,
                        domain_checked_at: None,
                    })
                }));
            }

            // 等待所有任务完成
            let results: Vec<ScanItem> = futures::future::join_all(tasks)
                .await
                .into_iter()
                .filter_map(|r| r.ok().flatten())
                .collect();

            // 将批次结果写入全局状态
            if !results.is_empty() {
                let mut prog = SCAN_PROGRESS.lock().unwrap();
                if let Some(ref mut p) = *prog {
                    for item in results {
                        p.checked += 1;
                        if item.is_dead {
                            p.dead_count += 1;
                        }
                        p.items.push(item);
                    }
                }
            }
        }

        // 对失效书签进行域名健康检测
        // 阶段1：收集需要检测的域名（在锁内）
        let domains_to_check: Vec<(usize, String)> = {
            let prog = SCAN_PROGRESS.lock().unwrap();
            if let Some(ref p) = *prog {
                p.items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| {
                        item.is_dead && (item.status_code == Some(404) || item.status_code == Some(410))
                    })
                    .filter_map(|(idx, item)| {
                        extract_domain(&item.url).map(|domain| (idx, domain))
                    })
                    .collect()
            } else {
                Vec::new()
            }
        };

        // 阶段2：异步检测域名（在锁外）
        if !domains_to_check.is_empty() {
            tracing::info!("开始检测 {} 个失效书签的域名健康状态", domains_to_check.len());

            let client = reqwest::Client::new();
            let current_timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            for (idx, domain) in domains_to_check {
                // 检查缓存
                let cached = {
                    let cache = DOMAIN_HEALTH_CACHE.lock().unwrap();
                    cache.get(&domain).cloned()
                };

                let is_reachable = if let Some(health) = cached {
                    // 缓存 5 分钟内有效
                    if current_timestamp - health.checked_at < 300 {
                        health.is_reachable
                    } else {
                        // 缓存过期，重新检测
                        check_domain_health(&domain, &client).await.unwrap_or(false)
                    }
                } else {
                    // 无缓存，执行检测
                    check_domain_health(&domain, &client).await.unwrap_or(false)
                };

                // 更新缓存
                {
                    let mut cache = DOMAIN_HEALTH_CACHE.lock().unwrap();
                    cache.insert(
                        domain.clone(),
                        DomainHealth {
                            domain: domain.clone(),
                            is_reachable,
                            checked_at: current_timestamp,
                        }
                    );
                }

                // 阶段3：更新结果（在锁内，每次检测后立即更新）
                {
                    let mut prog = SCAN_PROGRESS.lock().unwrap();
                    if let Some(ref mut p) = *prog {
                        if let Some(item) = p.items.get_mut(idx) {
                            item.domain = Some(domain);
                            item.domain_reachable = Some(is_reachable);
                            item.domain_checked_at = Some(current_timestamp);
                        }
                    }
                }
            }

            tracing::info!("域名健康检测完成");
        }

        // 计算用时并保存历史
        let elapsed = start_time.elapsed().as_secs();
        let final_state = {
            let mut prog = SCAN_PROGRESS.lock().unwrap();
            if let Some(ref mut p) = *prog {
                p.is_running = false;
                p.clone()
            } else {
                return;
            }
        };

        let result = ScanResult {
            total: final_state.total,
            checked: final_state.checked,
            dead_count: final_state.dead_count,
            items: final_state.items,
        };
        add_history_entry(&result, elapsed);
    });

    Ok(())
}

/// 获取当前扫描进度（弹出窗口轮询用）
#[tauri::command]
fn get_scan_progress() -> Option<ScanProgress> {
    SCAN_PROGRESS.lock().unwrap().clone()
}

/// 中止正在运行的扫描
#[tauri::command]
fn abort_scan() {
    SCAN_ABORT.store(true, Ordering::SeqCst);
}

/// 获取历史记录列表（摘要，不含 items 减少传输量）
#[tauri::command]
fn get_scan_history() -> Vec<serde_json::Value> {
    load_history()
        .into_iter()
        .map(|e| {
            if e.entry_type == "deletion" {
                serde_json::json!({
                    "id": e.id,
                    "timestamp": e.timestamp,
                    "entry_type": "deletion",
                    "deleted_count": e.deleted_count.unwrap_or(0),
                    "error_count": e.deletion_errors.as_ref().map(|v| v.len()).unwrap_or(0),
                })
            } else {
                serde_json::json!({
                    "id": e.id,
                    "timestamp": e.timestamp,
                    "entry_type": "scan",
                    "total": e.total.unwrap_or(0),
                    "checked": e.checked.unwrap_or(0),
                    "dead_count": e.dead_count.unwrap_or(0),
                    "elapsed_secs": e.elapsed_secs.unwrap_or(0),
                    "item_count": e.items.as_ref().map(|v| v.len()).unwrap_or(0),
                })
            }
        })
        .collect()
}

/// 获取单条历史记录的完整数据（含 items）
#[tauri::command]
fn get_scan_history_detail(id: u64) -> Option<HistoryEntry> {
    load_history().into_iter().find(|e| e.id == id)
}

/// 获取所有已扫描过的 URL（用于"跳过已检测"功能）
#[tauri::command]
fn get_scanned_urls() -> Vec<String> {
    urls_with_latest_alive(&load_history()).into_iter().collect()
}

/// 单条书签的最新检测状态
#[derive(Debug, Clone, serde::Serialize)]
pub struct BookmarkStatus {
    pub name: String,
    pub url: String,
    pub is_dead: Option<bool>,
    pub status_code: Option<u16>,
    pub status_msg: String,
    pub last_scanned: Option<u64>,
}

/// 获取所有书签的最新检测状态（聚合历史记录按 URL 取最新结果）
#[tauri::command]
fn get_aggregated_bookmarks() -> Vec<BookmarkStatus> {
    let path = bookmarks::get_chrome_bookmarks_path();
    let bookmark_urls = match bookmarks::read_chrome_bookmarks(&path) {
        Ok(b) => extract_all_urls(&b),
        Err(_) => return vec![],
    };
    let history = load_history();
    let latest = history::latest_scan_by_url(&history);
    let timestamps: std::collections::HashMap<String, u64> = history
        .iter()
        .filter(|entry| entry.entry_type == "scan")
        .flat_map(|entry| {
            entry
                .items
                .as_ref()
                .map(|items| items.iter().map(move |item| (item.url.clone(), entry.timestamp)))
                .into_iter()
                .flatten()
        })
        .fold(std::collections::HashMap::new(), |mut acc, (url, ts)| {
            acc.entry(url)
                .and_modify(|existing| {
                    if *existing < ts {
                        *existing = ts;
                    }
                })
                .or_insert(ts);
            acc
        });
    bookmark_urls
        .into_iter()
        .map(|(name, url)| {
            let last_scanned = timestamps.get(&url).copied();
            if let Some(item) = latest.get(&url) {
                BookmarkStatus {
                    name,
                    url,
                    is_dead: Some(item.is_dead),
                    status_code: item.status_code,
                    status_msg: item.status.clone(),
                    last_scanned,
                }
            } else {
                BookmarkStatus {
                    name,
                    url,
                    is_dead: None,
                    status_code: None,
                    status_msg: "尚未检测".into(),
                    last_scanned: None,
                }
            }
        })
        .collect()
}

/// 获取按域名聚合的书签健康状况
#[tauri::command]
fn get_domain_aggregations() -> Result<Vec<DomainAggregation>, String> {
    let history = load_history();
    let latest = history::latest_scan_by_url(&history);

    // 按域名分组
    let mut domain_map: HashMap<String, Vec<ScanItem>> = HashMap::new();

    for (url, item) in latest {
        if let Some(domain) = extract_domain(&url) {
            domain_map
                .entry(domain)
                .or_insert_with(Vec::new)
                .push(item.clone());
        }
    }

    // 生成聚合数据
    let mut aggregations: Vec<DomainAggregation> = domain_map
        .into_iter()
        .map(|(domain, bookmarks)| {
            let alive_count = bookmarks.iter().filter(|b| !b.is_dead).count();
            let dead_count = bookmarks.iter().filter(|b| b.is_dead).count();
            let domain_reachable = bookmarks
                .iter()
                .find(|b| b.domain_reachable.is_some())
                .and_then(|b| b.domain_reachable);

            DomainAggregation {
                domain,
                total_bookmarks: bookmarks.len(),
                alive_count,
                dead_count,
                domain_reachable,
                bookmarks,
            }
        })
        .collect();

    // 按失效数量排序（失效多的在前）
    aggregations.sort_by(|a, b| b.dead_count.cmp(&a.dead_count));

    Ok(aggregations)
}

/// 关闭扫描弹出窗口
#[tauri::command]
fn close_popup(app_handle: tauri::AppHandle) {
    if let Some(window) = app_handle.get_webview_window("scan-popup") {
        let _ = window.close();
    }
}

#[tauri::command]
fn clear_scan_history() {
    save_history(&[]);
}

/// 删除书签（通过 Chrome Extension）
#[tauri::command]
async fn delete_bookmarks(
    bookmark_urls: Vec<String>,
    bookmark_names: Vec<String>,
) -> Result<bookmark_server::DeleteResponse, String> {
    use bookmark_server::{BookmarkToDelete, DeleteRequest};

    // 1. 构建删除请求
    let bookmarks: Vec<BookmarkToDelete> = bookmark_urls
        .iter()
        .zip(bookmark_names.iter())
        .map(|(url, name)| BookmarkToDelete {
            url: url.clone(),
            name: name.clone(),
        })
        .collect();

    let request = DeleteRequest {
        bookmarks,
        request_id: format!(
            "req_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        ),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    };

    // 2. 通过 HTTP 服务器发送请求
    let response = bookmark_server::submit_delete_request(&SERVER_STATE, request).await?;

    // 3. 记录删除历史
    let deleted_items: Vec<DeletedItem> = bookmark_urls
        .iter()
        .zip(bookmark_names.iter())
        .filter(|(url, _)| {
            !response
                .errors
                .iter()
                .any(|e| e.url == **url)
        })
        .map(|(url, name)| DeletedItem {
            name: name.clone(),
            url: url.clone(),
            deleted_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        })
        .collect();

    add_deletion_history(deleted_items, response.errors.clone());

    Ok(response)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// 诊断结果
#[derive(Debug, Clone, serde::Serialize)]
struct DiagnoseResult {
    log: String,
    is_dead: bool,
    status_code: Option<u16>,
    message: String,
}

/// 诊断链接检测 - 返回详细的检测信息和结果
#[tauri::command]
async fn diagnose_link(url: String) -> Result<DiagnoseResult, String> {
    use mark_marker_mm::checker::LinkChecker;

    let checker = LinkChecker::new();
    let mut log = String::new();

    log.push_str(&format!("🔍 诊断链接: {}\n\n", url));

    // 1. URL 解析
    log.push_str("步骤 1: URL 解析\n");
    match reqwest::Url::parse(&url) {
        Ok(parsed) => {
            log.push_str(&format!("  ✅ 协议: {}\n", parsed.scheme()));
            log.push_str(&format!("  ✅ 域名: {:?}\n", parsed.host_str()));
            log.push_str(&format!("  ✅ 路径: {}\n\n", parsed.path()));
        }
        Err(e) => {
            log.push_str(&format!("  ❌ 解析失败: {}\n\n", e));
            return Ok(DiagnoseResult {
                log,
                is_dead: true,
                status_code: None,
                message: format!("URL 解析失败: {}", e),
            });
        }
    }

    // 2. HEAD 请求测试
    log.push_str("步骤 2: HEAD 请求\n");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36")
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .unwrap();

    match client.head(&url).send().await {
        Ok(resp) => {
            log.push_str(&format!("  ✅ 状态码: {}\n", resp.status()));
            log.push_str(&format!("  ✅ 最终URL: {}\n", resp.url()));
            if resp.url().as_str() != url {
                log.push_str("  🔄 发生了重定向\n");
            }
            log.push_str("\n");
        }
        Err(e) => {
            log.push_str(&format!("  ❌ HEAD 失败: {}\n\n", e));
        }
    }

    // 3. GET 请求测试
    log.push_str("步骤 3: GET 请求\n");
    match client.get(&url).send().await {
        Ok(resp) => {
            log.push_str(&format!("  ✅ 状态码: {}\n", resp.status()));
            log.push_str(&format!("  ✅ 最终URL: {}\n", resp.url()));
            log.push_str(&format!("  ✅ Content-Type: {:?}\n\n", resp.headers().get("content-type")));
        }
        Err(e) => {
            log.push_str(&format!("  ❌ GET 失败: {}\n\n", e));
        }
    }

    // 4. 当前检测逻辑结果
    log.push_str("步骤 4: 当前检测逻辑结果\n");
    let result = checker.check(&url).await;
    log.push_str(&format!("  状态: {}\n", if result.is_dead { "❌ 失效" } else { "✅ 正常" }));
    log.push_str(&format!("  消息: {}\n", result.message));
    log.push_str(&format!("  状态码: {:?}\n", result.status_code));

    Ok(DiagnoseResult {
        log,
        is_dead: result.is_dead,
        status_code: result.status_code,
        message: result.message,
    })
}

/// 手动更新单个书签的检测结果
#[tauri::command]
fn update_bookmark_result(
    url: String,
    is_dead: bool,
    status_code: Option<u16>,
    message: String,
) -> Result<(), String> {
    let mut entries = load_history();

    // 生成新的 ID
    let id = entries.iter().map(|e| e.id).max().unwrap_or(0) + 1;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    // 创建一个新的扫描记录，只包含这一个书签
    let entry = HistoryEntry {
        id,
        timestamp,
        entry_type: "scan".to_string(),
        total: Some(1),
        checked: Some(1),
        dead_count: Some(if is_dead { 1 } else { 0 }),
        elapsed_secs: Some(0),
        items: Some(vec![ScanItem {
            name: url.clone(),
            url: url.clone(),
            status: message,
            is_dead,
            status_code,
            domain: extract_domain(&url),
            domain_reachable: None,
            domain_checked_at: None,
        }]),
        deleted_count: None,
        deleted_items: None,
        deletion_errors: None,
    };

    entries.insert(0, entry);

    // 保持历史记录数量限制
    let config = get_config();
    if entries.len() > config.max_history_entries {
        entries.truncate(config.max_history_entries);
    }

    save_history(&entries);

    Ok(())
}

/// 在系统默认浏览器中打开 URL
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| format!("打开 URL 失败: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(&["/C", "start", "", &url])
            .spawn()
            .map_err(|e| format!("打开 URL 失败: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| format!("打开 URL 失败: {}", e))?;
    }

    Ok(())
}

pub fn run() {
    // 初始化 tracing 日志系统
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("BMM BookMarkManager Desktop 启动");

    // 启动 HTTP 服务器（用于与 Chrome Extension 通信）
    let server_port = 37521; // 固定端口，避免每次启动变化
    let state = SERVER_STATE.clone();
    tauri::async_runtime::spawn(async move {
        tracing::info!("正在启动 HTTP 服务器，端口: {}", server_port);
        if let Err(e) = bookmark_server::start_server(server_port, state).await {
            tracing::error!("HTTP 服务器启动失败: {:?}", e);
        }
    });

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_bookmarks_info,
            check_network_quality,
            start_scan,
            start_scan_with_params,
            get_scan_progress,
            abort_scan,
            get_scan_history,
            get_scan_history_detail,
            get_scanned_urls,
            get_aggregated_bookmarks,
            get_domain_aggregations,
            close_popup,
            clear_scan_history,
            delete_bookmarks,
            open_url,
            diagnose_link,
            update_bookmark_result,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 桌面应用失败");
}

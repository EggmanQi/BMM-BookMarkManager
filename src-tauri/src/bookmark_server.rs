// HTTP 服务器模块 - 用于与 Chrome Extension 通信
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use warp::Filter;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeleteRequest {
    pub bookmarks: Vec<BookmarkToDelete>,
    pub request_id: String,
    pub timestamp: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BookmarkToDelete {
    pub url: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeleteResponse {
    pub request_id: String,
    pub status: String,
    pub deleted: usize,
    pub errors: Vec<DeletionError>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeletionError {
    pub name: String,
    pub url: String,
    pub reason: String,
    pub message: String,
}

// 全局状态
#[derive(Clone)]
pub struct ServerState {
    pending_request: Arc<Mutex<Option<DeleteRequest>>>,
    result: Arc<Mutex<Option<DeleteResponse>>>,
}

impl ServerState {
    pub fn new() -> Self {
        Self {
            pending_request: Arc::new(Mutex::new(None)),
            result: Arc::new(Mutex::new(None)),
        }
    }
}

/// 启动 HTTP 服务器
pub async fn start_server(port: u16, state: ServerState) -> Result<(), Box<dyn std::error::Error>> {

    // CORS 配置（允许 Extension 访问）
    let cors = warp::cors()
        .allow_any_origin()
        .allow_methods(vec!["GET", "POST", "OPTIONS"])
        .allow_headers(vec!["Content-Type"]);

    // GET /pending - Extension 轮询待处理请求
    let pending_route = warp::get()
        .and(warp::path("pending"))
        .and(with_state(state.clone()))
        .and_then(handle_pending);

    // POST /result - Extension 提交删除结果
    let result_route = warp::post()
        .and(warp::path("result"))
        .and(warp::body::json())
        .and(with_state(state.clone()))
        .and_then(handle_result);

    // GET /status - 健康检查
    let status_route = warp::get()
        .and(warp::path("status"))
        .map(|| warp::reply::json(&serde_json::json!({"status": "ok"})));

    let routes = pending_route
        .or(result_route)
        .or(status_route)
        .with(cors);

    tracing::info!("HTTP 服务器启动在 http://localhost:{}", port);
    warp::serve(routes).run(([127, 0, 0, 1], port)).await;
    Ok(())
}

fn with_state(
    state: ServerState,
) -> impl Filter<Extract = (ServerState,), Error = std::convert::Infallible> + Clone {
    warp::any().map(move || state.clone())
}

async fn handle_pending(state: ServerState) -> Result<impl warp::Reply, warp::Rejection> {
    let pending = state.pending_request.lock().await;
    
    if let Some(ref request) = *pending {
        tracing::debug!("Extension 获取待处理请求: {}", request.request_id);
        Ok(warp::reply::json(request))
    } else {
        // 无待处理请求，返回 404
        Ok(warp::reply::json(&serde_json::json!(null)))
    }
}

async fn handle_result(
    response: DeleteResponse,
    state: ServerState,
) -> Result<impl warp::Reply, warp::Rejection> {
    tracing::info!("收到 Extension 删除结果: {:?}", response);
    
    // 保存结果
    {
        let mut result = state.result.lock().await;
        *result = Some(response.clone());
    }
    
    // 清除待处理请求
    {
        let mut pending = state.pending_request.lock().await;
        *pending = None;
    }
    
    Ok(warp::reply::json(&serde_json::json!({"status": "received"})))
}

// 公开 API：提交删除请求（由 Tauri 命令调用）
pub async fn submit_delete_request(
    state: &ServerState,
    request: DeleteRequest,
) -> Result<DeleteResponse, String> {
    // 1. 将请求放入队列
    {
        let mut pending = state.pending_request.lock().await;
        *pending = Some(request.clone());
    }
    
    tracing::info!("已提交删除请求: {}", request.request_id);
    
    // 2. 等待 Extension 处理（轮询结果）
    let timeout = std::time::Duration::from_secs(30);
    let start = std::time::Instant::now();
    
    loop {
        if start.elapsed() > timeout {
            return Err("删除请求超时，请确保 Chrome Extension 已安装并运行".to_string());
        }
        
        // 检查结果
        {
            let result = state.result.lock().await;
            if let Some(ref response) = *result {
                if response.request_id == request.request_id {
                    let res = response.clone();
                    drop(result);
                    
                    // 清除结果
                    {
                        let mut result_mut = state.result.lock().await;
                        *result_mut = None;
                    }
                    
                    return Ok(res);
                }
            }
        }
        
        // 等待 200ms 后重试
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
}

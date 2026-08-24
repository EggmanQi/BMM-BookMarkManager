// BMM-BookMarkManager - 死链检测模块
// 负责通过 HTTP 请求检测链接是否有效

use std::sync::LazyLock;
use std::time::Duration;

/// 链接检测结果
#[derive(Debug, Clone)]
pub struct LinkCheckResult {
    /// 是否失效
    pub is_dead: bool,
    /// 状态信息
    pub message: String,
    /// HTTP 状态码 (如果有)
    pub status_code: Option<u16>,
}

impl LinkCheckResult {
    /// 创建一个有效的结果
    pub fn alive(message: String, status_code: Option<u16>) -> Self {
        LinkCheckResult {
            is_dead: false,
            message,
            status_code,
        }
    }

    /// 创建一个失效的结果
    pub fn dead(message: String, status_code: Option<u16>) -> Self {
        LinkCheckResult {
            is_dead: true,
            message,
            status_code,
        }
    }
}

/// 可复用 HTTP 客户端的链接检测器
#[derive(Clone)]
pub struct LinkChecker {
    client: reqwest::blocking::Client,
}

impl Default for LinkChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl LinkChecker {
    pub fn new() -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("failed to build HTTP client");
        LinkChecker { client }
    }

    /// 检测一个链接是否失效（先 HEAD，必要时降级 GET）
    pub fn check(&self, url: &str) -> LinkCheckResult {
        match self.client.head(url).send() {
            Ok(response) => {
                let code = response.status().as_u16();
                match code {
                    404 | 410 | 500..=599 | 200..=399 | 401 | 403 => {
                        classify_status(code, "HEAD")
                    }
                    400..=499 => self.try_get_request(url),
                    _ => classify_status(code, "HEAD"),
                }
            }
            Err(_) => self.try_get_request(url),
        }
    }

    fn try_get_request(&self, url: &str) -> LinkCheckResult {
        match self.client.get(url).send() {
            Ok(response) => classify_status(response.status().as_u16(), "GET"),
            Err(e) => LinkCheckResult::dead(format!("请求失败: {}", e), None),
        }
    }
}

static DEFAULT_CHECKER: LazyLock<LinkChecker> = LazyLock::new(LinkChecker::default);

/// 使用进程内共享 Client 检测链接（兼容旧 API）
pub fn is_dead_link(url: &str) -> LinkCheckResult {
    DEFAULT_CHECKER.check(url)
}

/// 根据 HTTP 状态码判定链接是否失效
pub fn classify_status(code: u16, method: &str) -> LinkCheckResult {
    let label = format!("状态码: {} ({})", code, method);
    match code {
        200..=399 => LinkCheckResult::alive(label, Some(code)),
        401 | 403 => LinkCheckResult::alive(label, Some(code)),
        404 | 410 => LinkCheckResult::dead(label, Some(code)),
        500..=599 => LinkCheckResult::dead(label, Some(code)),
        400..=499 => LinkCheckResult::dead(label, Some(code)),
        _ => LinkCheckResult::alive(label, Some(code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_link_result_constructors() {
        let alive = LinkCheckResult::alive("OK".into(), Some(200));
        assert!(!alive.is_dead);
        assert_eq!(alive.status_code, Some(200));

        let dead = LinkCheckResult::dead("Not Found".into(), Some(404));
        assert!(dead.is_dead);
        assert_eq!(dead.status_code, Some(404));
    }

    #[test]
    fn test_classify_status() {
        assert!(!classify_status(200, "GET").is_dead);
        assert!(!classify_status(301, "HEAD").is_dead);
        assert!(!classify_status(403, "GET").is_dead);
        assert!(classify_status(404, "HEAD").is_dead);
        assert!(classify_status(410, "GET").is_dead);
        assert!(classify_status(503, "GET").is_dead);
        assert!(classify_status(400, "GET").is_dead);
    }
}

#[cfg(test)]
mod http_tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    async fn check_url(url: String) -> LinkCheckResult {
        tokio::task::spawn_blocking(move || LinkChecker::new().check(&url))
            .await
            .expect("spawn_blocking failed")
    }

    #[tokio::test]
    async fn head_200_is_alive() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/ok"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let url = format!("{}/ok", server.uri());
        let r = check_url(url).await;
        assert!(!r.is_dead);
        assert_eq!(r.status_code, Some(200));
    }

    #[tokio::test]
    async fn head_404_is_dead_without_get() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/missing"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/missing"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;

        let url = format!("{}/missing", server.uri());
        let r = check_url(url).await;
        assert!(r.is_dead);
        assert_eq!(r.status_code, Some(404));
    }

    #[tokio::test]
    async fn head_405_falls_back_to_get_200() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/fallback"))
            .respond_with(ResponseTemplate::new(405))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/fallback"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let url = format!("{}/fallback", server.uri());
        let r = check_url(url).await;
        assert!(!r.is_dead);
    }

    #[tokio::test]
    async fn get_503_is_dead() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/error"))
            .respond_with(ResponseTemplate::new(405))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/error"))
            .respond_with(ResponseTemplate::new(503))
            .mount(&server)
            .await;

        let url = format!("{}/error", server.uri());
        let r = check_url(url).await;
        assert!(r.is_dead);
        assert_eq!(r.status_code, Some(503));
    }

    #[tokio::test]
    async fn get_403_is_alive() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/forbidden"))
            .respond_with(ResponseTemplate::new(405))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/forbidden"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;

        let url = format!("{}/forbidden", server.uri());
        let r = check_url(url).await;
        assert!(!r.is_dead);
    }

    #[test]
    fn connection_failure_is_dead() {
        let checker = LinkChecker::new();
        let r = checker.check("http://192.0.2.1:9/unreachable");
        assert!(r.is_dead);
    }
}

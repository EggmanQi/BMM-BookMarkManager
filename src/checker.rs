// BMM-BookMarkManager - 死链检测模块
// 负责通过 HTTP 请求检测链接是否有效

use std::net::IpAddr;
use std::sync::LazyLock;
use std::time::Duration;
use url::Url;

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

/// 检查 URL 是否安全（阻止 SSRF 攻击：内网地址、私有 IP）
fn is_safe_url(url_str: &str) -> Result<(), String> {
    let url = Url::parse(url_str).map_err(|_| "无效的 URL 格式".to_string())?;

    // 只允许 http/https
    match url.scheme() {
        "http" | "https" => {}
        _ => return Err(format!("不支持的协议: {}", url.scheme())),
    }

    // 检查主机名
    if let Some(host) = url.host_str() {
        // 如果是 IP 地址，检查是否为内网
        if let Ok(ip) = host.parse::<IpAddr>() {
            match ip {
                IpAddr::V4(ipv4) => {
                    if ipv4.is_private()
                        || ipv4.is_loopback()
                        || ipv4.is_link_local()
                        || ipv4.octets()[0] == 0
                    {
                        return Err("拒绝访问内网地址".to_string());
                    }
                }
                IpAddr::V6(ipv6) => {
                    if ipv6.is_loopback() || ipv6.is_unspecified() {
                        return Err("拒绝访问内网地址".to_string());
                    }
                }
            }
        }

        // 额外检查：阻止已知的内网域名
        let blocked_domains = ["localhost", "local", "internal"];
        if blocked_domains.iter().any(|&d| host.ends_with(d)) {
            return Err("拒绝访问内网域名".to_string());
        }
    }

    Ok(())
}

/// 可复用 HTTP 客户端的链接检测器
#[derive(Clone)]
pub struct LinkChecker {
    client: reqwest::Client,
    #[cfg(test)]
    skip_security_check: bool,
}

impl Default for LinkChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl LinkChecker {
    pub fn new() -> Self {
        let config = crate::config::Config::new();
        Self::with_config(&config)
    }

    pub fn with_config(config: &crate::config::Config) -> Self {
        let client = reqwest::Client::builder()
            .timeout(config.http_timeout)
            .build()
            .expect("failed to build HTTP client");
        LinkChecker {
            client,
            #[cfg(test)]
            skip_security_check: false,
        }
    }

    #[cfg(test)]
    fn new_for_test() -> Self {
        let config = crate::config::Config::new();
        let client = reqwest::Client::builder()
            .timeout(config.http_timeout)
            .build()
            .expect("failed to build HTTP client");
        LinkChecker {
            client,
            skip_security_check: true,
        }
    }

    /// 检测一个链接是否失效（先 HEAD，必要时降级 GET）
    pub async fn check(&self, url: &str) -> LinkCheckResult {
        // 先验证 URL 安全性（防止 SSRF 攻击）
        #[cfg(not(test))]
        {
            if let Err(e) = is_safe_url(url) {
                return LinkCheckResult::dead(format!("安全检查失败: {}", e), None);
            }
        }

        #[cfg(test)]
        {
            if !self.skip_security_check {
                if let Err(e) = is_safe_url(url) {
                    return LinkCheckResult::dead(format!("安全检查失败: {}", e), None);
                }
            }
        }

        match self.client.head(url).send().await {
            Ok(response) => {
                let code = response.status().as_u16();
                match code {
                    404 | 410 | 500..=599 | 200..=399 | 401 | 403 => {
                        classify_status(code, "HEAD")
                    }
                    400..=499 => self.try_get_request(url).await,
                    _ => classify_status(code, "HEAD"),
                }
            }
            Err(_) => self.try_get_request(url).await,
        }
    }

    async fn try_get_request(&self, url: &str) -> LinkCheckResult {
        match self.client.get(url).send().await {
            Ok(response) => classify_status(response.status().as_u16(), "GET"),
            Err(e) => LinkCheckResult::dead(format!("请求失败: {}", e), None),
        }
    }
}

static DEFAULT_CHECKER: LazyLock<LinkChecker> = LazyLock::new(LinkChecker::default);

/// 使用进程内共享 Client 检测链接（兼容旧 API - 需要在异步上下文中调用）
pub async fn is_dead_link(url: &str) -> LinkCheckResult {
    DEFAULT_CHECKER.check(url).await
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
        LinkChecker::new_for_test().check(&url).await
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

    #[tokio::test]
    async fn connection_failure_is_dead() {
        let checker = LinkChecker::new();
        let r = checker.check("http://192.0.2.1:9/unreachable").await;
        assert!(r.is_dead);
    }
}

#[cfg(test)]
mod security_tests {
    use super::*;

    #[tokio::test]
    async fn test_block_private_ipv4() {
        let checker = LinkChecker::new();

        // 测试私有 IP 地址段
        let r = checker.check("http://192.168.1.1").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));

        let r = checker.check("http://10.0.0.1").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));

        let r = checker.check("http://172.16.0.1").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));
    }

    #[tokio::test]
    async fn test_block_loopback() {
        let checker = LinkChecker::new();

        let r = checker.check("http://127.0.0.1").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));

        let r = checker.check("http://localhost").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));
    }

    #[tokio::test]
    async fn test_block_internal_domains() {
        let checker = LinkChecker::new();

        let r = checker.check("http://internal.company.local").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));

        let r = checker.check("http://service.internal").await;
        assert!(r.is_dead);
        assert!(r.message.contains("安全检查失败"));
    }

    #[tokio::test]
    async fn test_block_file_protocol() {
        let checker = LinkChecker::new();

        let r = checker.check("file:///etc/passwd").await;
        assert!(r.is_dead);
        assert!(r.message.contains("不支持的协议"));
    }

    #[tokio::test]
    async fn test_block_ftp_protocol() {
        let checker = LinkChecker::new();

        let r = checker.check("ftp://internal.server/file").await;
        assert!(r.is_dead);
        assert!(r.message.contains("不支持的协议"));
    }

    #[test]
    fn test_allow_public_url() {
        // 测试 is_safe_url 直接允许公网地址
        assert!(is_safe_url("https://www.google.com").is_ok());
        assert!(is_safe_url("http://example.com").is_ok());
        assert!(is_safe_url("https://github.com/user/repo").is_ok());
    }
}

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
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .redirect(reqwest::redirect::Policy::limited(10))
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

/// 从 URL 中提取域名
///
/// # Examples
///
/// ```
/// use bmm::checker::extract_domain;
///
/// assert_eq!(extract_domain("https://example.com/path/to/page"), Some("example.com".to_string()));
/// assert_eq!(extract_domain("https://sub.example.com/page"), Some("sub.example.com".to_string()));
/// assert_eq!(extract_domain("invalid-url"), None);
/// ```
pub fn extract_domain(url_str: &str) -> Option<String> {
    Url::parse(url_str)
        .ok()
        .and_then(|url| url.host_str().map(|h| h.to_string()))
}

/// 检测域名根路径是否可达
///
/// 检测域名首页（https://{domain}/）是否可访问。
/// 2xx, 3xx, 401, 403 状态都视为可达（说明域名存活）。
///
/// # Arguments
///
/// * `domain` - 域名字符串（如 "example.com"）
/// * `client` - reqwest::Client 实例
///
/// # Returns
///
/// * `Ok(true)` - 域名可达
/// * `Ok(false)` - 域名不可达（连接失败或 4xx/5xx）
/// * `Err(String)` - 安全检查失败
///
/// # Examples
///
/// ```no_run
/// use bmm::checker::check_domain_health;
///
/// #[tokio::main]
/// async fn main() {
///     let client = reqwest::Client::new();
///     let is_reachable = check_domain_health("github.com", &client).await;
///     assert!(is_reachable.is_ok());
/// }
/// ```
pub async fn check_domain_health(
    domain: &str,
    client: &reqwest::Client,
) -> Result<bool, String> {
    check_domain_health_internal(domain, client, false).await
}

#[cfg(test)]
async fn check_domain_health_for_test(
    domain: &str,
    client: &reqwest::Client,
) -> Result<bool, String> {
    check_domain_health_internal(domain, client, true).await
}

async fn check_domain_health_internal(
    domain: &str,
    client: &reqwest::Client,
    skip_security: bool,
) -> Result<bool, String> {
    // 如果已经包含协议（测试场景），直接使用；否则添加 https://
    let root_url = if domain.starts_with("http://") || domain.starts_with("https://") {
        domain.to_string()
    } else {
        format!("https://{}/", domain)
    };

    // 安全检查（复用现有的 SSRF 防护）
    if !skip_security {
        if let Err(e) = is_safe_url(&root_url) {
            return Err(format!("域名检查安全失败: {}", e));
        }
    }

    // 检测域名根路径，10 秒超时
    match client
        .head(&root_url)
        .timeout(Duration::from_secs(10))
        .send()
        .await
    {
        Ok(resp) => {
            // 2xx, 3xx, 401, 403 都认为域名可达
            let is_reachable = resp.status().is_success()
                || resp.status().is_redirection()
                || resp.status() == 401
                || resp.status() == 403;
            Ok(is_reachable)
        }
        Err(_) => Ok(false), // 连接失败认为不可达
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

    #[test]
    fn test_extract_domain() {
        // 标准 URL
        assert_eq!(
            extract_domain("https://example.com/path/to/page"),
            Some("example.com".to_string())
        );
        assert_eq!(
            extract_domain("https://sub.example.com/page"),
            Some("sub.example.com".to_string())
        );
        // 带端口
        assert_eq!(
            extract_domain("https://example.com:8080/path"),
            Some("example.com".to_string())
        );
        // HTTP
        assert_eq!(
            extract_domain("http://example.com/"),
            Some("example.com".to_string())
        );
        // 无效 URL
        assert_eq!(extract_domain("invalid-url"), None);
        assert_eq!(extract_domain(""), None);
        // 特殊协议（bookmarklet）
        assert_eq!(extract_domain("javascript:alert('test')"), None);
    }
}

#[cfg(test)]
mod domain_health_tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_domain_health_reachable_200() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let client = reqwest::Client::new();
        // 传递完整的 base URL（包含协议和端口）
        let result = check_domain_health_for_test(&server.uri(), &client).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true);
    }

    #[tokio::test]
    async fn test_domain_health_reachable_redirect() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/"))
            .respond_with(ResponseTemplate::new(301))
            .mount(&server)
            .await;

        let client = reqwest::Client::new();
        let result = check_domain_health_for_test(&server.uri(), &client).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true);
    }

    #[tokio::test]
    async fn test_domain_health_reachable_auth_required() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let client = reqwest::Client::new();
        let result = check_domain_health_for_test(&server.uri(), &client).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true);
    }

    #[tokio::test]
    async fn test_domain_health_unreachable_404() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let client = reqwest::Client::new();
        let result = check_domain_health_for_test(&server.uri(), &client).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
    }

    #[tokio::test]
    async fn test_domain_health_unreachable_server_error() {
        let server = MockServer::start().await;
        Mock::given(method("HEAD"))
            .and(path("/"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let client = reqwest::Client::new();
        let result = check_domain_health_for_test(&server.uri(), &client).await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
    }

    #[tokio::test]
    async fn test_domain_health_blocks_private_ip() {
        let client = reqwest::Client::new();
        let result = check_domain_health("192.168.1.1", &client).await;

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("安全失败"));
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

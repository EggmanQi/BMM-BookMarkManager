# SSRF 安全修复示例

## 问题描述
当前 `src/checker.rs` 会直接请求书签中的任意 URL，存在 SSRF（服务端请求伪造）风险。

## 修复方案

### 1. 添加 URL 验证依赖

```toml
# Cargo.toml
[dependencies]
url = "2.5"
```

### 2. 在 src/checker.rs 中添加验证逻辑

```rust
use std::net::{IpAddr, Ipv4Addr};
use url::Url;

/// 检查 URL 是否安全（阻止内网地址）
fn is_safe_url(url_str: &str) -> Result<(), String> {
    let url = Url::parse(url_str)
        .map_err(|_| "无效的 URL 格式".to_string())?;
    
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
                        || ipv4.octets()[0] == 0 {
                        return Err("拒绝访问内网地址".to_string());
                    }
                }
                IpAddr::V6(ipv6) => {
                    if ipv6.is_loopback() 
                        || ipv6.is_unspecified() {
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

impl LinkChecker {
    /// 检测一个链接是否失效（带安全验证）
    pub fn check(&self, url: &str) -> LinkCheckResult {
        // 先验证 URL 安全性
        if let Err(e) = is_safe_url(url) {
            return LinkCheckResult::dead(
                format!("安全检查失败: {}", e),
                None
            );
        }
        
        // 原有检测逻辑
        match self.client.head(url).send() {
            // ... 保持不变
        }
    }
}

#[cfg(test)]
mod security_tests {
    use super::*;

    #[test]
    fn test_block_private_ip() {
        assert!(is_safe_url("http://192.168.1.1").is_err());
        assert!(is_safe_url("http://10.0.0.1").is_err());
        assert!(is_safe_url("http://127.0.0.1").is_err());
        assert!(is_safe_url("http://localhost").is_err());
    }

    #[test]
    fn test_allow_public_url() {
        assert!(is_safe_url("https://www.google.com").is_ok());
        assert!(is_safe_url("http://example.com").is_ok());
    }

    #[test]
    fn test_block_file_protocol() {
        assert!(is_safe_url("file:///etc/passwd").is_err());
        assert!(is_safe_url("ftp://internal.server").is_err());
    }
}
```

## 测试验证

```bash
cargo test security_tests
```

## 风险评估

- **修复前风险等级：** 🔴 高危
- **修复后风险等级：** 🟢 低风险
- **影响范围：** 所有书签 URL 检测功能

## 参考资料

- [OWASP SSRF Prevention](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html)
- [Private IP Ranges (RFC 1918)](https://datatracker.ietf.org/doc/html/rfc1918)

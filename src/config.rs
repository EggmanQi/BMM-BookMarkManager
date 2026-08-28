// BMM-BookMarkManager - 配置模块
// 集中管理应用配置参数

use std::time::Duration;

/// 应用配置
#[derive(Debug, Clone)]
pub struct Config {
    /// HTTP 请求超时时间
    pub http_timeout: Duration,
    /// CLI 模式下的扫描样本数
    pub cli_sample_size: usize,
    /// 桌面应用的并发扫描数
    pub desktop_concurrency: usize,
    /// 历史记录最大保存数量
    pub max_history_entries: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            http_timeout: Duration::from_secs(20),
            cli_sample_size: 10,
            desktop_concurrency: 5,
            max_history_entries: 20,
        }
    }
}

impl Config {
    /// 创建默认配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 从环境变量加载配置（可选）
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(timeout) = std::env::var("BMM_HTTP_TIMEOUT") {
            if let Ok(secs) = timeout.parse::<u64>() {
                config.http_timeout = Duration::from_secs(secs);
            }
        }

        if let Ok(sample_size) = std::env::var("BMM_CLI_SAMPLE_SIZE") {
            if let Ok(size) = sample_size.parse::<usize>() {
                config.cli_sample_size = size;
            }
        }

        if let Ok(concurrency) = std::env::var("BMM_DESKTOP_CONCURRENCY") {
            if let Ok(count) = concurrency.parse::<usize>() {
                config.desktop_concurrency = count;
            }
        }

        if let Ok(max_history) = std::env::var("BMM_MAX_HISTORY") {
            if let Ok(count) = max_history.parse::<usize>() {
                config.max_history_entries = count;
            }
        }

        config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean_env_vars() {
        std::env::remove_var("BMM_HTTP_TIMEOUT");
        std::env::remove_var("BMM_CLI_SAMPLE_SIZE");
        std::env::remove_var("BMM_DESKTOP_CONCURRENCY");
        std::env::remove_var("BMM_MAX_HISTORY");
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.http_timeout, Duration::from_secs(20));
        assert_eq!(config.cli_sample_size, 10);
        assert_eq!(config.desktop_concurrency, 5);
        assert_eq!(config.max_history_entries, 20);
    }

    #[test]
    fn test_new_config() {
        let config = Config::new();
        assert_eq!(config.http_timeout, Duration::from_secs(20));
    }

    /// Note: This test modifies process-wide environment variables.
    /// Run with `cargo test -- --test-threads=1` if experiencing flakiness.
    #[test]
    fn test_from_env_comprehensive() {
        clean_env_vars();

        // Test 1: All environment variables set
        std::env::set_var("BMM_HTTP_TIMEOUT", "45");
        std::env::set_var("BMM_CLI_SAMPLE_SIZE", "25");
        std::env::set_var("BMM_DESKTOP_CONCURRENCY", "8");
        std::env::set_var("BMM_MAX_HISTORY", "50");

        let config = Config::from_env();
        assert_eq!(config.http_timeout, Duration::from_secs(45));
        assert_eq!(config.cli_sample_size, 25);
        assert_eq!(config.desktop_concurrency, 8);
        assert_eq!(config.max_history_entries, 50);

        clean_env_vars();

        // Test 2: Invalid values fallback to defaults
        std::env::set_var("BMM_HTTP_TIMEOUT", "invalid");
        std::env::set_var("BMM_CLI_SAMPLE_SIZE", "not_a_number");
        let config = Config::from_env();
        assert_eq!(config.http_timeout, Duration::from_secs(20));
        assert_eq!(config.cli_sample_size, 10);

        clean_env_vars();

        // Test 3: Partial configuration (only some vars set)
        std::env::set_var("BMM_HTTP_TIMEOUT", "30");
        std::env::set_var("BMM_MAX_HISTORY", "100");
        let config = Config::from_env();
        assert_eq!(config.http_timeout, Duration::from_secs(30));
        assert_eq!(config.cli_sample_size, 10); // default
        assert_eq!(config.desktop_concurrency, 5); // default
        assert_eq!(config.max_history_entries, 100);

        clean_env_vars();
    }
}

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
}

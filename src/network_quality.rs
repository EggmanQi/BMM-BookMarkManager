// BMM-BookMarkManager - 网络质量检测模块
// 在扫描前快速检测网络质量，帮助用户做出知情决策

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// 网络质量等级
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QualityLevel {
    #[serde(rename = "excellent")]
    Excellent, // 优秀
    #[serde(rename = "good")]
    Good, // 良好
    #[serde(rename = "fair")]
    Fair, // 一般
    #[serde(rename = "poor")]
    Poor, // 差
}

/// 网络质量报告
#[derive(Debug, Clone, Serialize)]
pub struct NetworkQualityReport {
    /// 质量等级
    pub quality_level: QualityLevel,
    /// 成功测试的站点数
    pub tested_count: usize,
    /// 失败的站点数
    pub failed_count: usize,
    /// 平均响应时间（毫秒）
    pub avg_response_time_ms: u32,
    /// 失败率 (0.0-1.0)
    pub fail_rate: f32,
    /// 推荐的超时时间（秒）
    pub recommended_timeout_secs: u64,
    /// 推荐的并发数
    pub recommended_concurrency: usize,
    /// 用户友好的提示信息
    pub user_message: String,
}

/// 测试站点列表（国内外均衡）
const TEST_URLS: [&str; 5] = [
    "https://google.com",     // 国际 CDN
    "https://cloudflare.com", // 全球 CDN
    "https://baidu.com",      // 国内门户
    "https://qq.com",         // 国内 CDN
    "https://github.com",     // 开发者常用
];

/// 网络质量检测器
pub struct NetworkQualityChecker {
    client: reqwest::Client,
    timeout_per_host: Duration,
}

impl NetworkQualityChecker {
    /// 创建新的检测器
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(1500)) // 单站点超时 1.5 秒
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            timeout_per_host: Duration::from_millis(1500),
        }
    }

    /// 执行网络质量检测
    pub async fn check(&self) -> Result<NetworkQualityReport, String> {
        let start = Instant::now();

        // 并发检测所有站点
        let mut tasks = Vec::new();
        for url in TEST_URLS {
            let client = self.client.clone();
            let url_owned = url.to_string();
            tasks.push(tokio::spawn(async move {
                test_single_host(client, &url_owned).await
            }));
        }

        // 等待所有任务完成（全局 5 秒超时）
        let results = match tokio::time::timeout(
            Duration::from_secs(5),
            futures::future::join_all(tasks),
        )
        .await
        {
            Ok(results) => results,
            Err(_) => {
                return Err("网络质量检测超时（5秒）".to_string());
            }
        };

        // 统计成功和失败
        let mut success_times = Vec::new();
        let mut failed = 0;

        for result in results {
            match result {
                Ok(Ok(time_ms)) => success_times.push(time_ms),
                _ => failed += 1,
            }
        }

        let tested_count = TEST_URLS.len() - failed;

        // 如果所有站点都失败，返回错误
        if tested_count == 0 {
            return Err("无法连接到任何测试站点，请检查网络连接".to_string());
        }

        // 计算指标
        let fail_rate = failed as f32 / TEST_URLS.len() as f32;
        let avg_latency = if success_times.is_empty() {
            5000 // 全部失败，设为最大值
        } else {
            success_times.iter().sum::<u32>() / success_times.len() as u32
        };

        // 分级
        let level = classify_quality(avg_latency, fail_rate);
        let (timeout, concurrency) = suggest_config(&level, avg_latency);
        let user_message = generate_user_message(&level, avg_latency, fail_rate, tested_count);

        Ok(NetworkQualityReport {
            quality_level: level,
            tested_count,
            failed_count: failed,
            avg_response_time_ms: avg_latency,
            fail_rate,
            recommended_timeout_secs: timeout,
            recommended_concurrency: concurrency,
            user_message,
        })
    }
}

impl Default for NetworkQualityChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// 测试单个站点的响应时间
async fn test_single_host(client: reqwest::Client, url: &str) -> Result<u32, String> {
    let start = Instant::now();

    // 使用 HEAD 请求（更快）
    match client.head(url).send().await {
        Ok(_) => {
            let elapsed = start.elapsed().as_millis() as u32;
            Ok(elapsed)
        }
        Err(e) => Err(format!("请求失败: {}", e)),
    }
}

/// 根据延迟和失败率分级
fn classify_quality(avg_latency: u32, fail_rate: f32) -> QualityLevel {
    // 优先判断差
    if avg_latency > 3000 || fail_rate > 0.5 {
        return QualityLevel::Poor;
    }

    // 判断优秀
    if avg_latency < 500 && fail_rate < 0.05 {
        return QualityLevel::Excellent;
    }

    // 判断一般
    if avg_latency > 1500 || fail_rate > 0.2 {
        return QualityLevel::Fair;
    }

    // 默认良好
    QualityLevel::Good
}

/// 根据质量等级生成配置建议
fn suggest_config(level: &QualityLevel, avg_latency: u32) -> (u64, usize) {
    match level {
        QualityLevel::Excellent => (20, 5), // 保持默认
        QualityLevel::Good => (30, 5),      // 增加超时
        QualityLevel::Fair => {
            // 根据延迟细化调整
            if avg_latency > 2000 {
                (45, 2) // 高延迟：大幅增加超时，降低并发
            } else {
                (45, 3)
            }
        }
        QualityLevel::Poor => (60, 1), // 最保守参数
    }
}

/// 生成用户友好的提示信息
fn generate_user_message(
    level: &QualityLevel,
    avg_latency: u32,
    fail_rate: f32,
    tested_count: usize,
) -> String {
    match level {
        QualityLevel::Excellent => {
            format!(
                "您的网络质量优秀！平均延迟 {} ms，可以放心扫描。",
                avg_latency
            )
        }
        QualityLevel::Good => {
            format!(
                "您的网络质量良好。平均延迟 {} ms，建议增加超时至 30 秒以减少误判。",
                avg_latency
            )
        }
        QualityLevel::Fair => {
            let fail_pct = (fail_rate * 100.0).round() as u32;
            format!(
                "您的网络波动较大（平均延迟 {} ms，失败率 {}%）。建议调整参数或稍后重试。",
                avg_latency, fail_pct
            )
        }
        QualityLevel::Poor => {
            let fail_pct = (fail_rate * 100.0).round() as u32;
            if tested_count <= 2 {
                format!(
                    "网络质量很差，仅 {}/{} 个站点可连接。强烈建议检查网络连接或延后扫描。",
                    tested_count,
                    TEST_URLS.len()
                )
            } else {
                format!(
                    "网络质量很差（平均延迟 {} ms，失败率 {}%）。强烈建议检查网络或延后扫描。",
                    avg_latency, fail_pct
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_excellent() {
        assert_eq!(classify_quality(400, 0.02), QualityLevel::Excellent);
        assert_eq!(classify_quality(450, 0.0), QualityLevel::Excellent);
    }

    #[test]
    fn test_classify_good() {
        assert_eq!(classify_quality(800, 0.1), QualityLevel::Good);
        assert_eq!(classify_quality(1200, 0.15), QualityLevel::Good);
    }

    #[test]
    fn test_classify_fair() {
        assert_eq!(classify_quality(1800, 0.15), QualityLevel::Fair);
        assert_eq!(classify_quality(2500, 0.35), QualityLevel::Fair);
        assert_eq!(classify_quality(1000, 0.25), QualityLevel::Fair);
    }

    #[test]
    fn test_classify_poor() {
        assert_eq!(classify_quality(3500, 0.6), QualityLevel::Poor);
        assert_eq!(classify_quality(4000, 0.3), QualityLevel::Poor);
        assert_eq!(classify_quality(2000, 0.55), QualityLevel::Poor);
    }

    #[test]
    fn test_suggest_config_excellent() {
        let (timeout, concurrency) = suggest_config(&QualityLevel::Excellent, 300);
        assert_eq!(timeout, 20);
        assert_eq!(concurrency, 5);
    }

    #[test]
    fn test_suggest_config_good() {
        let (timeout, concurrency) = suggest_config(&QualityLevel::Good, 800);
        assert_eq!(timeout, 30);
        assert_eq!(concurrency, 5);
    }

    #[test]
    fn test_suggest_config_fair_high_latency() {
        let (timeout, concurrency) = suggest_config(&QualityLevel::Fair, 2100);
        assert_eq!(timeout, 45);
        assert_eq!(concurrency, 2);
    }

    #[test]
    fn test_suggest_config_fair_medium_latency() {
        let (timeout, concurrency) = suggest_config(&QualityLevel::Fair, 1800);
        assert_eq!(timeout, 45);
        assert_eq!(concurrency, 3);
    }

    #[test]
    fn test_suggest_config_poor() {
        let (timeout, concurrency) = suggest_config(&QualityLevel::Poor, 3500);
        assert_eq!(timeout, 60);
        assert_eq!(concurrency, 1);
    }

    #[test]
    fn test_generate_user_message_excellent() {
        let msg = generate_user_message(&QualityLevel::Excellent, 350, 0.0, 5);
        assert!(msg.contains("优秀"));
        assert!(msg.contains("350"));
    }

    #[test]
    fn test_generate_user_message_poor() {
        let msg = generate_user_message(&QualityLevel::Poor, 3500, 0.6, 2);
        assert!(msg.contains("很差"));
        assert!(msg.contains("2/5"));
    }
}

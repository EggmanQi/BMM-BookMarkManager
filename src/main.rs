// BMM-BookMarkManager - CLI 入口
// 使用 lib.rs 提供的模块化 API

use mark_marker_mm::{
    bookmarks::{extract_all_urls, get_chrome_bookmarks_path, read_chrome_bookmarks},
    checker::LinkChecker,
    cli::CliDisplay,
    Config,
};

#[tokio::main]
async fn main() {
    // 初始化 tracing 日志系统
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tracing::info!("BMM BookMarkManager 启动");

    // 加载配置
    let config = Config::from_env();

    CliDisplay::print_header();

    // 1. 找到 Chrome 书签文件的位置
    let bookmarks_path = get_chrome_bookmarks_path();
    CliDisplay::print_bookmarks_path(&bookmarks_path);

    // 2. 读取并解析书签文件
    tracing::info!("正在读取并解析书签文件");
    let bookmarks = match read_chrome_bookmarks(&bookmarks_path) {
        Ok(b) => b,
        Err(e) => {
            tracing::error!("读取书签失败: {}", e);
            return;
        }
    };

    // 3. 提取所有 URL
    let urls = extract_all_urls(&bookmarks);
    CliDisplay::print_total_urls(urls.len());

    // 4. 扫描链接（使用配置的样本数）
    let sample_size = config.cli_sample_size;
    CliDisplay::print_scan_start(sample_size);
    let sample_urls: Vec<_> = urls.iter().take(sample_size).collect();
    let mut dead_links: Vec<(String, String, String)> = Vec::new();
    let checker = LinkChecker::with_config(&config);

    for (i, (name, url)) in sample_urls.iter().enumerate() {
        print!("  {}: 检测中... {}", i + 1, name);
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        let result = checker.check(url).await;
        if result.is_dead {
            dead_links.push((name.clone(), url.clone(), result.message.clone()));
        }
        CliDisplay::print_link_progress(i, name, &result);
    }

    // 5. 打印结果
    CliDisplay::print_summary(sample_urls.len(), dead_links.len());
    CliDisplay::print_dead_links(&dead_links);
}

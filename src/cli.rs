// BMM-BookMarkManager - CLI 显示模块
// 负责控制台输出的格式化和显示

use crate::checker::LinkCheckResult;

/// CLI 显示相关的工具函数
pub struct CliDisplay;

impl CliDisplay {
    /// 打印欢迎标题
    pub fn print_header() {
        println!("Mark Marker-MM - 书签死链检测工具");
        println!("==================================");
    }

    /// 打印书签文件路径
    pub fn print_bookmarks_path(path: &std::path::PathBuf) {
        println!("Chrome 书签文件路径: {:?}\n", path);
    }

    /// 打印书签总数
    pub fn print_total_urls(count: usize) {
        println!("找到 {} 个书签链接\n", count);
    }

    /// 打印开始扫描信息
    pub fn print_scan_start(count: usize) {
        println!("开始扫描前 {} 个链接（超时时间 20 秒）...", count);
        println!("-----------------------------------------");
    }

    /// 打印单个链接的检测进度和结果
    pub fn print_link_progress(index: usize, name: &str, result: &LinkCheckResult) {
        let icon = if result.is_dead { "❌" } else { "✅" };
        println!("  {}: {} {} ({})", index + 1, name, icon, result.message);
    }

    /// 打印扫描完成总结
    pub fn print_summary(total: usize, dead_count: usize) {
        println!("\n扫描完成！");
        println!(
            "检测了 {} 个链接，其中 {} 个失效",
            total, dead_count
        );
    }

    /// 打印失效链接列表
    pub fn print_dead_links(dead_links: &[(String, String, String)]) {
        if dead_links.is_empty() {
            return;
        }
        println!("\n失效链接列表:");
        for (name, url, msg) in dead_links {
            println!("  - {}: {}", name, url);
            println!("    原因: {}", msg);
        }
    }
}

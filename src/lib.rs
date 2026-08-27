// BMM-BookMarkManager - 核心库
// 提供书签解析、死链检测、CLI 显示的公共 API

pub mod bookmarks;
pub mod checker;
pub mod cli;
pub mod config;
pub mod network_quality;

pub use bookmarks::{get_chrome_bookmarks_path, read_chrome_bookmarks, extract_all_urls, ChromeBookmarks};
pub use checker::{classify_status, is_dead_link, LinkCheckResult, LinkChecker};
pub use cli::CliDisplay;
pub use config::Config;

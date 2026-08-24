// BMM-BookMarkManager - 书签解析模块
// 负责读取和解析 Chrome 书签文件
// 提供数据结构和解析函数

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

/// Chrome 书签文件的根结构
#[derive(Debug, serde::Deserialize)]
pub struct ChromeBookmarks {
    pub roots: ChromeRoots,
}

#[derive(Debug, serde::Deserialize)]
pub struct ChromeRoots {
    pub bookmark_bar: ChromeFolder,
    #[serde(default)]
    pub other_bookmarks: ChromeFolder,
    #[serde(default)]
    pub synced: ChromeFolder,
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct ChromeFolder {
    pub children: Vec<ChromeNode>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type")]
pub enum ChromeNode {
    #[serde(rename = "folder")]
    Folder {
        children: Vec<ChromeNode>,
        #[allow(dead_code)]
        name: String,
    },
    #[serde(rename = "url")]
    Url {
        url: String,
        name: String,
    },
}

/// 获取 Chrome 书签文件的路径
/// macOS: ~/Library/Application Support/Google/Chrome/Default/Bookmarks
pub fn get_chrome_bookmarks_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("无法找到用户主目录");
    path.push("Library");
    path.push("Application Support");
    path.push("Google");
    path.push("Chrome");
    path.push("Default");
    path.push("Bookmarks");
    path
}

/// 读取并解析 Chrome 书签文件
pub fn read_chrome_bookmarks(path: &PathBuf) -> Result<ChromeBookmarks, Box<dyn std::error::Error>> {
    let mut file = File::open(path)?;
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    let bookmarks: ChromeBookmarks = serde_json::from_str(&content)?;
    Ok(bookmarks)
}

/// 从书签结构中递归提取所有 URL
/// 返回 Vec<(name, url)>
pub fn extract_all_urls(bookmarks: &ChromeBookmarks) -> Vec<(String, String)> {
    let mut urls = Vec::new();
    extract_urls_from_node_list(&bookmarks.roots.bookmark_bar.children, &mut urls);
    extract_urls_from_node_list(&bookmarks.roots.other_bookmarks.children, &mut urls);
    extract_urls_from_node_list(&bookmarks.roots.synced.children, &mut urls);
    urls
}

/// 递归从节点列表中提取 URL
fn extract_urls_from_node_list(nodes: &[ChromeNode], urls: &mut Vec<(String, String)>) {
    for node in nodes {
        match node {
            ChromeNode::Url { url, name } => {
                urls.push((name.clone(), url.clone()));
            }
            ChromeNode::Folder { children, .. } => {
                extract_urls_from_node_list(children, urls);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_all_urls_empty() {
        let bookmarks = ChromeBookmarks {
            roots: ChromeRoots {
                bookmark_bar: ChromeFolder { children: vec![] },
                other_bookmarks: ChromeFolder { children: vec![] },
                synced: ChromeFolder { children: vec![] },
            },
        };
        let urls = extract_all_urls(&bookmarks);
        assert!(urls.is_empty());
    }

    #[test]
    fn test_extract_all_urls_nested() {
        use serde_json::json;
        let json_data = json!({
            "roots": {
                "bookmark_bar": {
                    "children": [
                        {
                            "type": "url",
                            "name": "Example",
                            "url": "https://example.com"
                        },
                        {
                            "type": "folder",
                            "name": "SubFolder",
                            "children": [
                                {
                                    "type": "url",
                                    "name": "Nested",
                                    "url": "https://nested.com"
                                }
                            ]
                        }
                    ]
                },
                "other_bookmarks": { "children": [] },
                "synced": { "children": [] }
            }
        });
        let bookmarks: ChromeBookmarks = serde_json::from_value(json_data).unwrap();
        let urls = extract_all_urls(&bookmarks);
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0].0, "Example");
        assert_eq!(urls[1].0, "Nested");
    }
}

use std::collections::{HashMap, HashSet};

use crate::{HistoryEntry, ScanItem};

/// 按 URL 聚合历史记录，保留每个 URL 最新一次扫描结果
pub fn latest_scan_by_url(entries: &[HistoryEntry]) -> HashMap<String, ScanItem> {
    let mut latest: HashMap<String, (ScanItem, u64)> = HashMap::new();
    for entry in entries {
        // 只处理扫描类型的历史记录
        if entry.entry_type != "scan" {
            continue;
        }
        if let Some(ref items) = entry.items {
            for item in items {
                latest
                    .entry(item.url.clone())
                    .and_modify(|existing| {
                        if existing.1 < entry.timestamp {
                            *existing = (item.clone(), entry.timestamp);
                        }
                    })
                    .or_insert_with(|| (item.clone(), entry.timestamp));
            }
        }
    }
    latest.into_iter().map(|(url, (item, _))| (url, item)).collect()
}

/// 最新结果为有效（非死链）的 URL 集合，用于「跳过已检测」
pub fn urls_with_latest_alive(entries: &[HistoryEntry]) -> HashSet<String> {
    latest_scan_by_url(entries)
        .into_iter()
        .filter(|(_, item)| !item.is_dead)
        .map(|(url, _)| url)
        .collect()
}

/// 根据 skip_scanned 过滤待扫描书签，返回 (待扫列表, 跳过的有效链接数)
pub fn filter_bookmarks_for_scan(
    all_urls: Vec<(String, String)>,
    entries: &[HistoryEntry],
    skip_scanned: bool,
    count: usize,
) -> Result<(Vec<(String, String)>, usize), String> {
    if !skip_scanned {
        return Ok((all_urls.into_iter().take(count).collect(), 0));
    }

    let skip_alive = urls_with_latest_alive(entries);
    let total_all = all_urls.len();
    let skipped = all_urls
        .iter()
        .filter(|(_, url)| skip_alive.contains(url))
        .count();
    let urls: Vec<_> = all_urls
        .into_iter()
        .filter(|(_, url)| !skip_alive.contains(url))
        .take(count)
        .collect();

    if urls.is_empty() {
        return Err(format!(
            "所有 {} 个书签均已检测且均为有效，无需重复扫描",
            total_all
        ));
    }

    Ok((urls, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(url: &str, dead: bool) -> ScanItem {
        ScanItem {
            name: url.into(),
            url: url.into(),
            status: String::new(),
            is_dead: dead,
            status_code: None,
        }
    }

    fn entry(ts: u64, items: Vec<ScanItem>) -> HistoryEntry {
        HistoryEntry {
            id: ts,
            timestamp: ts,
            entry_type: "scan".to_string(),
            total: Some(items.len()),
            checked: Some(items.len()),
            dead_count: Some(items.iter().filter(|i| i.is_dead).count()),
            items: Some(items),
            elapsed_secs: Some(0),
            deleted_count: None,
            deleted_items: None,
            deletion_errors: None,
        }
    }

    #[test]
    fn latest_scan_by_url_uses_newest_timestamp() {
        let entries = vec![
            entry(1, vec![item("https://a.com", true)]),
            entry(2, vec![item("https://a.com", false)]),
        ];
        let latest = latest_scan_by_url(&entries);
        assert!(!latest.get("https://a.com").unwrap().is_dead);
    }

    #[test]
    fn urls_with_latest_alive_only_includes_alive() {
        let entries = vec![
            entry(1, vec![item("https://dead.com", true)]),
            entry(2, vec![item("https://ok.com", false)]),
        ];
        let alive = urls_with_latest_alive(&entries);
        assert!(alive.contains("https://ok.com"));
        assert!(!alive.contains("https://dead.com"));
    }

    #[test]
    fn filter_skips_only_alive_urls() {
        let all = vec![
            ("ok".into(), "https://ok.com".into()),
            ("dead".into(), "https://dead.com".into()),
            ("new".into(), "https://new.com".into()),
        ];
        let entries = vec![
            entry(1, vec![item("https://dead.com", true)]),
            entry(2, vec![item("https://ok.com", false)]),
        ];
        let (urls, skipped) = filter_bookmarks_for_scan(all, &entries, true, 10).unwrap();
        let scanned: HashSet<_> = urls.iter().map(|(_, u)| u.as_str()).collect();
        assert!(scanned.contains("https://dead.com"));
        assert!(scanned.contains("https://new.com"));
        assert!(!scanned.contains("https://ok.com"));
        assert_eq!(skipped, 1);
    }

    #[test]
    fn filter_empty_when_all_alive() {
        let all = vec![("a".into(), "https://ok.com".into())];
        let entries = vec![entry(1, vec![item("https://ok.com", false)])];
        let err = filter_bookmarks_for_scan(all, &entries, true, 10).unwrap_err();
        assert!(err.contains("均为有效"));
    }
}

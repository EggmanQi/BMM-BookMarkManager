// Tauri 桌面应用入口
// 使用 lib.rs 中的 run 函数启动应用

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mark_marker_mm_desktop::run();
}

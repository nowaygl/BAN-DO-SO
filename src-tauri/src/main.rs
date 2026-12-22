// An cua so Command Prompt khi chay ban phat hanh tren Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("Loi khi khoi chay ung dung Yeu Do & Sa Ban So Pro");
}

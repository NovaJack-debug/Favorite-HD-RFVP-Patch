//! Windows diagnostics shared by the Favorite HD desktop builds.

pub fn log_player_error(message: &str) -> bool {
    use std::io::Write;
    let Some(path) = std::env::var_os("FAVORITE_HD_LOG") else { return false };
    std::fs::OpenOptions::new().append(true).open(path)
        .and_then(|mut file| writeln!(file, "[RFVP] {message}")).is_ok()
}

pub fn show_startup_error(error: &anyhow::Error) {
    // The HD launcher watches the process and reports its exit code and log location.
    if log_player_error(&format!("{error:#}")) {
        return;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: isize, message: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    let message: Vec<u16> = format!("播放器启动失败。请通过 Favorite-HD.exe 启动并检查脚本和资源包。\n\n{error:#}")
        .encode_utf16().chain([0]).collect();
    let caption: Vec<u16> = "Favorite HD RFVP Patch".encode_utf16().chain([0]).collect();
    unsafe { MessageBoxW(0, message.as_ptr(), caption.as_ptr(), 0x10) };
}

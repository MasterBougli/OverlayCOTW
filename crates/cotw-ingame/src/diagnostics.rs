pub(super) fn log(message: &str) {
    write_log(&cotw_platform::app_data().join("ingame.log"), message);
}
pub(super) fn write_log(path: &std::path::Path, message: &str) {
    use std::io::Write;
    let Some(dir) = path.parent() else { return };
    if std::fs::create_dir_all(dir).is_ok()
        && let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
    {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |t| t.as_secs());
        let _ = writeln!(file, "[{timestamp}][{}] {message}", std::process::id());
    }
}

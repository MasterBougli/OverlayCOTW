//! Native platform operations. The ingame module loads our renderer into the validated game.
pub mod ingame;
use std::path::{Path, PathBuf};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HWND, MAX_PATH},
        System::{
            Com::CoTaskMemFree,
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW},
        },
        UI::{
            Shell::{FOLDERID_Documents, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
            WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
        },
    },
    core::{PCWSTR, w},
};
pub const APP_ID: u32 = 518790;
pub fn documents() -> PathBuf {
    // SAFETY: Known Folder API returns an owned UTF-16 allocation, freed exactly once.
    unsafe {
        if let Ok(p) = SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None) {
            let path = p.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(p.0.cast()));
            if let Some(path) = path {
                return path;
            }
        }
    }
    PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Documents")
}
pub fn profiles() -> Vec<PathBuf> {
    let mut docs = vec![documents()];
    for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(p) = std::env::var_os(var) {
            docs.push(PathBuf::from(p).join("Documents"));
        }
    }
    let mut out = Vec::new();
    for d in docs {
        if let Ok(entries) = std::fs::read_dir(d.join("Avalanche Studios/COTW/Saves")) {
            for e in entries.flatten() {
                if e.path().is_dir() && !out.contains(&e.path()) {
                    out.push(e.path());
                }
            }
        }
    }
    out.sort();
    out
}
pub fn population_files(dir: &Path) -> Vec<(u32, PathBuf)> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let n = e.file_name();
            let n = n.to_string_lossy();
            if let Some(id) = n
                .strip_prefix("animal_population_")
                .and_then(|s| s.parse::<u32>().ok())
                && e.path().is_file()
            {
                out.push((id, e.path()));
            }
        }
    }
    out.sort_by_key(|p| p.0);
    out
}
pub fn app_data() -> PathBuf {
    PathBuf::from(
        std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| std::env::temp_dir().into_os_string()),
    )
    .join("COTW-Rare-Hunter")
}
pub fn steam_root() -> Option<PathBuf> {
    let mut b = [0u16; MAX_PATH as usize];
    let mut len = (b.len() * 2) as u32;
    // SAFETY: RegGetValueW receives the exact capacity of a stack-allocated UTF-16 buffer.
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Valve\\Steam"),
            w!("SteamPath"),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr().cast()),
            Some(&mut len),
        )
        .is_ok()
        {
            return Some(PathBuf::from(String::from_utf16_lossy(
                &b[..b.iter().position(|v| *v == 0).unwrap_or(b.len())],
            )));
        }
    }
    std::env::var_os("ProgramFiles(x86)")
        .map(|p| PathBuf::from(p).join("Steam"))
        .filter(|p| p.exists())
}
// Valve KeyValues tokenizer. Escaped quotes/backslashes and line comments are supported.
pub fn tokens(text: &str) -> Vec<String> {
    let mut chars = text.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        if c == '/' && chars.peek() == Some(&'/') {
            for c in chars.by_ref() {
                if c == '\n' {
                    break;
                }
            }
        } else if c == '"' {
            let mut s = String::new();
            while let Some(c) = chars.next() {
                if c == '"' {
                    break;
                }
                if c == '\\' {
                    if let Some(n) = chars.next() {
                        s.push(n);
                    }
                } else {
                    s.push(c);
                }
            }
            out.push(s);
        } else if c == '{' || c == '}' {
            out.push(c.to_string());
        }
    }
    out
}
pub fn game_install() -> Option<PathBuf> {
    let root = steam_root()?;
    let mut libs = vec![root.clone()];
    if let Ok(t) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
        let ts = tokens(&t);
        for pair in ts.windows(2) {
            if pair[0] == "path" {
                libs.push(PathBuf::from(&pair[1]));
            }
        }
    }
    for lib in libs {
        if let Ok(t) = std::fs::read_to_string(lib.join("steamapps/appmanifest_518790.acf")) {
            let ts = tokens(&t);
            if let Some(pair) = ts.windows(2).find(|p| p[0] == "installdir") {
                let p = lib.join("steamapps/common").join(&pair[1]);
                if p.join("theHunterCotW_F.exe").is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}
pub fn game_pid() -> Option<u32> {
    // SAFETY: snapshot is closed on every return path; entry size initialized per Win32 contract.
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut e = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(h, &mut e).is_ok();
        let mut pid = None;
        while ok {
            let end = e
                .szExeFile
                .iter()
                .position(|v| *v == 0)
                .unwrap_or(e.szExeFile.len());
            let name = String::from_utf16_lossy(&e.szExeFile[..end]);
            if name.eq_ignore_ascii_case("theHunterCotW_F.exe") {
                pid = Some(e.th32ProcessID);
                break;
            }
            ok = Process32NextW(h, &mut e).is_ok();
        }
        let _ = CloseHandle(h);
        pid
    }
}
pub fn game_foreground() -> bool {
    let Some(pid) = game_pid() else { return false };
    // SAFETY: GetForegroundWindow returns a borrowed HWND; output points to a valid u32.
    unsafe {
        let mut front = 0;
        let hwnd: HWND = GetForegroundWindow();
        GetWindowThreadProcessId(hwnd, Some(&mut front));
        front == pid
    }
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
pub fn pcw(s: &[u16]) -> PCWSTR {
    PCWSTR(s.as_ptr())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valve_paths() {
        let t = tokens(
            r#""path" "D:\\SteamLibrary" // comment
"apps" { "518790" "1" }"#,
        );
        assert_eq!(t[1], r"D:\SteamLibrary");
        assert!(t.contains(&"518790".into()));
    }
}

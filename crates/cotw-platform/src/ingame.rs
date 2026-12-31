//! Loads only our companion DLL into the installed, supported COTW executable.
use sha2::{Digest, Sha256};
use std::{ffi::c_void, path::Path};
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HMODULE, MAX_PATH, WAIT_OBJECT_0},
        System::{
            Diagnostics::{Debug::WriteProcessMemory, ToolHelp::*},
            LibraryLoader::{
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
                GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
                GetModuleHandleExW, GetModuleHandleW, GetProcAddress,
            },
            Memory::{
                MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx,
            },
            Threading::{
                CreateRemoteThread, OpenProcess, PROCESS_CREATE_THREAD, PROCESS_QUERY_INFORMATION,
                PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE, WaitForSingleObject,
            },
        },
    },
    core::{PCWSTR, s, w},
};

const SUPPORTED_GAME_SHA256: &str =
    "9e8fddaf4bfdf3a11b3f139142b67539f3ba76f4747de2cd1f89755fdbad882f";

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: this wrapper exclusively owns this valid snapshot/process/thread handle.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
struct RemoteBuffer {
    process: HANDLE,
    address: *mut c_void,
    release: bool,
}
impl Drop for RemoteBuffer {
    fn drop(&mut self) {
        if self.release {
            // SAFETY: the remote loader has finished or never started; allocation belongs to us.
            unsafe {
                let _ = VirtualFreeEx(self.process, self.address, 0, MEM_RELEASE);
            }
        }
    }
}

fn modules(pid: u32) -> Result<Vec<MODULEENTRY32W>, String> {
    // SAFETY: entry size is initialized, API writes only to the stack-owned entry; snapshot is owned.
    unsafe {
        let snapshot = Handle(
            CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)
                .map_err(|e| e.to_string())?,
        );
        let mut entry = MODULEENTRY32W {
            dwSize: std::mem::size_of::<MODULEENTRY32W>() as u32,
            ..Default::default()
        };
        Module32FirstW(snapshot.0, &mut entry).map_err(|e| e.to_string())?;
        let mut out = vec![entry];
        while Module32NextW(snapshot.0, &mut entry).is_ok() {
            out.push(entry);
        }
        Ok(out)
    }
}
fn utf16(value: &[u16]) -> String {
    String::from_utf16_lossy(&value[..value.iter().position(|v| *v == 0).unwrap_or(value.len())])
}
fn dll_path_bytes(path: &Path) -> Result<Vec<u16>, String> {
    use std::os::windows::ffi::OsStrExt;
    let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
    if wide.is_empty() || wide.len() >= 32767 || wide.contains(&0) {
        return Err("Chemin de DLL invalide".into());
    }
    wide.push(0);
    Ok(wide)
}

/// Attach the DLL beside our launcher to the supported local game build.
/// No alternate process name or arbitrary target PID is accepted.
pub fn attach_game(dll: &Path) -> Result<(), String> {
    if !cfg!(target_arch = "x86_64") {
        return Err("Le mode en jeu nécessite Windows x64".into());
    }
    let dll = dll.canonicalize().map_err(|_| "cotw_ingame.dll introuvable à côté de l’exécutable. Recompilez ou réinstallez le dossier complet.")?;
    let pid = crate::game_pid().ok_or(
        "Lancez COTW en solo, puis relancez COTW Rare Hunter. Aucun menu séparé ne sera ouvert.",
    )?;
    let entries = modules(pid)?;
    let game = entries
        .iter()
        .find(|m| utf16(&m.szModule).eq_ignore_ascii_case("theHunterCotW_F.exe"))
        .ok_or("Exécutable COTW non identifié")?;
    let game_path = std::path::PathBuf::from(utf16(&game.szExePath));
    let install = crate::game_install().ok_or("Installation Steam de COTW introuvable")?;
    if game_path.canonicalize().map_err(|e| e.to_string())?
        != install
            .join("theHunterCotW_F.exe")
            .canonicalize()
            .map_err(|e| e.to_string())?
    {
        return Err("Le processus COTW ne correspond pas à l’installation Steam détectée".into());
    }
    let digest = format!(
        "{:x}",
        Sha256::digest(std::fs::read(&game_path).map_err(|e| e.to_string())?)
    );
    if digest != SUPPORTED_GAME_SHA256 {
        return Err("Ce build de COTW n’a pas encore été validé pour le module intégré (build pris en charge : 27286122).".into());
    }
    if entries
        .iter()
        .any(|m| utf16(&m.szModule).eq_ignore_ascii_case("cotw_ingame.dll"))
    {
        return Err("Rare Hunter est déjà chargé dans le jeu. Appuyez sur Inser pour afficher son menu, ou sur Fin pour le décharger.".into());
    }
    let path = dll_path_bytes(&dll)?;
    // SAFETY: only the validated COTW PID is opened. We write the exact length of our own
    // NUL-terminated DLL path; no game data is read or patched here. All owned handles and
    // allocations are released after the remote loader has completed.
    unsafe {
        let process = Handle(
            OpenProcess(
                PROCESS_CREATE_THREAD
                    | PROCESS_QUERY_INFORMATION
                    | PROCESS_VM_OPERATION
                    | PROCESS_VM_READ
                    | PROCESS_VM_WRITE,
                false,
                pid,
            )
            .map_err(|e| format!("Ouverture du jeu : {e}"))?,
        );
        let loader = GetProcAddress(
            GetModuleHandleW(w!("kernel32.dll")).map_err(|e| e.to_string())?,
            s!("LoadLibraryW"),
        )
        .ok_or("LoadLibraryW introuvable")?;
        // Resolve the actual owner of the exported address, including forwarded exports.
        let mut owner = HMODULE::default();
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(loader as *const u16),
            &mut owner,
        )
        .map_err(|e| e.to_string())?;
        let mut owner_path = [0u16; MAX_PATH as usize];
        let n = GetModuleFileNameW(owner, &mut owner_path) as usize;
        if n == 0 || n >= owner_path.len() {
            return Err("Module système du chargeur non identifié".into());
        }
        let owner_name = Path::new(&utf16(&owner_path))
            .file_name()
            .ok_or("Nom du module système absent")?
            .to_string_lossy()
            .into_owned();
        let remote_owner = entries
            .iter()
            .find(|m| utf16(&m.szModule).eq_ignore_ascii_case(&owner_name))
            .ok_or("Module système du chargeur absent du jeu")?;
        let rva = (loader as usize)
            .checked_sub(owner.0 as usize)
            .ok_or("Adresse de chargeur incohérente")?;
        if rva >= remote_owner.modBaseSize as usize {
            return Err("Adresse du chargeur hors module".into());
        }
        let remote_loader = remote_owner.modBaseAddr as usize + rva;
        let bytes = path.len() * std::mem::size_of::<u16>();
        let address = VirtualAllocEx(
            process.0,
            None,
            bytes,
            MEM_RESERVE | MEM_COMMIT,
            PAGE_READWRITE,
        );
        if address.is_null() {
            return Err(windows::core::Error::from_win32().to_string());
        }
        let mut buffer = RemoteBuffer {
            process: process.0,
            address,
            release: true,
        };
        let mut written = 0;
        WriteProcessMemory(
            process.0,
            address,
            path.as_ptr().cast(),
            bytes,
            Some(&mut written),
        )
        .map_err(|e| e.to_string())?;
        if written != bytes {
            return Err("Chemin de DLL transféré partiellement".into());
        }
        let start = std::mem::transmute::<usize, unsafe extern "system" fn(*mut c_void) -> u32>(
            remote_loader,
        );
        let thread = Handle(
            CreateRemoteThread(process.0, None, 0, Some(start), Some(address), 0, None)
                .map_err(|e| e.to_string())?,
        );
        if WaitForSingleObject(thread.0, 20_000) != WAIT_OBJECT_0 {
            // The thread may still be reading its argument. Preserve it until process exit.
            buffer.release = false;
            return Err("Chargement encore en cours après 20 s ; ne relancez pas l’injection. Consultez le journal ou redémarrez le jeu.".into());
        }
        let loaded = modules(pid)?
            .iter()
            .any(|m| utf16(&m.szModule).eq_ignore_ascii_case("cotw_ingame.dll"));
        if !loaded {
            return Err("Windows n’a pas chargé cotw_ingame.dll. Vérifiez le dossier portable et les dépendances Visual C++.".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loader_path_is_exactly_terminated_and_preserves_unicode() {
        let value = dll_path_bytes(Path::new(r"C:\dossier été\cotw_ingame.dll")).expect("path");
        assert_eq!(value.last(), Some(&0));
        assert_eq!(value.iter().filter(|v| **v == 0).count(), 1);
        assert_eq!(utf16(&value), r"C:\dossier été\cotw_ingame.dll");
        assert!(dll_path_bytes(Path::new("")).is_err());
    }
}

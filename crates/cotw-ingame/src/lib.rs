//! Direct3D 11 frontend, rendered in the game's swap chain.
#[cfg(not(test))]
mod controls;
mod display;
mod focus;
mod live;
mod records;
mod service;

mod counters;
mod diagnostics;
mod icons;
mod labels;
mod menu;
mod render;
mod target;
use cotw_rarity::Filter;
use cotw_runtime::config::Config;
use diagnostics::{log, write_log};
use hudhook::{
    ImguiRenderLoop, MessageFilter, RenderContext,
    imgui::{self, Key},
};
use labels::short_label;
use service::{Service, Snapshot};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static FRAMES: AtomicU64 = AtomicU64::new(0);
static UNLOAD_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Request graceful cleanup on the next rendered frame; used by the local test host.
#[unsafe(no_mangle)]
pub extern "system" fn CotwIngameRequestUnload() {
    UNLOAD_REQUESTED.store(true, Ordering::SeqCst);
}

/// Diagnostic counter used by the Direct3D test host to confirm actual rendered frames.
#[unsafe(no_mangle)]
pub extern "system" fn CotwIngameFrameCount() -> u64 {
    FRAMES.load(Ordering::Relaxed)
}

struct GameHud {
    focus: focus::Guard,
    records: Option<records::Menu>,
    species_menu: bool,
    config: Config,
    service: Option<Service>,
    snapshot: Snapshot,
    config_warning: Option<String>,
    menu_open: bool,
    ejecting: bool,
}
impl GameHud {
    #[cfg(not(test))]
    fn new() -> Self {
        let path = cotw_platform::app_data().join("config.json");
        let (mut config, writable, warning) = match cotw_runtime::config::load(&path) {
            Ok(config) => (config, true, None),
            Err(error) => (Config::default(), false, Some(error)),
        };
        config.overlay.size = config.overlay.size.clamp(48, 220);
        config.overlay.spacing = config.overlay.spacing.min(100);
        let service = Some(Service::start(config.clone(), writable, path));
        Self {
            focus: Default::default(),
            records: None,
            species_menu: false,
            config,
            service,
            snapshot: Snapshot::default(),
            config_warning: warning,
            menu_open: true,
            ejecting: false,
        }
    }
}
#[cfg(not(test))]
unsafe extern "system" fn bootstrap(module: *mut std::ffi::c_void) -> u32 {
    let result = std::panic::catch_unwind(|| {
        log(concat!(
            "Chargement du module en jeu v",
            env!("CARGO_PKG_VERSION")
        ));
        let builder = hudhook::Hudhook::builder()
            .with::<hudhook::hooks::dx11::ImguiDx11Hooks>(GameHud::new());
        let builder = if live::Reader::open().is_ok() {
            builder.with::<controls::GameControls>(controls::MenuInput)
        } else {
            builder
        };
        builder
            .with_hmodule(hudhook::windows::Win32::Foundation::HINSTANCE(module))
            .build()
            .apply()
    });
    match result {
        Ok(Ok(())) => log("Intercepteurs Direct3D 11 installés."),
        Ok(Err(error)) => log(&format!("Initialisation refusée : {error:?}")),
        Err(_) => log("Initialisation interrompue ; redémarrer le jeu avant de réessayer."),
    }
    0
}

/// Minimal loader entry; all Rust services and graphics initialization run on another thread.
///
/// # Safety
/// Only the Windows loader may call this entry with a valid module handle and reason code.
#[cfg(not(test))]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    module: hudhook::windows::Win32::Foundation::HINSTANCE,
    reason: u32,
    _reserved: *mut std::ffi::c_void,
) -> hudhook::windows::core::BOOL {
    use hudhook::windows::{
        Win32::{
            Foundation::CloseHandle,
            System::{
                SystemServices::DLL_PROCESS_ATTACH,
                Threading::{CreateThread, THREAD_CREATION_FLAGS},
            },
        },
        core::BOOL,
    };
    if reason == DLL_PROCESS_ATTACH {
        // SAFETY: bootstrap has the Win32 thread signature and receives our borrowed DLL handle.
        // No waiting, file access or graphics initialization occurs under the loader lock.
        unsafe {
            return match CreateThread(
                None,
                0,
                Some(bootstrap),
                Some(module.0),
                THREAD_CREATION_FLAGS(0),
                None,
            ) {
                Ok(thread) => {
                    let _ = CloseHandle(thread);
                    BOOL(1)
                }
                Err(_) => BOOL(0),
            };
        }
    }
    BOOL(1)
}

#[cfg(test)]
mod tests;

//! Only the validated COTW host. Discard gameplay input while ImGui owns the menu.
//! No device acquisition or input recording. Window messages continue to ImGui.
use super::focus::BLOCKED;
use hudhook::{Hooks, ImguiRenderLoop, mh::MhHook};
use std::{
    ffi::c_void,
    sync::atomic::{AtomicPtr, Ordering},
};
use windows::{
    Win32::{
        Devices::HumanInterfaceDevice::*,
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress},
        UI::Input::XboxController::XINPUT_STATE,
    },
    core::{HRESULT, Interface, s},
};
type Ptr = *mut c_void;
type DeviceState = unsafe extern "system" fn(Ptr, u32, Ptr) -> HRESULT;
type DeviceData =
    unsafe extern "system" fn(Ptr, u32, *mut DIDEVICEOBJECTDATA, *mut u32, u32) -> HRESULT;
type PadState = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;
static STATE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static DATA: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static PAD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
pub struct MenuInput;
impl ImguiRenderLoop for MenuInput {
    fn render(&mut self, _: &mut hudhook::imgui::Ui) {}
}
pub struct GameControls(Vec<MhHook>);
impl GameControls {
    fn register(&mut self, method: Ptr, replacement: Ptr, original: &AtomicPtr<c_void>) {
        // SAFETY: the functions below are paired with the corresponding Windows ABI.
        // hudhook enables all callbacks only after publishing the trampolines.
        match unsafe { MhHook::new(method, replacement) } {
            Ok(hook) => {
                original.store(hook.trampoline(), Ordering::Release);
                self.0.push(hook);
            }
            Err(e) => crate::log(&format!("Contrôle du menu indisponible · {e:?}")),
        }
    }
    fn devices(&mut self) -> windows::core::Result<()> {
        // SAFETY: use an unacquired DirectInput device solely to get the standard
        // COM methods. The Windows bindings own and release both interfaces.
        unsafe {
            let mut raw = std::ptr::null_mut();
            DirectInput8Create(
                GetModuleHandleW(None)?,
                DIRECTINPUT_VERSION,
                &IDirectInput8W::IID,
                &mut raw,
                None,
            )?;
            let di = IDirectInput8W::from_raw(raw);
            let mut device = None;
            di.CreateDevice(&GUID_SysMouse, &mut device, None)?;
            if let Some(mouse) = device {
                self.register(mouse.vtable().GetDeviceState as Ptr, state as Ptr, &STATE);
                self.register(mouse.vtable().GetDeviceData as Ptr, data as Ptr, &DATA);
            }
            if let Ok(module) = GetModuleHandleW(windows::core::w!("xinput9_1_0.dll"))
                && let Some(query) = GetProcAddress(module, s!("XInputGetState"))
            {
                self.register(query as Ptr, pad as Ptr, &PAD);
            }
        }
        Ok(())
    }
}
impl Hooks for GameControls {
    fn from_render_loop<T: ImguiRenderLoop + Send + Sync + 'static>(_: T) -> Box<Self> {
        let mut controls = Self(Vec::new());
        if let Err(e) = controls.devices() {
            crate::log(&format!("Commandes du menu · {e}"));
        }
        crate::log(&format!(
            "Contrôles du menu · {} interfaces prêtes",
            controls.0.len()
        ));
        Box::new(controls)
    }
    fn hooks(&self) -> &[MhHook] {
        &self.0
    }
    unsafe fn unhook(&mut self) {
        BLOCKED.store(false, Ordering::Release);
    }
}
// Always let the device drain relative motion and events. Suppress only the
// returned gameplay state; never inspect keys, mouse deltas or button contents.
unsafe extern "system" fn state(device: Ptr, size: u32, out: Ptr) -> HRESULT {
    // SAFETY: DirectInput guarantees a writable buffer of size bytes on success.
    unsafe {
        let get: DeviceState = std::mem::transmute(STATE.load(Ordering::Acquire));
        let result = get(device, size, out);
        if result.is_ok()
            && !out.is_null()
            && matches!(size, 16 | 20 | 256)
            && BLOCKED.load(Ordering::Acquire)
        {
            std::ptr::write_bytes(out.cast::<u8>(), 0, size as usize);
        }
        result
    }
}
unsafe extern "system" fn data(
    device: Ptr,
    size: u32,
    out: *mut DIDEVICEOBJECTDATA,
    count: *mut u32,
    flags: u32,
) -> HRESULT {
    // SAFETY: the caller supplies the event count in/out parameter.
    unsafe {
        let get: DeviceData = std::mem::transmute(DATA.load(Ordering::Acquire));
        let result = get(device, size, out, count, flags);
        if result.is_ok() && !count.is_null() && BLOCKED.load(Ordering::Acquire) {
            *count = 0;
        }
        result
    }
}
unsafe extern "system" fn pad(index: u32, out: *mut XINPUT_STATE) -> u32 {
    // SAFETY: XInputGetState returns a complete state on ERROR_SUCCESS.
    unsafe {
        let get: PadState = std::mem::transmute(PAD.load(Ordering::Acquire));
        let result = get(index, out);
        if result == 0 && !out.is_null() && BLOCKED.load(Ordering::Acquire) {
            (*out).Gamepad = Default::default();
        }
        result
    }
}

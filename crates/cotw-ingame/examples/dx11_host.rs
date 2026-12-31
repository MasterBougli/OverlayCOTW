//! Loads the real DLL in a local Direct3D 11 host and verifies GPU output,
//! swap-chain resizing and graceful unload, without starting COTW.
use hudhook::windows::{
    Win32::{
        Foundation::{HMODULE, HWND, LPARAM, LRESULT, WPARAM},
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0},
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
        System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW},
        UI::WindowsAndMessaging::*,
    },
    core::{PCWSTR, s, w},
};
use std::{
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    time::{Duration, Instant},
};

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: this test host forwards the unchanged Win32 message.
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;
    let dll = exe
        .parent()
        .and_then(|p| p.parent())
        .ok_or("target folder missing")?
        .join("cotw_ingame.dll")
        .canonicalize()?;
    let capture = std::env::args_os().nth(1).map(PathBuf::from);
    let wide: Vec<_> = dll.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: all native resources belong to this short-lived test host. Output pointers
    // reference live initialized Rust values. The DLL owns its one loader reference until eject.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = w!("COTWIngameDX11TestHost");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: class,
            ..Default::default()
        });
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!("Rare Hunter — Direct3D 11 integration test"),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            1280,
            800,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        let mut device = None;
        let mut context = None;
        let mut swap_chain = None;
        D3D11CreateDeviceAndSwapChain(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            Some(&[D3D_FEATURE_LEVEL_11_0]),
            D3D11_SDK_VERSION,
            Some(&DXGI_SWAP_CHAIN_DESC {
                BufferDesc: DXGI_MODE_DESC {
                    Width: 1280,
                    Height: 800,
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    ..Default::default()
                },
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 1,
                OutputWindow: hwnd,
                Windowed: true.into(),
                SwapEffect: DXGI_SWAP_EFFECT_SEQUENTIAL,
                ..Default::default()
            }),
            Some(&mut swap_chain),
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let device = device.ok_or("device missing")?;
        let context = context.ok_or("context missing")?;
        let swap_chain = swap_chain.ok_or("swap chain missing")?;
        let module = LoadLibraryW(PCWSTR(wide.as_ptr()))?;
        let address = GetProcAddress(module, s!("CotwIngameFrameCount"))
            .ok_or("frame counter export missing")?;
        let frames: unsafe extern "system" fn() -> u64 = std::mem::transmute(address);
        let address =
            GetProcAddress(module, s!("CotwIngameRequestUnload")).ok_or("unload export missing")?;
        let unload: unsafe extern "system" fn() = std::mem::transmute(address);
        let deadline = Instant::now() + Duration::from_secs(30);
        while frames() < 6 && Instant::now() < deadline {
            render(&device, &context, &swap_chain)?;
            pump();
            std::thread::sleep(Duration::from_millis(16));
        }
        if frames() < 6 {
            return Err("DLL loaded but no in-game frames were rendered".into());
        }
        let image = read_back(&device, &context, &swap_chain)?;
        let changed = image
            .enumerate_pixels()
            .filter(|(x, y, p)| {
                *x > 16 && *y > 100 && *y < 650 && (p[0] > 20 || p[1] > 30 || p[2] > 45)
            })
            .count();
        if changed < 2000 {
            return Err(format!("menu not observed in GPU back buffer: {changed} pixels").into());
        }
        println!(
            "PASS: menu rendered in host swap chain ({changed} UI pixels; {} frames)",
            frames()
        );
        if let Some(path) = &capture {
            image.save(path)?;
        }
        if std::env::args_os().any(|arg| arg == "--keys") {
            // Only dispatch to this test host's window. No system-wide input.
            let press = |key: usize| -> Result<usize, Box<dyn std::error::Error>> {
                for msg in [WM_KEYDOWN, WM_KEYUP] {
                    SendMessageW(hwnd, msg, Some(WPARAM(key)), Some(LPARAM(1)));
                    for _ in 0..3 {
                        pump();
                        render(&device, &context, &swap_chain)?;
                        std::thread::sleep(Duration::from_millis(16));
                    }
                }
                Ok(read_back(&device, &context, &swap_chain)?
                    .pixels()
                    .filter(|p| p[0] > 80 || p[1] > 80 || p[2] > 80)
                    .count())
            };
            let closed = press(0x2d)?;
            if let Some(path) = &capture {
                read_back(&device, &context, &swap_chain)?.save(path.with_extension("hud.png"))?;
            }
            let toggled = press(0x77)?;
            let restored = press(0x77)?;
            let reopened = press(0x2d)?;
            println!(
                "Keyboard GPU pixels: closed={closed} F8={toggled} restored={restored} reopened={reopened}"
            );
            if closed.abs_diff(toggled) < 50
                || closed.abs_diff(restored) > 20
                || reopened < restored + 1000
            {
                return Err("Insert/F8 did not change GPU output as expected".into());
            }
            println!("PASS: Insert and F8 changed the rendered menu and counters");
            let records = press(0x79)?;
            if let Some(path) = &capture {
                read_back(&device, &context, &swap_chain)?
                    .save(path.with_extension("records.png"))?;
            }
            if records.abs_diff(reopened) < 100 || press(0x79)?.abs_diff(reopened) > 100 {
                return Err("F10 records navigation failed".into());
            }
            println!("PASS: F10 opened records and returned to main menu");
        }
        context.OMSetRenderTargets(None, None);
        context.ClearState();
        context.Flush();
        swap_chain.ResizeBuffers(1, 1024, 720, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
        let before = frames();
        for _ in 0..8 {
            render(&device, &context, &swap_chain)?;
            pump();
        }
        if frames() <= before {
            return Err("rendering stopped after ResizeBuffers".into());
        }
        println!("PASS: rendering continued after ResizeBuffers (1024x720)");
        unload();
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            render(&device, &context, &swap_chain)?;
            pump();
            if GetModuleHandleW(w!("cotw_ingame.dll")).is_err() {
                break;
            }
            if Instant::now() >= deadline {
                return Err("DLL did not unload cleanly".into());
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        println!("PASS: hooks removed and DLL unloaded; host rendering continues");
        DestroyWindow(hwnd)?;
    }
    Ok(())
}
unsafe fn render(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    swap_chain: &IDXGISwapChain,
) -> hudhook::windows::core::Result<()> {
    // SAFETY: COM objects belong to this host, view references are released before resize.
    unsafe {
        let buffer: ID3D11Texture2D = swap_chain.GetBuffer(0)?;
        let mut view = None;
        device.CreateRenderTargetView(&buffer, None, Some(&mut view))?;
        if let Some(view) = &view {
            context.ClearRenderTargetView(view, &[0.02, 0.07, 0.12, 1.]);
        }
        swap_chain.Present(0, DXGI_PRESENT(0)).ok()?;
    }
    Ok(())
}
unsafe fn pump() {
    // SAFETY: PeekMessage initializes the message only when it returns true.
    unsafe {
        let mut message = MSG::default();
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
unsafe fn read_back(
    device: &ID3D11Device,
    context: &ID3D11DeviceContext,
    swap_chain: &IDXGISwapChain,
) -> Result<image::RgbaImage, Box<dyn std::error::Error>> {
    // SAFETY: staging texture matches the back buffer exactly. The mapped row pitch bounds
    // each copied row and the resource is unmapped before returning the owned image.
    unsafe {
        let buffer: ID3D11Texture2D = swap_chain.GetBuffer(0)?;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        buffer.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        desc.MiscFlags = 0;
        let mut staging = None;
        device.CreateTexture2D(&desc, None, Some(&mut staging))?;
        let staging = staging.ok_or("staging texture missing")?;
        context.CopyResource(&staging, &buffer);
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        let mut image = image::RgbaImage::new(desc.Width, desc.Height);
        for y in 0..desc.Height as usize {
            let source = std::slice::from_raw_parts(
                (mapped.pData as *const u8).add(y * mapped.RowPitch as usize),
                desc.Width as usize * 4,
            );
            let start = y * desc.Width as usize * 4;
            image.as_mut()[start..start + source.len()].copy_from_slice(source);
        }
        context.Unmap(&staging, 0);
        Ok(image)
    }
}

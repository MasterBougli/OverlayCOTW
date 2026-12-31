#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod config;
mod history;
mod worker;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.get(1).is_some_and(|s| s == "--scan") {
        let path = std::path::PathBuf::from(args.get(2).ok_or("Usage : --scan <dossier profil>")?);
        for (id, file) in cotw_platform::population_files(&path) {
            match cotw_parser::read(&file, id) {
                Ok(p) => println!(
                    "{} : {} animaux ; {} GO directs ; {} GO potentiels ; SAVE {:08X} ; {} ; SHA256 {}",
                    cotw_core::reserve_name(id),
                    p.animals.len(),
                    p.animals
                        .iter()
                        .filter(|a| a.great_one == Some(true)
                            && a.confidence == cotw_core::Confidence::Confirmed)
                        .count(),
                    p.animals
                        .iter()
                        .filter(|a| a.great_one == Some(true)
                            && a.confidence == cotw_core::Confidence::Potential)
                        .count(),
                    p.save_version,
                    p.schema,
                    p.fingerprint
                ),
                Err(e) => eprintln!("{} : {e}", file.display()),
            }
        }
        return Ok(());
    }
    let smoke = args.iter().any(|a| a == "--smoke-test");
    let demo = smoke || args.iter().any(|a| a == "--demo");
    if !demo && !args.iter().any(|a| a == "--desktop") {
        let dll = std::env::current_exe()?.with_file_name("cotw_ingame.dll");
        if let Err(message) = cotw_platform::ingame::attach_game(&dll) {
            let message = cotw_platform::wide(&message);
            // SAFETY: message is a NUL-terminated UTF-16 buffer, live throughout this call.
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    None,
                    cotw_platform::pcw(&message),
                    windows::core::w!("Rare Hunter — mode en jeu"),
                    windows::Win32::UI::WindowsAndMessaging::MB_OK
                        | windows::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION,
                );
            }
        }
        return Ok(());
    }
    eframe::run_native(
        "COTW Rare Hunter",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([620., 760.])
                .with_min_inner_size([520., 500.]),
            ..Default::default()
        },
        Box::new(move |cc| {
            if smoke {
                let ctx = cc.egui_ctx.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(15));
                    ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
                });
            }
            Ok(Box::new(app::App::new(cc, demo)))
        }),
    )?;
    Ok(())
}

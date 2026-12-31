use super::*;
use imgui::{ConfigFlags, StyleColor};
impl ImguiRenderLoop for GameHud {
    fn initialize<'a>(&'a mut self, ctx: &mut imgui::Context, _render: &'a mut dyn RenderContext) {
        ctx.set_ini_filename(None);
        let windows_dir = std::env::var_os("WINDIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
        if let Ok(font) = std::fs::read(windows_dir.join("Fonts/segoeui.ttf")) {
            ctx.fonts().add_font(&[imgui::FontSource::TtfData {
                data: &font,
                size_pixels: 17.,
                config: Some(imgui::FontConfig {
                    glyph_ranges: imgui::FontGlyphRanges::from_slice(&[
                        0x20, 0xFF, 0x2000, 0x206F, 0,
                    ]),
                    ..Default::default()
                }),
            }]);
        }
        ctx.io_mut().config_flags |= ConfigFlags::NAV_ENABLE_KEYBOARD;
        let style = ctx.style_mut();
        style.window_rounding = 8.;
        style.frame_rounding = 4.;
        style.window_padding = [16., 16.];
        style.item_spacing = [10., 7.];
        style.colors[StyleColor::WindowBg as usize] = [0.06, 0.08, 0.07, 1.];
        style.colors[StyleColor::CheckMark as usize] = [0.96, 0.81, 0.43, 1.];
        log("Rendu Direct3D 11 initialisé dans la swap chain.");
    }
    fn before_render<'a>(
        &'a mut self,
        ctx: &mut imgui::Context,
        _render: &'a mut dyn RenderContext,
    ) {
        ctx.io_mut().mouse_draw_cursor = self.menu_open;
        if let Some(service) = &self.service
            && let Ok(snapshot) = service.snapshot.try_lock()
        {
            self.snapshot = snapshot.clone();
        }
    }
    fn render(&mut self, ui: &mut imgui::Ui) {
        FRAMES.fetch_add(1, Ordering::Relaxed);
        if self.ejecting {
            return;
        }
        if ui.is_key_pressed_no_repeat(Key::Insert) {
            self.menu_open = !self.menu_open;
            if self.menu_open
                && let Some(service) = &self.service
            {
                service.scan();
            }
        }
        if ui.is_key_pressed_no_repeat(Key::F10) {
            if self.menu_open && self.records.is_some() {
                self.records = None;
            } else {
                self.menu_open = true;
                self.records.get_or_insert_with(records::Menu::open);
            }
        }
        if ui.is_key_pressed_no_repeat(Key::End) {
            UNLOAD_REQUESTED.store(true, Ordering::SeqCst);
        }
        let unloading = UNLOAD_REQUESTED.load(Ordering::SeqCst);
        self.focus.update((self.menu_open) && !unloading);
        if unloading && self.focus.blocking() {
            return;
        }
        if UNLOAD_REQUESTED.load(Ordering::SeqCst) {
            self.menu_open = false;
            self.ejecting = true;
            self.service.take();
            log("Déchargement demandé par Fin.");
            hudhook::eject();
            return;
        }
        let before = self.config.clone();
        if ui.is_key_pressed_no_repeat(Key::F8) {
            self.config.overlay.enabled = !self.config.overlay.enabled;
        }
        if ui.is_key_pressed_no_repeat(Key::F9)
            && let Some(service) = &self.service
        {
            service.scan();
        }
        display::overlay(ui, &self.config, &self.snapshot);
        if self.menu_open {
            self.menu(ui);
        }
        if before != self.config
            && let Some(service) = &self.service
        {
            service.settings(&self.config);
        }
    }
    fn message_filter(&self, _io: &imgui::Io) -> MessageFilter {
        if self.menu_open || self.focus.blocking() {
            MessageFilter::InputAll
        } else {
            MessageFilter::empty()
        }
    }
}

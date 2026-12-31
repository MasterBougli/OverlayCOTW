mod species;
use super::{Filter, GameHud, icons, imgui, labels::short_label, records};
use cotw_overlay::Anchor;
use imgui::Condition;
impl GameHud {
    pub(super) fn menu(&mut self, ui: &imgui::Ui) {
        let display = ui.io().display_size;
        let [x, _] = cotw_overlay::position(
            [0, 0, display[0] as i32, display[1] as i32],
            [420, 40],
            &self.config.overlay,
        );
        let gap_left = x as f32;
        let gap_right = display[0] - gap_left - 420.;
        let width = (gap_left.max(gap_right) - 28.)
            .clamp(390., 540.)
            .min((display[0] - 32.).max(280.));
        let menu_x = if gap_right > gap_left {
            (display[0] - width - 16.).max(0.)
        } else {
            16.
        };
        ui.window("Rare Hunter — dans le jeu")
            .position([menu_x, 24.], Condition::FirstUseEver)
            .size(
                [width, 700_f32.min((display[1] - 48.).max(300.))],
                Condition::FirstUseEver,
            )
            .always_auto_resize(false)
            .collapsible(false)
            .build(|| {
                if let Some(menu) = &mut self.records {
                    if menu.render(ui, &self.snapshot) {
                        self.records = None;
                    }
                    return;
                }
                if self.species_menu {
                    self.species_panel(ui);
                    return;
                }
                ui.text_colored(
                    [0.96, 0.81, 0.43, 1.],
                    format!("COTW RARE HUNTER  v{}", env!("CARGO_PKG_VERSION")),
                );
                ui.same_line();
                if ui.button("Suivi et records · F10") {
                    self.records = Some(records::Menu::open());
                }
                ui.text_wrapped(
                    "Inser · Menu    F8 · Compteurs    F9 · Actualiser    Fin · Quitter",
                );
                ui.separator();
                ui.text_colored([0.96, 0.81, 0.43, 1.], "Réserve en direct");
                ui.text_wrapped(&self.snapshot.status);
                ui.separator();
                ui.checkbox("Afficher les compteurs", &mut self.config.overlay.enabled);
                ui.text("Emplacement de l’overlay");
                let mut anchor = Anchor::ALL
                    .iter()
                    .position(|a| *a == self.config.overlay.anchor)
                    .unwrap_or(8);
                let labels: Vec<_> = Anchor::ALL.iter().map(|a| a.label()).collect();
                if ui.combo_simple_string("##position", &mut anchor, &labels) {
                    self.config.overlay.anchor = Anchor::ALL[anchor];
                }
                if self.config.overlay.anchor == Anchor::Custom {
                    ui.slider("Décalage X", -8000, 8000, &mut self.config.overlay.x);
                    ui.slider("Y depuis le haut", 0, 8000, &mut self.config.overlay.y);
                }
                ui.separator();
                ui.text("Raretés à compter");
                ui.same_line();
                if ui.button("Filtrer les espèces") {
                    self.species_menu = true;
                }
                ui.columns(2, "rarities", false);
                for category in Filter::ALL {
                    let mut selected = self.config.filters.contains(&category);
                    if ui.checkbox(short_label(category), &mut selected) {
                        if selected {
                            self.config.filters.push(category);
                        } else {
                            self.config.filters.retain(|c| *c != category);
                        }
                    }
                    let [x, y] = ui.item_rect_max();
                    icons::icon(
                        &ui.get_window_draw_list(),
                        category,
                        [x + 17., y - 11.],
                        0.78,
                        &self.config.overlay,
                    );
                    ui.next_column();
                }
                ui.columns(1, "after-rarities", false);
                ui.text_disabled("Médailles potentielles · pelages estimés");
                ui.separator();
                ui.checkbox(
                    "Informations de l’animal repéré",
                    &mut self.config.show_target_info,
                );
                if self.config.show_target_info {
                    if let Some(lines) = &self.snapshot.target {
                        ui.text_wrapped(&lines[0]);
                    } else {
                        ui.text_disabled("En attente d’un animal repéré aux jumelles");
                    }
                }
                if let Some(warning) = &self.snapshot.warning {
                    ui.text_colored([1., 0.45, 0.4, 1.], warning);
                }
                if let Some(warning) = &self.config_warning {
                    ui.text_colored([1., 0.45, 0.4, 1.], warning);
                }
            });
    }
}

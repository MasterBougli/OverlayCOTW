use super::{GameHud, imgui};
impl GameHud {
    pub(super) fn species_panel(&mut self, ui: &imgui::Ui) {
        if ui.button("Retour") {
            self.species_menu = false;
        }
        ui.same_line();
        ui.text_colored([0.96, 0.81, 0.43, 1.], "Espèces · compteurs");
        ui.separator();
        ui.checkbox(
            "Masquer les espèces déjà en Or ou mieux",
            &mut self.config.hide_gold,
        );
        if !self.snapshot.history_error {
            let here = self
                .snapshot
                .by_species
                .keys()
                .filter(|n| self.snapshot.completed.contains(*n))
                .count();
            ui.text_wrapped(format!(
                "Défi · {} espèces en Or ou mieux, dont {here} dans cette réserve.",
                self.snapshot.completed.len()
            ));
        }
        ui.text_wrapped("Diamant et Great One inclus. Les récoltes restent enregistrées.");
        if self.config.hide_gold && self.snapshot.history_error {
            ui.text_wrapped("Historique indisponible · masquage automatique suspendu.");
        }
        if ui.button("Tout sélectionner") {
            self.config.only_selected = false;
            self.config.species.clear();
        }
        ui.same_line();
        if ui.button("Tout décocher") {
            self.config.only_selected = true;
            self.config.species.clear();
        }
        ui.text_wrapped(
            "La liste affiche la réserve actuelle. Les choix s’appliquent à toutes les réserves.",
        );
        if self.snapshot.total.is_none() {
            ui.text_wrapped(&self.snapshot.status);
            return;
        }
        ui.child_window("##especes").size([0., 0.]).build(|| {
            for (name, row) in self.snapshot.by_species.iter() {
                let mut selected = self.config.selected(name);
                let done = self.snapshot.completed.contains(name);
                let status = if done && self.config.hide_gold {
                    " · Or ou mieux, masquée"
                } else if done {
                    " · Or ou mieux"
                } else {
                    ""
                };
                let label = crate::labels::species_name(name);
                if ui.checkbox(
                    format!("{label}  ×{}{}##{name}", row.total, status),
                    &mut selected,
                ) {
                    if selected == self.config.only_selected {
                        self.config.species.insert(name.clone());
                    } else {
                        self.config.species.remove(name);
                    }
                }
            }
        });
    }
}

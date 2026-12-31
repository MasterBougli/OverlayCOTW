use super::*;
enum Confirm {
    Restart,
    Undo,
    Clear,
}
pub struct Menu {
    path: PathBuf,
    book: Book,
    rows: BTreeMap<String, Best>,
    progress: [usize; 2],
    species: Vec<SpeciesRecords>,
    goals: [i32; 2],
    confirm: Option<Confirm>,
    error: Option<String>,
    notice: String,
    revision: u64,
    full_catalogue: bool,
}
impl Menu {
    pub fn open() -> Self {
        let revision = CHANGE.load(Ordering::Acquire);
        let path = cotw_platform::app_data().join("recoltes.json");
        let (book, error) = match Book::load(&path) {
            Ok(book) => (book, None),
            Err(e) => (Book::default(), Some(e)),
        };
        Self {
            revision,
            full_catalogue: false,
            path,
            rows: book.best(),
            progress: book.progress(),
            goals: book.goals,
            book,
            error,
            species: record_catalogue(),
            confirm: None,
            notice: String::new(),
        }
    }
    fn refresh(&mut self) {
        let rev = CHANGE.load(Ordering::Acquire);
        if rev == self.revision {
            return;
        }
        match Book::load(&self.path) {
            Ok(next) => {
                self.rows = next.best();
                self.progress = next.progress();
                self.book = next;
                self.revision = rev;
                self.error = None;
                self.confirm = None;
                self.notice.clear();
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn commit(&mut self, change: impl FnOnce(&mut Book), notice: &str) {
        let Ok(_lock) = ACCESS.try_lock() else {
            self.notice = "Journal occupé. Réessaie dans un instant.".into();
            return;
        };
        if self.revision != CHANGE.load(Ordering::Acquire) {
            self.refresh();
            return;
        }
        let mut next = self.book.clone();
        change(&mut next);
        match next.save(&self.path) {
            Ok(()) => {
                self.rows = next.best();
                self.progress = next.progress();
                self.book = next;
                self.revision = CHANGE.fetch_add(1, Ordering::AcqRel) + 1;
                self.goals = self.book.goals;
                self.notice = notice.to_owned();
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn confirmation(&mut self, ui: &imgui::Ui) {
        let Some(action) = &self.confirm else { return };
        ui.text_wrapped(match action{
            Confirm::Restart=>"Repartir à zéro avec ces objectifs ? Les records seront conservés.",
            Confirm::Undo=>"Annuler la dernière récolte de ce défi et recalculer les records ?",
            Confirm::Clear=>"Effacer toutes les récoltes locales et tous les records ? Les objectifs seront conservés.",
        });
        if ui.button("Confirmer") {
            let goals = self.goals;
            match self.confirm.take().unwrap() {
                Confirm::Restart => self.commit(|b| b.new_challenge(goals), "Nouveau défi lancé."),
                Confirm::Undo => self.commit(
                    |b| {
                        b.entries.pop();
                    },
                    "Dernière récolte retirée.",
                ),
                Confirm::Clear => self.commit(
                    |b| {
                        b.entries.clear();
                        b.start = 0;
                    },
                    "Historique remis à zéro.",
                ),
            }
        }
        ui.same_line();
        if ui.button("Annuler") {
            self.confirm = None;
        }
    }
    pub fn render(&mut self, ui: &imgui::Ui, snapshot: &crate::Snapshot) -> bool {
        self.refresh();
        if ui.button("Retour") {
            return true;
        }
        ui.same_line();
        ui.text_colored(
            [0.96, 0.81, 0.43, 1.],
            format!(
                "Suivi · {} récolte{}",
                self.book.entries.len(),
                if self.book.entries.len() > 1 { "s" } else { "" }
            ),
        );
        ui.separator();
        if self.confirm.is_some() {
            self.confirmation(ui);
            return false;
        }
        if let Some(_tabs) = ui.tab_bar("##suivi") {
            if let Some(_tab) = ui.tab_item("Réserve") {
                super::views::reserve(ui, snapshot);
            }
            if let Some(_tab) = ui.tab_item("Récoltes") {
                ui.text_wrapped(&snapshot.journal_status);
                if let Some(error) = &self.error {
                    ui.text_wrapped(error);
                } else {
                    super::views::harvests(ui, &self.book);
                }
            }
            if let Some(_tab) = ui.tab_item("Records et défis") {
                self.records(ui, &snapshot.journal_status, snapshot.completed.len());
            }
        }
        false
    }
    fn records(&mut self, ui: &imgui::Ui, status: &str, completed: usize) {
        if let Some(error) = &self.error {
            ui.text_wrapped(format!(
                "Historique local indisponible. Fichier préservé. {error}"
            ));
            return;
        }
        ui.text_wrapped(status);
        if self.book.entries.len() > self.book.start && ui.button("Annuler la dernière récolte") {
            self.confirm = Some(Confirm::Undo);
        }
        self.challenges(ui);
        ui.text_wrapped(format!("Espèces distinctes en Or ou mieux · {completed}"));
        if !self.notice.is_empty() {
            ui.text_wrapped(&self.notice);
        }
        ui.separator();
        ui.text_colored(
            [0.96, 0.81, 0.43, 1.],
            "Par espèce · obtenu / maximum du catalogue",
        );
        ui.checkbox(
            "Toutes les espèces du catalogue, DLC inclus",
            &mut self.full_catalogue,
        );
        if self.rows.is_empty() && !self.full_catalogue {
            ui.text_wrapped("Les prochaines récoltes confirmées apparaîtront ici.");
        }
        ui.child_window("##records").size([0., 0.]).build(|| {
            let empty = Best::default();
            let known = self.species.iter().filter_map(|s| {
                let row = self
                    .rows
                    .get(&s.name)
                    .or(self.full_catalogue.then_some(&empty))?;
                Some((&s.name, row, Some(s)))
            });
            let extra = self
                .rows
                .iter()
                .filter(|(name, _)| self.species.binary_search_by(|s| s.name.cmp(name)).is_err())
                .map(|(name, row)| (name, row, None));
            for (name, row, species) in known.chain(extra) {
                ui.text_colored([0.94, 0.83, 0.56, 1.], format!("{name}  ×{:02}", row.count));
                ui.text_wrapped(format!(
                    "Médaille   {} / {}",
                    label(row.medal),
                    label(species.and_then(|s| s.max_medal))
                ));
                ui.text_wrapped(format!(
                    "Pelage     {} / {}",
                    label(row.coat.as_ref().map(|(_, f)| *f)),
                    label(species.and_then(|s| s.max_coat))
                ));
                if let Some((coat, _)) = &row.coat {
                    ui.text_disabled(coat);
                }
                if let Some(coat) = &row.unknown_coat {
                    ui.text_disabled(format!("{coat} · rareté inconnue"));
                }
                ui.separator();
            }
        });
    }
}
impl Menu {
    fn challenges(&mut self, ui: &imgui::Ui) {
        ui.text_disabled("Or inclut Diamant et Great One. Objectif 0 = libre.");
        for (i, title) in ["Or ou mieux", "Great One"].iter().enumerate() {
            ui.set_next_item_width(115.);
            ui.input_int(format!("##goal{i}"), &mut self.goals[i])
                .build();
            self.goals[i] = self.goals[i].clamp(0, 99999);
            ui.same_line();
            let n = self.progress[i];
            let goal = self.book.goals[i];
            let text = if goal > 0 {
                format!("{title}   {n} / {goal}")
            } else {
                format!("{title}   {n}")
            };
            if goal > 0 && n >= goal as usize {
                ui.text_colored([0.5, 0.94, 0.63, 1.], format!("{text}   Atteint"));
            } else {
                ui.text(text);
            }
        }
        if ui.button("Nouveau défi") {
            self.confirm = Some(Confirm::Restart);
        }
        ui.same_line();
        if ui.button("Effacer l’historique") {
            self.confirm = Some(Confirm::Clear);
        }
    }
}

use crate::{
    config::{self, Config},
    history::History,
    worker::{Command, Event, Worker},
};
use cotw_assets::asset_pipeline;
use cotw_core::{Animal, Confidence, Population, reserve_name};
use cotw_rarity::{Evaluation, Filter};
use eframe::egui::{self, Color32, RichText};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, Instant},
};
const GOLD: Color32 = Color32::from_rgb(229, 194, 104);
#[derive(Clone)]
struct Row {
    animal: Animal,
    evaluation: Evaluation,
}
pub struct App {
    config: Config,
    config_path: PathBuf,
    config_writable: bool,
    last_saved: String,
    profiles: Vec<PathBuf>,
    worker: Worker,
    populations: BTreeMap<u32, Population>,
    rows: BTreeMap<u32, Vec<Row>>,
    errors: BTreeMap<u32, String>,
    history: Option<History>,
    overlay: Option<cotw_overlay::Overlay>,
    cache: PathBuf,
    tab: usize,
    advanced: bool,
    demo: bool,
    status: String,
    watch_error: Option<String>,
    busy: bool,
    last_scan: Option<Instant>,
    elapsed: Duration,
    game: bool,
    last_tick: Instant,
    dirty: bool,
    preview: Option<egui::TextureHandle>,
    frame: Option<image::RgbaImage>,
    overlay_visible: bool,
    import_hash: String,
    import_status: String,
    search: String,
    notice: Option<(String, Instant)>,
}
impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, demo: bool) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(12., 10.);
        style.visuals.panel_fill = Color32::from_rgb(20, 25, 24);
        style.visuals.selection.bg_fill = Color32::from_rgb(91, 77, 43);
        cc.egui_ctx.set_style(style);
        let dir = cotw_platform::app_data();
        let config_path = dir.join("config.json");
        let (mut config, status, config_writable) = match config::load(&config_path) {
            Ok(c) => (c, "Prêt — sélectionnez une réserve".into(), true),
            Err(e) => (Config::default(), e, false),
        };
        let profiles = cotw_platform::profiles();
        if config.profile.is_empty() && profiles.len() == 1 {
            config.profile = profiles[0].display().to_string();
        }
        let history = std::fs::create_dir_all(&dir)
            .ok()
            .and_then(|_| History::open(&dir.join("history.sqlite")).ok());
        let overlay_result = cotw_overlay::Overlay::new();
        let overlay_error = overlay_result.as_ref().err().cloned();
        let worker = Worker::new();
        if !config.profile.is_empty() {
            let _ = worker
                .tx
                .send(Command::Scan(PathBuf::from(&config.profile)));
        }
        Self {
            config,
            config_path,
            config_writable,
            last_saved: String::new(),
            profiles,
            worker,
            populations: BTreeMap::new(),
            rows: BTreeMap::new(),
            errors: BTreeMap::new(),
            history,
            overlay: overlay_result.ok(),
            cache: dir.join("cache/silhouettes"),
            tab: 0,
            advanced: false,
            demo,
            status: overlay_error.unwrap_or(status),
            watch_error: None,
            busy: false,
            last_scan: None,
            elapsed: Duration::ZERO,
            game: false,
            last_tick: Instant::now() - Duration::from_secs(2),
            dirty: true,
            preview: None,
            frame: None,
            overlay_visible: false,
            import_hash: "E53D3987".into(),
            import_status: String::new(),
            search: String::new(),
            notice: None,
        }
    }
    fn scan(&mut self) {
        if self.config.profile.is_empty() {
            self.status = "Choisissez un dossier de profil dans Paramètres".into();
            return;
        }
        self.busy = true;
        if self
            .worker
            .tx
            .send(Command::Scan(PathBuf::from(&self.config.profile)))
            .is_err()
        {
            self.busy = false;
            self.status = "Analyse indisponible : le service en arrière-plan est arrêté".into();
        }
    }
    fn process(&mut self) {
        while let Ok(event) = self.worker.rx.try_recv() {
            if !event.belongs_to(std::path::Path::new(&self.config.profile)) {
                continue;
            }
            match event {
                Event::Watching { .. } => self.watch_error = None,
                Event::Start { .. } => self.busy = true,
                Event::Error { message, .. } => {
                    self.watch_error = Some(message);
                }
                Event::Result {
                    results, elapsed, ..
                } => {
                    let no_files = results.is_empty();
                    let mut history_error = None;
                    self.busy = false;
                    self.elapsed = elapsed;
                    self.last_scan = Some(Instant::now());
                    let present: std::collections::BTreeSet<u32> =
                        results.iter().map(|(id, _)| *id).collect();
                    for id in self.populations.keys() {
                        if !present.contains(id) {
                            self.errors.insert(
                                *id,
                                "Fichier absent : dernier état conservé et obsolète".into(),
                            );
                        }
                    }
                    for (id, result) in results {
                        match result {
                            Err(e) => {
                                self.errors.insert(id, e);
                            }
                            Ok(p) => {
                                let old = self.populations.get(&id);
                                let delta = cotw_core::difference(
                                    old.map(|p| p.animals.as_slice()),
                                    &p.animals,
                                );
                                if let Some(h) = &self.history {
                                    for (kind, n) in [
                                        ("Animaux apparus", delta.added),
                                        ("Animaux retirés", delta.removed),
                                    ] {
                                        if let Err(e) = h.record(&self.config.profile, id, kind, n)
                                        {
                                            history_error = Some(format!("Historique : {e}"));
                                        }
                                    }
                                }
                                let previous: Option<Vec<Animal>> = old.map(|p| {
                                    p.animals
                                        .iter()
                                        .filter(|a| cotw_rarity::eligible_go(a, false))
                                        .cloned()
                                        .collect()
                                });
                                let current: Vec<_> = p
                                    .animals
                                    .iter()
                                    .filter(|a| cotw_rarity::eligible_go(a, false))
                                    .cloned()
                                    .collect();
                                let change = cotw_core::difference(previous.as_deref(), &current);
                                if change.added > 0 && !self.demo && self.config.reserve == Some(id)
                                {
                                    self.notice = Some((
                                        format!(
                                            "GREAT ONE DÉTECTÉ · {} · +{}",
                                            reserve_name(id),
                                            change.added
                                        ),
                                        Instant::now(),
                                    ));
                                }
                                self.errors.remove(&id);
                                self.rows.insert(
                                    id,
                                    p.animals
                                        .iter()
                                        .map(|a| Row {
                                            animal: a.clone(),
                                            evaluation: cotw_rarity::evaluate(a),
                                        })
                                        .collect(),
                                );
                                self.populations.insert(id, p);
                            }
                        }
                    }
                    self.status =
                        scan_status(no_files, !self.errors.is_empty(), history_error.as_deref());
                    self.dirty = true;
                }
            }
        }
    }
    fn demo_rows(&self) -> Vec<Row> {
        let mut out = Vec::new();
        for (i, (species, hash, category)) in [
            ("Cerf de Virginie — exemple", 0xE53D3987, Filter::GreatOne),
            ("Élan — exemple", 0x0941ABE8, Filter::GreatOne),
            ("Élan — exemple", 0x0941ABE8, Filter::GreatOne),
            ("Ours noir — exemple", 0x9119DA8D, Filter::SuperRare),
            ("Cerf — exemple", 0xE53D3987, Filter::Diamond),
            ("Cerf — exemple", 0xE53D3987, Filter::Gold),
            ("Cerf — exemple", 0xE53D3987, Filter::Silver),
            ("Cerf — exemple", 0xE53D3987, Filter::Bronze),
            ("Ours — exemple", 0x9119DA8D, Filter::VeryRare),
            ("Cerf — exemple", 0xE53D3987, Filter::Rare),
            ("Cerf — exemple", 0xE53D3987, Filter::Uncommon),
            ("Cerf — exemple", 0xE53D3987, Filter::Common),
        ]
        .into_iter()
        .enumerate()
        {
            out.push(Row {
                animal: Animal {
                    species_hash: hash,
                    species: Some(species.into()),
                    id: Some(i as u64),
                    seed: None,
                    gender: None,
                    weight: None,
                    score: None,
                    great_one: Some(category == Filter::GreatOne),
                    evidence: Some("DONNÉES FICTIVES".into()),
                    confidence: Confidence::Confirmed,
                },
                evaluation: Evaluation {
                    categories: vec![category],
                    fur: None,
                    fur_probability: None,
                },
            });
        }
        out
    }
    fn active_rows(&self) -> Vec<Row> {
        if self.demo {
            return self.demo_rows();
        }
        self.config
            .reserve
            .and_then(|id| self.rows.get(&id))
            .cloned()
            .unwrap_or_default()
    }
    fn selected(&self, row: &Row) -> Option<Filter> {
        if row.animal.great_one == Some(true)
            && !self.demo
            && !cotw_rarity::eligible_go(&row.animal, self.config.show_potential_go)
        {
            return None;
        }
        row.evaluation
            .categories
            .iter()
            .copied()
            .find(|c| self.config.filters.contains(c))
    }
    fn build_frame(&mut self, ctx: &egui::Context) {
        let rows = self.active_rows();
        let mut groups: BTreeMap<(Filter, u32), usize> = BTreeMap::new();

        for row in &rows {
            if let Some(c) = self.selected(row) {
                *groups.entry((c, row.animal.species_hash)).or_default() += 1;
            }
        }
        let mut items = Vec::new();
        let mut missing = 0;
        for ((category, hash), count) in groups {
            let mask = if self.demo {
                Some(asset_pipeline::demo_mask(hash == 0x9119DA8D))
            } else {
                asset_pipeline::load(&self.cache, hash)
            };
            if let Some(mask) = mask {
                let color = match category {
                    Filter::GreatOne => self.config.overlay.gold,
                    Filter::SuperRare => self.config.overlay.red,
                    _ => category.color(),
                };
                items.push(cotw_overlay::Item { mask, count, color });
            } else {
                missing += 1;
            }
        }
        let frame = cotw_overlay::render(&items, &self.config.overlay, self.demo);
        let img = egui::ColorImage::from_rgba_unmultiplied(
            [frame.width() as usize, frame.height() as usize],
            frame.as_raw(),
        );
        if let Some(texture) = &mut self.preview {
            texture.set(img, egui::TextureOptions::LINEAR);
        } else {
            self.preview =
                Some(ctx.load_texture("overlay-preview", img, egui::TextureOptions::LINEAR));
        }
        self.frame = if items.is_empty() { None } else { Some(frame) };
        if missing > 0 {
            self.import_status =
                format!("{missing} silhouettes manquantes : importez-les dans Silhouettes.");
        }
        self.dirty = false;
    }
    fn reserve_picker(&mut self, ui: &mut egui::Ui) {
        let old = self.config.reserve;
        egui::ComboBox::from_id_salt("reserve")
            .width(340.)
            .selected_text(
                self.config
                    .reserve
                    .map(reserve_name)
                    .unwrap_or_else(|| "Réserve active inconnue — choisir manuellement".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.config.reserve,
                    None,
                    "Aucune réserve sélectionnée",
                );
                for id in self.populations.keys() {
                    ui.selectable_value(&mut self.config.reserve, Some(*id), reserve_name(*id));
                }
            });
        if old != self.config.reserve {
            self.dirty = true;
        }
        ui.small("Réserve sélectionnée manuellement ; aucune déduction à partir du dernier fichier modifié.");
    }
    fn filters(&mut self, ui: &mut egui::Ui) {
        ui.heading("Raretés à afficher");
        ui.label("Sélection multiple · un animal est compté une seule fois dans l’overlay.");
        ui.add_space(12.);
        ui.horizontal(|ui| {
            if ui.button("Tout sélectionner").clicked() {
                self.config.filters = Filter::ALL.to_vec();
            }
            if ui.button("Great Ones uniquement").clicked() {
                self.config.filters = vec![Filter::GreatOne];
            }
            if ui.button("Tout désélectionner").clicked() {
                self.config.filters.clear();
            }
        });
        egui::Grid::new("rarity_filters")
            .num_columns(2)
            .spacing([28., 14.])
            .show(ui, |ui| {
                for c in Filter::ALL {
                    let mut selected = self.config.filters.contains(&c);
                    let color = c.color();
                    if ui
                        .checkbox(
                            &mut selected,
                            RichText::new(c.label())
                                .color(Color32::from_rgb(color[0], color[1], color[2])),
                        )
                        .changed()
                    {
                        if selected {
                            self.config.filters.push(c);
                        } else {
                            self.config.filters.retain(|v| *v != c);
                        }
                    }
                    ui.label(match c {
                        Filter::GreatOne => "Champ explicite ; Flags historiques exclus par défaut",
                        Filter::SuperRare => "Diamant potentiel + pelage rare estimé",
                        Filter::Diamond | Filter::Gold | Filter::Silver | Filter::Bronze => {
                            "Score et seuils APC — avant récolte"
                        }
                        _ => "Graine visuelle et probabilités APC — convention communautaire",
                    });
                    ui.end_row();
                }
            });
        ui.separator();
        ui.checkbox(
            &mut self.config.show_potential_go,
            "Inclure les Great Ones potentiels issus de FeatureModifiers.Flags",
        );
        ui.small("Les données inconnues ne deviennent jamais « communes » par défaut.");
    }
    fn dashboard(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("OBSERVATOIRE DE POPULATION")
                .size(12.)
                .color(GOLD),
        );
        ui.heading(if self.demo {
            "Votre réserve, en démonstration"
        } else {
            "Surveiller l’exceptionnel"
        });
        ui.add_space(10.);
        self.reserve_picker(ui);
        ui.add_space(14.);
        let rows = self.active_rows();
        let selected = rows.iter().filter(|r| self.selected(r).is_some()).count();
        let go = rows
            .iter()
            .filter(|r| {
                r.animal.great_one == Some(true) && r.animal.confidence == Confidence::Confirmed
            })
            .count();
        ui.columns(3, |columns| {
            card(&mut columns[0], "POPULATION LUE", rows.len());
            card(&mut columns[1], "GO · CHAMP DIRECT", go);
            card(&mut columns[2], "ANIMAUX FILTRÉS", selected);
        });
        ui.add_space(22.);
        ui.heading("Aperçu de l’overlay");
        egui::Frame::new()
            .fill(Color32::from_rgb(12, 17, 16))
            .inner_margin(20.)
            .show(ui, |ui| {
                if let Some(t) = &self.preview {
                    ui.add(egui::Image::new(t).max_width(ui.available_width()));
                }
                if self.frame.is_none() {
                    ui.label("Overlay masqué : aucun résultat visible ou silhouette manquante.");
                }
            });
        ui.label(&self.import_status);
        if self.demo {
            ui.colored_label(GOLD,"DEMO · données fictives et silhouettes temporaires originales. Aucun modèle du jeu.");
        }
        if let Some(id) = self.config.reserve {
            if let Some(p) = self.populations.get(&id) {
                ui.small(format!(
                    "{} · SAVE {:08X} · SHA-256 {}",
                    p.schema,
                    p.save_version,
                    &p.fingerprint[..12]
                ));
            }
            if let Some(e) = self.errors.get(&id) {
                ui.colored_label(Color32::LIGHT_RED, format!("ÉTAT OBSOLÈTE : {e}"));
            }
        }
        ui.add_space(16.);
        ui.label(&self.status);
        ui.small(format!(
            "Dernière analyse : {} · durée {:.0} ms",
            self.last_scan
                .map(|t| format!("il y a {} s", t.elapsed().as_secs()))
                .unwrap_or_else(|| "jamais".into()),
            self.elapsed.as_secs_f64() * 1000.
        ));
        if ui
            .button(if self.busy {
                "Analyse en cours…"
            } else {
                "Actualiser les sauvegardes · F9"
            })
            .clicked()
        {
            self.scan();
        }
        ui.small("Actualisation après enregistrement du jeu. Sans coordonnées temps réel.");
    }
    fn animals(&mut self, ui: &mut egui::Ui) {
        ui.heading("Animaux détectés");
        self.reserve_picker(ui);
        ui.horizontal(|ui| {
            ui.label("Rechercher");
            ui.text_edit_singleline(&mut self.search);
        });
        let rows = self.active_rows();
        let needle = self.search.to_lowercase();
        egui::ScrollArea::both().show(ui, |ui| {
            egui::Grid::new("animals")
                .striped(true)
                .spacing([16., 10.])
                .show(ui, |ui| {
                    for label in [
                        "Espèce",
                        "Catégorie",
                        "Sexe",
                        "Poids",
                        "Score potentiel",
                        "Pelage estimé",
                        "Confiance",
                    ] {
                        ui.strong(label);
                    }
                    ui.end_row();
                    for r in rows
                        .iter()
                        .filter(|r| {
                            self.selected(r).is_some()
                                && r.animal
                                    .species
                                    .as_deref()
                                    .unwrap_or("")
                                    .to_lowercase()
                                    .contains(&needle)
                        })
                        .take(2000)
                    {
                        let a = &r.animal;
                        let Some(category) = self.selected(r) else {
                            continue;
                        };
                        ui.label(
                            a.species.clone().unwrap_or_else(|| {
                                format!("Espèce {:08X} inconnue", a.species_hash)
                            }),
                        );
                        ui.label(category.label());
                        ui.label(match a.gender {
                            Some(1) => "Mâle",
                            Some(2) => "Femelle",
                            _ => "—",
                        });
                        ui.label(
                            a.weight
                                .map(|v| format!("{v:.2} kg"))
                                .unwrap_or_else(|| "—".into()),
                        );
                        ui.label(
                            a.score
                                .map(|v| format!("{v:.3}"))
                                .unwrap_or_else(|| "—".into()),
                        );
                        ui.label(r.evaluation.fur.clone().unwrap_or_else(|| "Inconnu".into()));
                        ui.label(if self.demo {
                            "Fictif"
                        } else if category == Filter::GreatOne
                            && a.confidence == Confidence::Confirmed
                        {
                            "Champ direct"
                        } else {
                            "Potentielle"
                        });
                        ui.end_row();
                    }
                });
        });
        ui.small(
            "Maximum 2 000 lignes affichées ; compteurs sur toute la population sélectionnée.",
        );
    }
    fn reserves(&mut self, ui: &mut egui::Ui) {
        ui.heading("Réserves enregistrées");
        ui.label("Une réserve non visitée peut contenir une population vide.");
        let ids: Vec<_> = self.populations.keys().copied().collect();
        for id in ids {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.config.reserve == Some(id), reserve_name(id))
                    .clicked()
                {
                    self.config.reserve = Some(id);
                    self.tab = 0;
                    self.dirty = true;
                }
                if let Some(p) = self.populations.get(&id) {
                    ui.label(format!("{} animaux", p.animals.len()));
                }
            });
        }
        for (id, e) in &self.errors {
            ui.colored_label(Color32::LIGHT_RED, format!("{} : {e}", reserve_name(*id)));
        }
    }
    fn library(&mut self, ui: &mut egui::Ui) {
        ui.heading("Bibliothèque de silhouettes");
        ui.label("PNG transparent détouré · masque alpha indépendant de la couleur.");
        let species: BTreeMap<u32, String> = self
            .active_rows()
            .iter()
            .map(|r| {
                (
                    r.animal.species_hash,
                    r.animal
                        .species
                        .clone()
                        .unwrap_or_else(|| format!("Espèce {:08X}", r.animal.species_hash)),
                )
            })
            .collect();
        egui::ComboBox::from_id_salt("import_species")
            .selected_text("Choisir une espèce de la réserve")
            .show_ui(ui, |ui| {
                for (hash, name) in species {
                    let value = format!("{hash:08X}");
                    ui.selectable_value(
                        &mut self.import_hash,
                        value,
                        format!("{name} · {hash:08X}"),
                    );
                }
            });
        ui.horizontal(|ui| {
            ui.label("Identifiant espèce (hexadécimal)");
            ui.text_edit_singleline(&mut self.import_hash);
        });
        if ui.button("Importer un PNG transparent…").clicked()
            && let Some(file) = rfd::FileDialog::new()
                .add_filter("PNG transparent", &["png"])
                .pick_file()
        {
            self.import_status =
                match u32::from_str_radix(self.import_hash.trim().trim_start_matches("0x"), 16) {
                    Ok(hash) => match asset_pipeline::import_png(
                        &file,
                        &self.cache,
                        hash,
                        "Import utilisateur",
                    ) {
                        Ok(m) => {
                            self.dirty = true;
                            format!("Importé : {} × {} · {}", m.width, m.height, m.fidelity)
                        }
                        Err(e) => e,
                    },
                    Err(e) => format!("Identifiant invalide : {e}"),
                };
        }
        ui.label(&self.import_status);
        ui.separator();
        if let Ok(entries) = std::fs::read_dir(&self.cache) {
            for e in entries.flatten() {
                if e.path().extension().is_some_and(|s| s == "json")
                    && let Ok(s) = std::fs::read_to_string(e.path())
                {
                    ui.collapsing(e.file_name().to_string_lossy(), |ui| {
                        ui.monospace(s);
                    });
                }
            }
        }
        ui.label("Index TAB v3 : lecture locale disponible. Extraction et conversion des modèles encore à développer.");
        if ui
            .button("Rechercher les archives de l’installation")
            .clicked()
        {
            self.import_status = if let Some(game) = cotw_platform::game_install() {
                {
                    let files = asset_pipeline::discover_archives(&game);
                    let mut entries = 0;
                    let mut errors = 0;
                    for tab in files
                        .iter()
                        .filter(|p| p.extension().is_some_and(|s| s == "tab"))
                    {
                        match cotw_assets::archives::read_tab_v3(tab) {
                            Ok(index) => entries += index.len(),
                            Err(_) => errors += 1,
                        }
                    }
                    format!(
                        "{} archives ; {entries} entrées TAB v3 ; {errors} index refusés. Modèles non encore associés.",
                        files.len()
                    )
                }
            } else {
                "Installation complète non détectée. Réessayez après le téléchargement Steam."
                    .into()
            };
        }
    }
    fn position_picker(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.config.overlay;
        egui::ComboBox::from_id_salt("overlay_anchor")
            .height(320.)
            .selected_text(s.anchor.label())
            .width(220.)
            .show_ui(ui, |ui| {
                for anchor in cotw_overlay::Anchor::ALL {
                    ui.selectable_value(&mut s.anchor, anchor, anchor.label());
                }
            });
        if s.anchor == cotw_overlay::Anchor::Custom {
            ui.horizontal(|ui| {
                ui.label("Décalage X");
                ui.add(egui::DragValue::new(&mut s.x).range(-8000..=8000));
                ui.label("Y depuis le haut");
                ui.add(egui::DragValue::new(&mut s.y).range(0..=8000));
            });
        }
    }
    fn simple_menu(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("RARE HUNTER").size(26.).color(GOLD));
            ui.small(format!("v{}", env!("CARGO_PKG_VERSION")));
        });
        ui.add_space(16.);
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.strong("Emplacement de l’overlay");
            self.position_picker(ui);
        });
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.strong("Raretés à compter");
            egui::Grid::new("simple_rarities")
                .num_columns(2)
                .spacing([30., 8.])
                .show(ui, |ui| {
                    for (i, category) in Filter::ALL.into_iter().enumerate() {
                        let mut selected = self.config.filters.contains(&category);
                        if ui.checkbox(&mut selected, category.label()).changed() {
                            if selected {
                                self.config.filters.push(category);
                            } else {
                                self.config.filters.retain(|c| *c != category);
                            }
                        }
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
        });
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.checkbox(
                &mut self.config.show_target_info,
                "Informations de l’animal repéré",
            );
            ui.small("Rareté · difficulté · médaille potentielle");
            ui.small("Réglage préparé ; lecture de l’animal en jeu encore indisponible.");
        });
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.strong("Filtres par espèce");
            ui.small("Les filtres d’espèces se règlent avec Inser dans le jeu.");
        });
        ui.add_space(8.);
        ui.small(if self.demo {
            "DEMO · données fictives"
        } else {
            "F8 : afficher / masquer l’overlay"
        });
        ui.label(&self.status);
        ui.horizontal(|ui| {
            if ui.button("Options avancées…").clicked() {
                self.advanced = true;
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1160., 780.)));
            }
            if ui.button("Configurer le profil…").clicked() {
                self.advanced = true;
                self.tab = 7;
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1160., 780.)));
            }
        });
    }
    fn appearance(&mut self, ui: &mut egui::Ui) {
        ui.heading("Personnalisation");
        self.position_picker(ui);
        let s = &mut self.config.overlay;
        ui.add(egui::Slider::new(&mut s.size, 48..=220).text("Taille des silhouettes"));
        ui.add(egui::Slider::new(&mut s.spacing, 0..=100).text("Espacement"));
        ui.add(egui::Slider::new(&mut s.opacity, 30..=255).text("Opacité"));
        ui.horizontal(|ui| {
            ui.label("Great One");
            ui.color_edit_button_srgb(&mut s.gold);
            ui.label("Super Rare");
            ui.color_edit_button_srgb(&mut s.red);
        });
        ui.checkbox(&mut s.counters, "Afficher les compteurs");
        ui.checkbox(&mut s.glow, "Halo");
        ui.checkbox(&mut s.enabled, "Afficher l’overlay · F8");
        ui.checkbox(
            &mut s.foreground_only,
            "Afficher uniquement lorsque le jeu est au premier plan",
        );
        ui.small("La démo permet de tester l’overlay sans jeu. En réel, une silhouette importée est nécessaire.");
        if let Some(t) = &self.preview {
            ui.add(egui::Image::new(t).max_width(ui.available_width()));
        }
    }
    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Configuration locale");
        if !self.config.setup_done {
            ui.colored_label(
                GOLD,
                "Premier démarrage · choisissez un profil, puis une réserve après l’analyse.",
            );
        }
        ui.label("Profil de sauvegarde");
        let before = self.config.profile.clone();
        egui::ComboBox::from_id_salt("profiles")
            .width(600.)
            .selected_text(&self.config.profile)
            .show_ui(ui, |ui| {
                for p in &self.profiles {
                    let v = p.display().to_string();
                    ui.selectable_value(&mut self.config.profile, v.clone(), v);
                }
            });
        ui.text_edit_singleline(&mut self.config.profile);
        if ui.button("Choisir un dossier de profil…").clicked()
            && let Some(p) = rfd::FileDialog::new().pick_folder()
        {
            self.config.profile = p.display().to_string();
        }
        if before != self.config.profile {
            // Stop watching the previous profile while the user chooses the next one.
            let _ = self.worker.tx.send(Command::Scan(PathBuf::new()));
            self.populations.clear();
            self.rows.clear();
            self.errors.clear();
            self.config.reserve = None;
            self.notice = None;
            self.last_scan = None;
            self.elapsed = Duration::ZERO;
            self.busy = false;
            self.watch_error = None;
            self.status = "Profil modifié — cliquez sur Analyser ce profil".into();
            self.dirty = true;
        }
        if ui.button("Analyser ce profil").clicked() {
            self.config.setup_done = true;
            self.scan();
        }
        ui.separator();
        ui.label(format!(
            "Steam : {}",
            cotw_platform::steam_root()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "non détecté".into())
        ));
        if ui.button("Vérifier l’installation du jeu").clicked() {
            self.status = cotw_platform::game_install()
                .map(|p| format!("Jeu installé : {}", p.display()))
                .unwrap_or_else(|| "Installation incomplète ou introuvable".into());
        }
        ui.label(&self.status);
        ui.label(format!("Données : {}", cotw_platform::app_data().display()));
        ui.small("F8 : masquer / afficher · F9 : analyser · F10 : ouvrir la fenêtre");
        if let Some(o) = &self.overlay {
            for e in &o.hotkey_errors {
                ui.colored_label(Color32::LIGHT_RED, format!("Conflit : {e}"));
            }
        }
        if self.history.is_none() {
            ui.colored_label(Color32::LIGHT_RED, "Historique SQLite indisponible");
        }
        ui.small("SAVE COMP / ADF v4 · versions reconnues uniquement · jeu et sauvegardes en lecture seule.");
    }
}
fn scan_status(no_files: bool, read_errors: bool, history_error: Option<&str>) -> String {
    let mut status = if no_files {
        "Aucun fichier animal_population_<N> dans ce dossier — vérifiez le profil"
    } else if read_errors {
        "Erreur de lecture : dernier état valide conservé, potentiellement obsolète"
    } else {
        "Analyse terminée — lecture seule"
    }
    .to_owned();
    if let Some(error) = history_error {
        status.push_str(" · ");
        status.push_str(error);
    }
    status
}

fn card(ui: &mut egui::Ui, title: &str, value: usize) {
    egui::Frame::new()
        .fill(Color32::from_rgb(30, 37, 33))
        .inner_margin(18.)
        .show(ui, |ui| {
            ui.set_min_width(170.);
            ui.label(
                RichText::new(title)
                    .size(11.)
                    .color(Color32::from_gray(170)),
            );
            ui.label(RichText::new(value.to_string()).size(38.).color(GOLD));
        });
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process();
        if self.last_tick.elapsed() > Duration::from_secs(1) {
            self.last_tick = Instant::now();
            self.game = cotw_platform::game_pid().is_some();
        }
        for key in self
            .overlay
            .as_ref()
            .map(|o| o.hotkeys())
            .unwrap_or_default()
        {
            match key {
                8 => {
                    self.config.overlay.enabled = !self.config.overlay.enabled;
                    self.dirty = true;
                }
                9 => self.scan(),
                10 => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                _ => {}
            }
        }
        let before = serde_json::to_string(&self.config).unwrap_or_default();
        let old_demo = self.demo;
        if self.advanced {
            egui::SidePanel::left("navigation")
                .exact_width(212.)
                .show(ctx, |ui| {
                    ui.add_space(26.);
                    if ui.button("← Menu simple").clicked() {
                        self.advanced = false;
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                            620., 760.,
                        )));
                    }
                    ui.label(RichText::new("RARE HUNTER").size(23.).color(GOLD));
                    ui.small("THEHUNTER · CALL OF THE WILD");
                    ui.add_space(28.);
                    for (i, label) in [
                        "Tableau de bord",
                        "Animaux détectés",
                        "Réserves",
                        "Raretés & filtres",
                        "Silhouettes",
                        "Historique",
                        "Personnalisation",
                        "Paramètres",
                    ]
                    .iter()
                    .enumerate()
                    {
                        if ui.selectable_label(self.tab == i, *label).clicked() {
                            self.tab = i;
                        }
                    }
                    ui.add_space(28.);
                    ui.separator();
                    ui.checkbox(&mut self.demo, "Mode DEMO");
                    ui.small(if self.demo {
                        "Données fictives isolées"
                    } else {
                        "Populations réelles"
                    });
                    ui.label(if self.game {
                        "Jeu actif"
                    } else {
                        "Jeu arrêté / installation en cours"
                    });
                    ui.small(format!("v{}", env!("CARGO_PKG_VERSION")));
                    ui.small("Local · lecture seule");
                });
        }

        egui::TopBottomPanel::top("status").show(ctx, |ui| {
            if let Some(error) = &self.watch_error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if self.demo {
                        "DEMO"
                    } else {
                        "SAUVEGARDES LOCALES"
                    })
                    .color(GOLD),
                );
                if self.busy {
                    ui.spinner();
                    ui.label("Analyse en arrière-plan");
                }
                if let Some((notice, time)) = &self.notice
                    && time.elapsed() < Duration::from_secs(15)
                {
                    ui.colored_label(GOLD, notice);
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(18.);
                if !self.advanced {
                    self.simple_menu(ui);
                    return;
                }
                match self.tab {
                    0 => self.dashboard(ui),
                    1 => self.animals(ui),
                    2 => self.reserves(ui),
                    3 => self.filters(ui),
                    4 => self.library(ui),
                    5 => {
                        ui.heading("Historique local");
                        ui.small("Heures UTC · aucune donnée de démonstration enregistrée.");
                        if let Some(h) = &self.history {
                            match h.rows() {
                                Ok(rows) => {
                                    for row in rows {
                                        ui.label(row);
                                    }
                                }
                                Err(e) => {
                                    ui.label(e.to_string());
                                }
                            }
                        }
                    }
                    6 => self.appearance(ui),
                    _ => self.settings(ui),
                }
            });
        });
        let after = serde_json::to_string(&self.config).unwrap_or_default();
        if before != after || old_demo != self.demo {
            self.dirty = true;
        }
        if self.last_saved != after && self.config_writable {
            match config::save(&self.config_path, &self.config) {
                Ok(()) => self.last_saved = after,
                Err(e) => {
                    self.status = format!("Sauvegarde paramètres : {e}");
                    self.config_writable = false;
                }
            }
        }
        if self.dirty {
            self.build_frame(ctx);
        }
        let visible = self.config.overlay.enabled
            && self.frame.is_some()
            && (self.demo
                || !self.config.overlay.foreground_only
                || cotw_platform::game_foreground());
        if let Some(o) = &self.overlay {
            if visible {
                if let Some(img) = &self.frame
                    && let Err(e) = o.show(img, &self.config.overlay)
                {
                    self.status = format!("Overlay : {e}");
                }
            } else if self.overlay_visible {
                o.hide();
            }
        }
        self.overlay_visible = visible;
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use super::scan_status;

    #[test]
    fn missing_population_files_are_never_reported_as_success() {
        for stale in [false, true] {
            let status = scan_status(true, stale, None);
            assert!(status.contains("Aucun fichier"));
            assert!(!status.contains("Analyse terminée"));
        }
    }

    #[test]
    fn history_errors_survive_the_final_scan_status() {
        for read_errors in [false, true] {
            let status = scan_status(false, read_errors, Some("Historique : disque plein"));
            assert!(status.contains("Historique : disque plein"));
            if read_errors {
                assert!(status.contains("Erreur de lecture"));
            }
        }
    }
}

use crate::{counters::Counter, target::card};
#[cfg(any(test, debug_assertions))]
use cotw_rarity::Filter;
use cotw_runtime::config::{self, Config};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Clone, Default)]
pub struct Snapshot {
    pub completed: Arc<std::collections::BTreeSet<String>>,
    pub history_error: bool,
    pub counters: Arc<Vec<Counter>>,
    pub(crate) by_species: Arc<std::collections::BTreeMap<String, crate::counters::SpeciesCount>>,
    pub status: String,
    pub warning: Option<String>,
    pub target: Option<Arc<Vec<String>>>,
    pub total: Option<usize>,
    pub matched: usize,
    pub journal_status: String,
}
enum Request {
    Settings(Box<Config>),
    Scan,
    Stop,
}
pub struct Service {
    tx: mpsc::Sender<Request>,
    pub snapshot: Arc<Mutex<Snapshot>>,
    thread: Option<JoinHandle<()>>,
}
impl Service {
    pub fn start(initial: Config, writable: bool, path: PathBuf) -> Self {
        let (tx, rx) = mpsc::channel();
        let snapshot = Arc::new(Mutex::new(Snapshot::default()));
        let shared = Arc::clone(&snapshot);
        let thread = thread::spawn(move || {
            let reader = crate::live::Reader::open();
            let mut config = initial;
            let mut writable = writable;
            let mut state = Snapshot::default();
            let mut save_due = None;
            let mut scan_due = Instant::now();
            let mut last_status = String::new();
            let log_path = path.with_file_name("ingame.log");
            let mut journal = crate::records::Watcher::new();
            let ledger = path.with_file_name("recoltes.json");
            let mut population = None;
            let mut dirty = false;
            let mut revision = None;
            let mut retry = Instant::now();
            loop {
                if let Ok(reader) = &reader {
                    journal.update(reader, &ledger);
                    state.journal_status.clone_from(&journal.status);
                } else {
                    state.journal_status = "Récoltes automatiques · hors jeu".into();
                }
                let rev = crate::records::revision();
                if revision != Some(rev) || (state.history_error && Instant::now() >= retry) {
                    let done = crate::records::completed(&ledger);
                    state.history_error = done.is_err();
                    state.completed = Arc::new(done.unwrap_or_default());
                    revision = Some(rev);
                    retry = Instant::now() + Duration::from_secs(3);
                    dirty = true;
                }
                if Instant::now() >= scan_due {
                    population = Some(match &reader {
                        Ok(r) => r.population(),
                        Err(e) => Err(*e),
                    });
                    scan_due = Instant::now() + Duration::from_secs(2);
                    dirty = true;
                }
                if dirty && let Some(result) = &population {
                    state.update(result.as_ref().map(Vec::as_slice).map_err(|s| *s), &config);
                    if state.status != last_status {
                        crate::write_log(&log_path, &state.status);
                        last_status.clone_from(&state.status);
                    }
                    dirty = false;
                }
                state.target = if config.show_target_info {
                    reader
                        .as_ref()
                        .ok()
                        .and_then(|r| r.target())
                        .map(|t| Arc::new(card(t)))
                } else {
                    None
                };
                if writable && save_due.is_some_and(|due| Instant::now() >= due) {
                    save_due = None;
                    if let Err(error) = config::save(&path, &config) {
                        writable = false;
                        state.warning = Some(format!("Paramètres non enregistrés : {error}"));
                    }
                }
                #[cfg(debug_assertions)]
                if std::env::current_exe()
                    .ok()
                    .and_then(|p| p.file_name().map(|n| n == "dx11_host.exe"))
                    == Some(true)
                    && std::env::args_os().any(|a| a == "--preview")
                {
                    state.status = "Aperçu hors jeu · données fictives".to_owned();
                    state.total = Some(2961);
                    state.counters = Arc::new(
                        Filter::ALL
                            .into_iter()
                            .zip([1, 2, 9, 398, 1648, 237, 2, 8, 15, 300])
                            .map(|(category, count)| Counter {
                                category,
                                label: format!("×{count:02}"),
                            })
                            .collect(),
                    );
                    state.target = Some(Arc::new(
                        [
                            "ÉLAN · Femelle · Calme",
                            "Difficulté 1 Dérisoire · Classe 8",
                            "368.3 kg · Score 0.0 · Médaille possible —",
                            "Pelage estimé · brown · Commun",
                        ]
                        .map(str::to_owned)
                        .to_vec(),
                    ));
                }
                if let Ok(mut snapshot) = shared.lock() {
                    *snapshot = state.clone();
                }
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(Request::Stop) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Ok(Request::Settings(next)) => {
                        dirty = next.filters != config.filters
                            || next.species != config.species
                            || next.only_selected != config.only_selected
                            || next.hide_gold != config.hide_gold;
                        config = *next;
                        save_due = Some(Instant::now() + Duration::from_millis(300));
                    }
                    Ok(Request::Scan) => scan_due = Instant::now(),
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
            if writable && save_due.is_some() {
                let _ = config::save(&path, &config);
            }
        });
        Self {
            tx,
            snapshot,
            thread: Some(thread),
        }
    }
    pub fn settings(&self, config: &Config) {
        let _ = self.tx.send(Request::Settings(Box::new(config.clone())));
    }
    pub fn scan(&self) {
        let _ = self.tx.send(Request::Scan);
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.tx.send(Request::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_clears_the_previous_count_and_multi_filter_counts_once() {
        let a = cotw_core::Animal {
            species_hash: 0,
            species: Some("Whitetail Deer".into()),
            gender: Some(1),
            weight: Some(96.),
            score: Some(255.1),
            seed: Some(0),
            great_one: Some(false),
            confidence: cotw_core::Confidence::Potential,
            evidence: None,
            id: Some(12),
        };
        let mut state = Snapshot::default();
        let config = Config {
            filters: Filter::ALL.to_vec(),
            ..Default::default()
        };
        state.update(Ok(std::slice::from_ref(&a)), &config);
        assert_eq!(state.total, Some(1));
        assert_eq!(state.matched, 1);
        assert_eq!(state.counters[0].category, Filter::SuperRare);
        assert_eq!(state.counters[0].label, "×01");
        state.update(Ok(&vec![a; 123]), &config);
        assert_eq!(state.counters.len(), 1);
        assert_eq!(state.counters[0].label, "×123");
        let row = &state.by_species["Whitetail Deer"];
        assert_eq!((row.total, row.matched, row.unknown), (123, 123, 0));
        assert_eq!(row.categories.len(), 1);
        assert_eq!(row.categories[&Filter::SuperRare], 123);
        state.update(Err("hors partie"), &config);
        assert!(state.by_species.is_empty());
        assert!(state.counters.is_empty());
        assert_eq!(state.total, None);
        assert_eq!(state.matched, 0);
    }
    #[test]
    fn species_filters_only_affect_the_selected_subset() {
        let deer = cotw_core::Animal {
            species_hash: 0,
            species: Some("Whitetail Deer".into()),
            gender: Some(1),
            seed: Some(0),
            weight: Some(90.),
            score: Some(220.),
            id: Some(1),
            confidence: cotw_core::Confidence::Potential,
            evidence: None,
            great_one: Some(false),
        };
        let mut moose = deer.clone();
        moose.species = Some("Moose".into());
        moose.id = Some(2);
        let animals = [deer, moose];
        let mut state = Snapshot::default();
        let mut cfg = Config {
            filters: Filter::ALL.to_vec(),
            ..Default::default()
        };
        cfg.species.insert("Whitetail Deer".into());
        state.update(Ok(&animals), &cfg);
        assert_eq!(state.total, Some(2));
        assert_eq!(state.by_species["Whitetail Deer"].matched, 0);
        assert_eq!(state.matched, 1);
        cfg.only_selected = true;
        state.update(Ok(&animals), &cfg);
        assert_eq!(state.by_species["Whitetail Deer"].matched, 1);
        assert_eq!(state.by_species["Moose"].matched, 0);
        cfg.hide_gold = true;
        Arc::make_mut(&mut state.completed).insert("Whitetail Deer".into());
        state.update(Ok(&animals), &cfg);
        assert_eq!(state.total, Some(2));
        assert!(state.counters.is_empty());
        state.completed = Arc::default();
        state.update(Ok(&animals), &cfg);
        assert_eq!(state.matched, 1);
    }
    #[test]
    fn closing_immediately_flushes_pending_settings_and_stops_workers() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "cotw-ingame-settings-{}-{unique}",
            std::process::id()
        ));
        let path = dir.join("config.json");
        let service = Service::start(Config::default(), true, path.clone());
        let next = Config {
            show_target_info: true,
            filters: vec![Filter::Rare],
            ..Default::default()
        };
        service.settings(&next);
        drop(service);
        let saved = config::load(&path).expect("settings saved before unload");
        assert!(saved.show_target_info);
        assert_eq!(saved.filters, vec![Filter::Rare]);
        std::fs::remove_file(path).expect("temporary config");
        let log = dir.join("ingame.log");
        assert!(
            std::fs::read_to_string(&log)
                .unwrap()
                .contains("réservée à COTW")
        );
        std::fs::remove_file(log).expect("temporary log");
        std::fs::remove_dir(dir).expect("temporary directory");
    }
}

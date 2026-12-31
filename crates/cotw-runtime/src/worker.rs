use cotw_core::Population;
use notify::{EventKind, RecursiveMode, Watcher};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
pub enum Command {
    Scan(PathBuf),
    Stop,
}
pub enum Event {
    Watching {
        profile: PathBuf,
    },
    Start {
        profile: PathBuf,
    },
    Result {
        profile: PathBuf,
        results: Vec<(u32, Result<Population, String>)>,
        elapsed: Duration,
    },
    Error {
        profile: Option<PathBuf>,
        message: String,
    },
}
impl Event {
    pub fn belongs_to(&self, current: &Path) -> bool {
        match self {
            Self::Watching { profile } | Self::Start { profile } | Self::Result { profile, .. } => {
                profile == current
            }
            Self::Error { profile, .. } => profile.as_deref().is_none_or(|p| p == current),
        }
    }
}
fn population_changed(event: &notify::Event, profile: &Path) -> bool {
    if profile.as_os_str().is_empty() {
        return false;
    }
    if event.need_rescan() {
        return true;
    }
    if matches!(event.kind, EventKind::Access(_))
        || matches!(
            event.kind,
            EventKind::Modify(notify::event::ModifyKind::Metadata(
                notify::event::MetadataKind::AccessTime
            ))
        )
    {
        return false;
    }
    event.paths.iter().any(|p| {
        p.parent() == Some(profile)
            && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                n.strip_prefix("animal_population_")
                    .is_some_and(|id| id.parse::<u32>().is_ok())
            })
    })
}
pub struct Worker {
    pub tx: Sender<Command>,
    pub rx: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}
impl Default for Worker {
    fn default() -> Self {
        Self::new()
    }
}
impl Worker {
    pub fn new() -> Self {
        let (tx, cmd) = mpsc::channel();
        let (result, rx) = mpsc::channel();
        let thread = thread::spawn(move || {
            let (events, evrx) = mpsc::channel();
            let mut watcher =
                match notify::recommended_watcher(move |r: notify::Result<notify::Event>| {
                    let _ = events.send(r);
                }) {
                    Ok(w) => Some(w),
                    Err(e) => {
                        let _ = result.send(Event::Error {
                            profile: None,
                            message: format!("Surveillance indisponible : {e}"),
                        });
                        None
                    }
                };
            let mut profile = PathBuf::new();
            let mut due = None;
            loop {
                match cmd.recv_timeout(Duration::from_millis(100)) {
                    Ok(Command::Stop) => break,
                    Ok(Command::Scan(p)) => {
                        if let Some(w) = &mut watcher {
                            if !profile.as_os_str().is_empty() {
                                let _ = w.unwatch(&profile);
                            }
                            if !p.as_os_str().is_empty() {
                                let event = match w.watch(&p, RecursiveMode::NonRecursive) {
                                    Ok(()) => Event::Watching { profile: p.clone() },
                                    Err(e) => Event::Error {
                                        profile: Some(p.clone()),
                                        message: format!("Surveillance : {e}"),
                                    },
                                };
                                let _ = result.send(event);
                            }
                        }
                        profile = p;
                        due = (!profile.as_os_str().is_empty()).then(Instant::now);
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                for event in evrx.try_iter() {
                    match event {
                        Ok(e) if population_changed(&e, &profile) => {
                            due = Some(Instant::now() + Duration::from_millis(700))
                        }
                        Err(e) => {
                            let _ = result.send(Event::Error {
                                profile: Some(profile.clone()),
                                message: format!("Surveillance : {e}"),
                            });
                        }
                        _ => {}
                    }
                }
                if due.is_some_and(|t| Instant::now() >= t) && !profile.as_os_str().is_empty() {
                    due = None;
                    let start = Instant::now();
                    let _ = result.send(Event::Start {
                        profile: profile.clone(),
                    });
                    let mut results = Vec::new();
                    for (id, path) in cotw_platform::population_files(&profile) {
                        let mut parsed = Err("Lecture non effectuée".to_owned());
                        for attempt in 0..3 {
                            parsed = cotw_parser::read(&path, id).map_err(|e| e.to_string());
                            // A second snapshot must match; never publish a partially written save.
                            if let Ok(p) = &parsed {
                                match cotw_parser::read(&path, id) {
                                    Ok(check) if check.fingerprint == p.fingerprint => break,
                                    _ => {
                                        parsed =
                                            Err("Sauvegarde modifiée pendant la lecture".into())
                                    }
                                }
                            }
                            if attempt < 2 {
                                thread::sleep(Duration::from_millis(200));
                            }
                        }
                        results.push((id, parsed));
                    }
                    if result
                        .send(Event::Result {
                            profile: profile.clone(),
                            results,
                            elapsed: start.elapsed(),
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        });
        Self {
            tx,
            rx,
            thread: Some(thread),
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Stop);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{
        AccessKind, CreateKind, DataChange, Flag, ModifyKind, RemoveKind, RenameMode,
    };

    #[test]
    fn reads_and_access_times_do_not_trigger_scans() {
        for kind in [
            EventKind::Access(AccessKind::Read),
            EventKind::Modify(ModifyKind::Metadata(
                notify::event::MetadataKind::AccessTime,
            )),
        ] {
            let event =
                notify::Event::new(kind).add_path(PathBuf::from("profile/animal_population_1"));
            assert!(!population_changed(&event, Path::new("profile")));
        }
    }

    #[test]
    fn population_writes_creates_removals_and_renames_trigger_scans() {
        for kind in [
            EventKind::Create(CreateKind::File),
            EventKind::Modify(ModifyKind::Data(DataChange::Content)),
            EventKind::Remove(RemoveKind::File),
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
            EventKind::Any,
        ] {
            let event =
                notify::Event::new(kind).add_path(PathBuf::from("profile/animal_population_1"));
            assert!(population_changed(&event, Path::new("profile")));
        }
    }

    #[test]
    fn unrelated_paths_and_backups_do_not_trigger_scans() {
        for path in [
            "previous/animal_population_1",
            "profile/animal_population_1.bak",
            "profile/animal_population_invalid",
            "profile/config.json",
        ] {
            let event = notify::Event::new(EventKind::Any).add_path(PathBuf::from(path));
            assert!(!population_changed(&event, Path::new("profile")));
        }
    }

    #[test]
    fn lost_events_trigger_rescan_only_for_an_active_profile() {
        let event = notify::Event::new(EventKind::Other).set_flag(Flag::Rescan);
        assert!(population_changed(&event, Path::new("profile")));
        assert!(!population_changed(&event, Path::new("")));
    }

    #[test]
    fn all_profile_events_are_filtered_after_switching_profiles() {
        let old = PathBuf::from("old");
        for event in [
            Event::Watching {
                profile: old.clone(),
            },
            Event::Start {
                profile: old.clone(),
            },
            Event::Error {
                profile: Some(old.clone()),
                message: "error".into(),
            },
            Event::Result {
                profile: old.clone(),
                results: vec![],
                elapsed: Duration::ZERO,
            },
        ] {
            assert!(event.belongs_to(&old));
            assert!(!event.belongs_to(Path::new("new")));
        }
        assert!(
            Event::Error {
                profile: None,
                message: "global".into()
            }
            .belongs_to(Path::new("new"))
        );
    }

    #[test]
    fn empty_profile_reports_an_empty_result_and_worker_stops() {
        let dir = std::env::temp_dir().join(format!("cotw-empty-profile-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temporary profile");
        let worker = Worker::new();
        worker
            .tx
            .send(Command::Scan(dir.clone()))
            .expect("scan command");
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let event = worker
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("scan result before timeout");
            if let Event::Result {
                profile, results, ..
            } = event
            {
                assert_eq!(profile, dir);
                assert!(results.is_empty());
                break;
            }
        }
        drop(worker);
        std::fs::remove_dir(&dir).expect("remove temporary profile");
    }
}

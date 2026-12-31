//! Observe the solo hunting log even when both overlay menus are closed.
use super::{ACCESS, Book, CHANGE, Ordering, Path, names::Labels, record_catalogue};
use crate::live::Reader;
use cotw_parser::HarvestEntry;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
pub(crate) struct Watcher {
    since: u64,
    seen: BTreeSet<String>,
    previous: BTreeMap<String, Option<u32>>,
    initialized: bool,
    labels: Option<Labels>,
    next: Instant,
    pub status: String,
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn key(e: &HarvestEntry) -> String {
    // The score field may have a different representation on disk. A delayed
    // file flush must never award the same harvest a second time.
    format!(
        "{}-{:08x}-{:08x}-{:08x}",
        e.timestamp, e.species, e.coat, e.region
    )
}
impl Watcher {
    pub fn new() -> Self {
        Self {
            since: now(),
            seen: BTreeSet::new(),
            previous: BTreeMap::new(),
            initialized: false,
            labels: None,
            next: Instant::now(),
            status: String::new(),
        }
    }
    fn pending(&mut self, rows: &[HarvestEntry], time: u64) -> Vec<HarvestEntry> {
        let mut current = BTreeMap::new();
        for row in rows.iter().filter(|row| row.valid()) {
            current
                .entry(key(row))
                .and_modify(|rank| {
                    if *rank != Some(row.rank) {
                        *rank = None;
                    }
                })
                .or_insert(Some(row.rank));
        }
        if !self.initialized {
            self.initialized = true;
            self.seen.extend(current.keys().cloned());
        }
        let mut pending = Vec::new();
        let mut queued = BTreeSet::new();
        for row in rows {
            let id = key(row);
            if row.valid()
                && (self.since..=time + 2).contains(&(row.timestamp as u64))
                && self.previous.get(&id) == Some(&Some(row.rank))
                && current.get(&id) == Some(&Some(row.rank))
                && !self.seen.contains(&id)
                && queued.insert(id)
            {
                pending.push(*row);
            }
        }
        self.previous = current;
        pending.sort_by_key(|row| row.timestamp);
        pending
    }
    fn store(&mut self, rows: &[HarvestEntry], path: &Path) -> Result<usize, String> {
        if rows.is_empty() {
            return Ok(0);
        }
        if self.labels.is_none() {
            self.labels = Labels::installed();
        }
        let labels = self
            .labels
            .as_mut()
            .ok_or("Libellés du jeu indisponibles")?;
        let catalogue = record_catalogue();
        let _lock = ACCESS.lock().map_err(|_| "Historique occupé")?;
        let mut book = Book::load(path)?;
        let before = book.entries.len();
        for e in rows {
            let id = key(e);
            if !book.entries.iter().any(|h| h.origin.as_ref() == Some(&id)) {
                book.entries.push(labels.convert(e, &catalogue, id)?);
            }
        }
        let n = book.entries.len() - before;
        if n > 0 {
            book.save(path)?;
            CHANGE.fetch_add(1, Ordering::Release);
        }
        self.seen.extend(rows.iter().map(key));
        Ok(n)
    }
    fn poll(&mut self, r: &Reader, path: &Path) -> Result<String, String> {
        r.check_solo()
            .map_err(|_| "Récoltes en attente d’une partie solo")?;
        let (source, rows) = match r.journal() {
            Ok(rows) => ("en direct", rows),
            Err(reason) => {
                r.check_solo().map_err(|_| "Journal solo indisponible")?;
                let rows = fallback()
                    .map_err(|_| format!("{reason} · journal de secours indisponible"))?;
                ("fichier de secours", rows)
            }
        };
        let pending = self.pending(&rows, now());
        let n = self.store(&pending, path)?;
        if n > 0 {
            crate::log(&format!("Récoltes enregistrées · {n}"));
        }
        Ok(format!(
            "Récoltes automatiques · {source} · {} lignes lues",
            rows.len()
        ))
    }
    pub fn update(&mut self, r: &Reader, path: &Path) {
        if Instant::now() < self.next {
            return;
        }
        self.next = Instant::now() + Duration::from_millis(750);
        let status = self
            .poll(r, path)
            .unwrap_or_else(|e| format!("Récoltes en attente · {e}"));
        if self.status != status {
            crate::log(&status);
            self.status = status;
        }
    }
}
fn fallback() -> Result<Vec<HarvestEntry>, ()> {
    let files: Vec<_> = cotw_platform::profiles()
        .into_iter()
        .map(|dir| dir.join("hunting_log_adf"))
        .filter(|p| p.is_file())
        .collect();
    let [path] = files.as_slice() else {
        return Err(());
    };
    let stat = fs::symlink_metadata(path).map_err(|_| ())?;
    if !stat.is_file() || stat.len() > 2 * 1024 * 1024 {
        return Err(());
    }
    let bytes = fs::read(path).map_err(|_| ())?;
    cotw_parser::hunting_log(&bytes).map_err(|_| ())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wait_for_the_same_medal_twice_even_when_switching_sources() {
        let mut watcher = Watcher::new();
        let t = watcher.since;
        watcher.pending(&[], t);
        let mut row = HarvestEntry {
            species: 1,
            score_bits: 0,
            rank: 0,
            coat: 1,
            timestamp: t as u32,
            region: 2,
        };
        assert!(watcher.pending(&[row], t).is_empty());
        row.rank = 2;
        assert!(watcher.pending(&[row], t).is_empty());
        assert_eq!(watcher.pending(&[row], t), vec![row]);
    }
    #[test]
    fn ignore_old_rows_and_register_after_confirmation_even_if_score_changes() {
        let mut w = Watcher::new();
        let mut row = HarvestEntry {
            species: 1,
            score_bits: 0,
            rank: 2,
            coat: 2,
            timestamp: w.since as u32,
            region: 1,
        };
        assert!(w.pending(&[row], now()).is_empty());
        assert!(w.pending(&[row], now()).is_empty());
        row.timestamp += 1;
        assert!(w.pending(&[row], now()).is_empty());
        row.score_bits = 5.0f32.to_bits();
        assert_eq!(w.pending(&[row, row], now()), vec![row]);
        w.seen.insert(key(&row));
        assert!(w.pending(&[], now()).is_empty());
        assert!(w.pending(&[row], now()).is_empty());
        assert!(w.pending(&[row], now()).is_empty());
    }
    #[test]
    fn installed_log_and_dictionary_when_requested() {
        let Some(dir) = std::env::var_os("COTW_TEST_ARCHIVE_DIR") else {
            return;
        };
        let mut labels = Labels::open(Path::new(&dir)).unwrap();
        let rows = fallback().unwrap();
        let species = record_catalogue();
        for row in &rows {
            let result = labels.convert(row, &species, key(row)).unwrap();
            assert!(!result.species.is_empty());
            if std::env::var_os("COTW_TEST_RANKS").is_some() {
                println!(
                    "{} | rang {} | score {:.2} | {:?}",
                    result.species,
                    row.rank,
                    f32::from_bits(row.score_bits),
                    result.medal
                );
            }
        }
        println!("Journal vérifié · {} entrées", rows.len());
        // Isolated ledger, with synthetic events. Never copy the player's history.
        let dir = std::env::temp_dir().join(format!(
            "cotw-ledger-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("test.json");
        let mut watcher = Watcher::new();
        watcher.labels = Some(labels);
        let entries = [2, 1, 0, 5].map(|rank| HarvestEntry {
            species: 0x430803d2,
            rank,
            timestamp: watcher.since as u32 + rank,
            score_bits: 0,
            coat: 0,
            region: 1,
        });
        let unknown = HarvestEntry {
            species: u32::MAX,
            rank: 3,
            ..entries[0]
        };
        assert_eq!(watcher.store(&[unknown, entries[0]], &path).unwrap(), 2);
        assert_eq!(Book::load(&path).unwrap().progress(), [0, 0]);
        assert_eq!(watcher.store(&entries, &path).unwrap(), 3);
        assert_eq!(watcher.store(&entries, &path).unwrap(), 0);
        let book = Book::load(&path).unwrap();
        assert_eq!(book.entries.len(), 5);
        assert_eq!(book.best().len(), 2);
        assert_eq!(book.progress(), [3, 1]);
        assert_eq!(
            Book::load(&path.with_extension("bak"))
                .unwrap()
                .entries
                .len(),
            2
        );
        fs::remove_file(path.with_extension("bak")).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

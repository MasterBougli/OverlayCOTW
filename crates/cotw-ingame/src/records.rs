//! Personal harvest log. Never infer a final medal from a live score or a disappearance.
use super::{imgui, short_label};
mod challenges;
mod collect;
mod menu;
mod names;
#[cfg(test)]
mod tests;
mod views;
pub(crate) use collect::Watcher;
pub use menu::Menu;
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};
static ACCESS: Mutex<()> = Mutex::new(());
static CHANGE: AtomicU64 = AtomicU64::new(0);
use cotw_rarity::{Filter, SpeciesRecords, record_catalogue};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const MEDALS: [Option<Filter>; 6] = [
    None,
    Some(Filter::Bronze),
    Some(Filter::Silver),
    Some(Filter::Gold),
    Some(Filter::Diamond),
    Some(Filter::GreatOne),
];
fn label(f: Option<Filter>) -> &'static str {
    match f {
        Some(Filter::GreatOne) => "Great One",
        Some(v) => short_label(v),
        None => "—",
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Harvest {
    species: String,
    medal: Option<Filter>,
    coat: Option<(String, Filter)>,
    timestamp: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    raw_coat: Option<String>,
}
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    entries: Vec<Harvest>,
    start: usize,
    goals: [i32; 2],
}
#[derive(Default)]
struct Best {
    unknown_coat: Option<String>,
    count: usize,
    medal: Option<Filter>,
    coat: Option<(String, Filter)>,
}
impl Book {
    fn load(path: &Path) -> Result<Self, String> {
        let raw = match fs::read(path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        let book: Self = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        if book.start > book.entries.len()
            || book
                .entries
                .iter()
                .any(|e| !MEDALS.contains(&e.medal) || e.species.is_empty())
            || book.goals.iter().any(|n| !(0..=99999).contains(n))
        {
            return Err("Historique incohérent".into());
        }
        Ok(book)
    }
    fn save(&self, path: &Path) -> Result<(), String> {
        let raw = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("tmp");
        let write = || -> std::io::Result<()> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&tmp, raw)?;
            if path.exists() {
                fs::copy(path, path.with_extension("bak"))?;
            }
            fs::rename(tmp, path)
        };
        write().map_err(|e| e.to_string())
    }
    fn best(&self) -> BTreeMap<String, Best> {
        let mut rows = BTreeMap::<String, Best>::new();
        for entry in &self.entries {
            let name = cotw_rarity::catalogue_name(&entry.species).unwrap_or(&entry.species);
            let row = rows.entry(name.to_owned()).or_default();
            row.count += 1;
            if entry.coat.is_none() && entry.raw_coat.is_some() {
                row.unknown_coat.clone_from(&entry.raw_coat);
            }
            // Catalogue filters are ordered from highest rarity to lowest.
            if let Some(m) = entry.medal
                && row.medal.is_none_or(|old| m < old)
            {
                row.medal = Some(m);
            }
            if let Some((_, f)) = &entry.coat
                && row.coat.as_ref().is_none_or(|(_, old)| f < old)
            {
                row.coat.clone_from(&entry.coat);
            }
        }
        rows
    }
}

pub(crate) fn revision() -> u64 {
    CHANGE.load(Ordering::Acquire)
}
pub(crate) fn completed(path: &Path) -> Result<std::collections::BTreeSet<String>, String> {
    let _guard = ACCESS.lock().map_err(|_| "Historique occupé")?;
    Book::load(path).map(|book| book.completed())
}

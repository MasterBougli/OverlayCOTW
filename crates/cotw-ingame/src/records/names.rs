//! Resolve only species and coat labels in the installed game's English index.
//! Neither game archives nor localized strings are distributed with Rare Hunter.
use super::*;
use cotw_parser::HarvestEntry;
use std::io::{Read, Seek, SeekFrom};

fn number(data: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(i..i + 4)?.try_into().ok()?) as usize)
}
pub(super) struct Labels {
    pairs: Vec<u8>,
    archive: fs::File,
    text: u64,
    length: usize,
}
impl Labels {
    pub fn installed() -> Option<Self> {
        let dir = std::env::current_exe()
            .ok()?
            .parent()?
            .join("archives_win64");
        Self::open(&dir)
    }
    pub fn open(dir: &Path) -> Option<Self> {
        // TAB v3 resource ID for settings/hp_settings/string_ids.stringlookup.
        let tab = fs::read(dir.join("game75.tab")).ok()?;
        if tab.get(..8)? != b"TAB\0\x02\0\x01\0" {
            return None;
        }
        let entry = tab
            .get(12..)?
            .as_chunks::<12>()
            .0
            .iter()
            .find(|&e| number(e, 0) == Some(0xb8d20a3c))?;
        let start = number(entry, 4)? as u64;
        let size = number(entry, 8)?;
        let mut archive = fs::File::open(dir.join("game75.arc")).ok()?;
        if !(192..=64 * 1024 * 1024).contains(&size)
            || start + size as u64 > archive.metadata().ok()?.len()
        {
            return None;
        }
        let mut read = |offset: usize, n: usize| -> Option<Vec<u8>> {
            if offset.checked_add(n)? > size {
                return None;
            }
            archive.seek(SeekFrom::Start(start + offset as u64)).ok()?;
            let mut out = vec![0; n];
            archive.read_exact(&mut out).ok()?;
            Some(out)
        };
        let header = read(0, 44)?;
        if header.get(..4)? != b" FDA" || number(&header, 4)? != 4 || number(&header, 40)? != size {
            return None;
        }
        let root = number(&read(number(&header, 12)?, 24)?, 8)?;
        let block = read(root, 32)?;
        let lang = read(root + number(&block, 0)?, 32)?;
        let n = number(&lang, 8)?;
        if !(1..=100_000).contains(&n) {
            return None;
        }
        let pairs = read(root + number(&lang, 0)?, n * 8)?;
        let offset = root + number(&block, 16)?;
        let length = number(&block, 24)?;
        if offset + length > size {
            return None;
        }
        let mut labels = Self {
            pairs,
            archive,
            text: start + offset as u64,
            length,
        };
        (labels
            .get(0x430803d2)?
            .eq_ignore_ascii_case("whitetail deer"))
        .then_some(labels)
    }
    fn get(&mut self, hash: u32) -> Option<String> {
        let pairs = self.pairs.as_chunks::<8>().0;
        let index = pairs
            .binary_search_by_key(&hash, |v| u32::from_le_bytes([v[0], v[1], v[2], v[3]]))
            .ok()?;
        let offset = number(&pairs[index], 4)?;
        let n = self.length.checked_sub(offset)?.min(128);
        self.archive
            .seek(SeekFrom::Start(self.text + offset as u64))
            .ok()?;
        let mut data = [0; 128];
        self.archive.read_exact(&mut data[..n]).ok()?;
        let s = std::str::from_utf8(&data[..data[..n].iter().position(|v| *v == 0)?]).ok()?;
        (!s.is_empty() && !s.chars().any(char::is_control)).then(|| s.to_owned())
    }
    pub fn convert(
        &mut self,
        entry: &HarvestEntry,
        species: &[SpeciesRecords],
        origin: String,
    ) -> Result<Harvest, String> {
        // A new DLC's missing label must not block other confirmed harvests.
        let raw = self
            .get(entry.species)
            .unwrap_or_else(|| format!("Espèce #{:08x}", entry.species));
        let title = raw
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                format!(
                    "{}{}",
                    chars.next().unwrap_or_default(),
                    chars.as_str().to_lowercase()
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let info = cotw_rarity::catalogue_name(&raw)
            .and_then(|name| species.iter().find(|s| s.name == name));
        let name = info.map_or(title, |s| s.name.clone());
        let coat = self.get(entry.coat);
        let medal = journal_medal(entry.rank)?;
        let grade = info.zip(coat.as_ref()).and_then(|(s, label)| {
            let key = normalize(label);
            let mut grades = s.coats.iter().filter_map(|(name, grade)| {
                let (group, fur) = name.split_once(" · ")?;
                ((group == "GO") == (medal == Some(Filter::GreatOne)) && normalize(fur) == key)
                    .then_some(*grade)
            });
            let first = grades.next()?;
            grades.all(|g| g == first).then_some(first)
        });
        Ok(Harvest {
            species: name,
            medal,
            coat: coat.as_ref().zip(grade).map(|(s, g)| (s.to_owned(), g)),
            raw_coat: coat,
            timestamp: entry.timestamp.into(),
            origin: Some(origin),
        })
    }
}
// The journal's TrophyScore is an enum, independent of trophy points and filter order.
fn journal_medal(rank: u32) -> Result<Option<Filter>, String> {
    Ok(match rank {
        0 => Some(Filter::Diamond),
        1 => Some(Filter::Gold),
        2 => Some(Filter::Silver),
        3 => Some(Filter::Bronze),
        4 => None,
        5 => Some(Filter::GreatOne),
        _ => return Err("Rang du journal inconnu".to_owned()),
    })
}
#[test]
fn medals_match_codex_and_exclude_silver_from_gold() {
    use Filter::{Bronze, Diamond, Gold, GreatOne, Silver};
    let ranks = [2, 2, 3, 3, 3, 4, 3, 2, 2, 3, 3, 3, 1, 1, 1, 1, 1, 1, 1, 1];
    let actual = ranks.map(|r| journal_medal(r).unwrap());
    assert_eq!(actual[0], Some(Silver));
    for (medal, count) in [
        (Some(Silver), 4),
        (Some(Bronze), 7),
        (None, 1),
        (Some(Gold), 8),
    ] {
        assert_eq!(actual.iter().filter(|&&m| m == medal).count(), count);
    }
    assert_eq!(journal_medal(0).unwrap(), Some(Diamond));
    assert_eq!(journal_medal(5).unwrap(), Some(GreatOne));
    assert!(journal_medal(6).is_err());
}
fn normalize(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

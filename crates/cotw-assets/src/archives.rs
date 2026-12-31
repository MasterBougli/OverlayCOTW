//! Read-only TAB v3 index reader, based on DECA ff_arc_tab.py (MIT).
use std::{io::Read, path::Path};
#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub name_hash: u32,
    pub offset: u64,
    pub stored_size: u64,
}
pub fn parse_tab_v3(b: &[u8], arc_size: u64) -> Result<Vec<ArchiveEntry>, String> {
    fn u32_at(b: &[u8], p: usize) -> Result<u32, String> {
        Ok(u32::from_le_bytes(
            b.get(p..p + 4)
                .ok_or("Index tronqué")?
                .try_into()
                .map_err(|_| "Entier tronqué")?,
        ))
    }
    if b.len() < 12 || b.len() > 16 * 1024 * 1024 || b.get(..8) != Some(b"TAB\0\x02\0\x01\0") {
        return Err("En-tête TAB v3 non reconnu".into());
    }
    if ![2048, 4096].contains(&u32_at(b, 8)?) || !(b.len() - 12).is_multiple_of(12) {
        return Err("Disposition TAB v3 non reconnue".into());
    }
    let mut entries = Vec::new();
    for p in (12..b.len()).step_by(12) {
        let e = ArchiveEntry {
            name_hash: u32_at(b, p)?,
            offset: u64::from(u32_at(b, p + 4)?),
            stored_size: u64::from(u32_at(b, p + 8)?),
        };
        if e.offset
            .checked_add(e.stored_size)
            .is_none_or(|end| end > arc_size)
        {
            return Err("Entrée hors archive ARC".into());
        }
        entries.push(e);
    }
    Ok(entries)
}
pub fn read_tab_v3(tab: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let arc = tab.with_extension("arc");
    let size = std::fs::metadata(&arc)
        .map_err(|e| format!("{} : {e}", arc.display()))?
        .len();
    let mut b = Vec::new();
    std::fs::File::open(tab)
        .map_err(|e| e.to_string())?
        .take(16 * 1024 * 1024 + 1)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    parse_tab_v3(&b, size)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut b = b"TAB\0\x02\0\x01\0".to_vec();
        for n in [4096u32, 123, 0, 4] {
            b.extend_from_slice(&n.to_le_bytes());
        }
        b
    }
    #[test]
    fn bounds_checked() {
        assert_eq!(parse_tab_v3(&fixture(), 4).expect("index").len(), 1);
        assert!(parse_tab_v3(&fixture(), 3).is_err());
    }
    #[test]
    fn truncation_rejected() {
        let b = fixture();
        for n in 0..b.len() {
            if n != 12 {
                assert!(parse_tab_v3(&b[..n], 4).is_err());
            }
        }
    }
    #[test]
    fn installed_indexes_read_only() {
        let Ok(dir) = std::env::var("COTW_TEST_ARCHIVE_DIR") else {
            return;
        };
        let mut count = 0;
        for e in std::fs::read_dir(dir).expect("archives").flatten() {
            if e.path().extension().is_some_and(|s| s == "tab") {
                let before = std::fs::read(e.path()).expect("read");
                read_tab_v3(&e.path()).expect("index TAB v3 local");
                assert_eq!(before, std::fs::read(e.path()).expect("read after"));
                count += 1;
            }
        }
        assert!(count > 0);
    }
}

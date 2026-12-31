//! Read-only SAVE / self-describing ADF v4 reader. See docs/save_format.md.
use cotw_core::{Animal, Confidence, Population, species_name};
use flate2::{Decompress, FlushDecompress, Status};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Read, path::Path};

const LIMIT: usize = 64 * 1024 * 1024;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Lecture : {0}")]
    Io(#[from] std::io::Error),
    #[error("Format refusé : {0}")]
    Format(String),
}
type Result<T> = std::result::Result<T, Error>;
fn bad(s: impl Into<String>) -> Error {
    Error::Format(s.into())
}
fn bytes(b: &[u8], o: usize, n: usize) -> Result<&[u8]> {
    b.get(o..o.checked_add(n).ok_or_else(|| bad("débordement"))?)
        .ok_or_else(|| bad(format!("données tronquées à {o} (+{n})")))
}
fn u32_at(b: &[u8], o: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes(b, o, 4)?.try_into().map_err(|_| bad("u32"))?,
    ))
}
fn num(b: &[u8], o: usize) -> Result<usize> {
    Ok(u32_at(b, o)? as usize)
}
#[derive(Debug, Clone)]
struct Field {
    name: String,
    hash: u32,
    offset: usize,
}
#[derive(Debug)]
struct Def {
    kind: u32,
    size: usize,
    name: String,
    element: u32,
    fields: Vec<Field>,
}
struct Doc<'a> {
    b: &'a [u8],
    defs: BTreeMap<u32, Def>,
    root: u32,
    base: usize,
    data_end: usize,
}
#[derive(Clone, Copy)]
struct Object {
    hash: u32,
    pos: usize,
}
impl<'a> Doc<'a> {
    fn new(b: &'a [u8]) -> Result<Self> {
        if u32_at(b, 0)? != 0x41444620 || u32_at(b, 4)? != 4 {
            return Err(bad("ADF v4 attendu"));
        }
        if num(b, 40)? != b.len() {
            return Err(bad("taille ADF incohérente"));
        }
        let inst = num(b, 12)?;
        let defs_off = num(b, 20)?;
        let names_off = num(b, 36)?;
        if !(64 <= inst && inst < defs_off && defs_off <= names_off && names_off < b.len())
            || (defs_off - inst) % 24 != 0
        {
            return Err(bad("tables ADF invalides"));
        }
        let count = num(b, 32)?;
        if count == 0 || count > 16384 {
            return Err(bad("nombre de noms"));
        }
        let lens = bytes(b, names_off, count)?;
        let mut cursor = names_off + count;
        let mut names = Vec::new();
        for len in lens {
            let n = *len as usize;
            let name = bytes(b, cursor, n)?;
            if bytes(b, cursor + n, 1)? != [0] {
                return Err(bad("nom sans terminateur"));
            }
            names.push(String::from_utf8_lossy(name).to_string());
            cursor += n + 1;
        }
        if cursor != b.len() {
            return Err(bad("fin du dictionnaire ADF"));
        }
        let name = |i: usize| -> Result<String> {
            names.get(i).cloned().ok_or_else(|| bad("index de nom"))
        };
        let count = num(b, 16)?;
        if count == 0 || count > 4096 {
            return Err(bad("nombre de définitions"));
        }
        let mut defs = BTreeMap::new();
        cursor = defs_off;
        for _ in 0..count {
            if cursor + 40 > names_off {
                return Err(bad("définition hors table"));
            }
            let kind = u32_at(b, cursor)?;
            let size = num(b, cursor + 4)?;
            let hash = u32_at(b, cursor + 12)?;
            let n = name(num(b, cursor + 16)?)?;
            let element = u32_at(b, cursor + 28)?;
            let fc = if kind == 1 { num(b, cursor + 36)? } else { 0 };
            if size > LIMIT || fc > 1024 || ![1, 2, 3, 4, 5, 7].contains(&kind) {
                return Err(bad("définition inconnue"));
            }
            cursor += 40;
            let mut fields = Vec::new();
            for _ in 0..fc {
                if cursor + 32 > names_off {
                    return Err(bad("champ hors table"));
                }
                let f = Field {
                    name: name(num(b, cursor)?)?,
                    hash: u32_at(b, cursor + 8)?,
                    offset: (u32_at(b, cursor + 16)? & 0x00ff_ffff) as usize,
                };
                if f.offset >= size {
                    return Err(bad("champ hors structure"));
                }
                fields.push(f);
                cursor += 32;
            }
            if defs
                .insert(
                    hash,
                    Def {
                        kind,
                        size,
                        name: n,
                        element,
                        fields,
                    },
                )
                .is_some()
            {
                return Err(bad("type dupliqué"));
            }
        }
        if cursor != names_off {
            return Err(bad("taille table définitions"));
        }
        let root = u32_at(b, inst + 4)?;
        let base = num(b, inst + 8)?;
        let root_size = num(b, inst + 12)?;
        if base < 64 || base.checked_add(root_size).is_none_or(|e| e > inst) {
            return Err(bad("instance hors données"));
        }
        let d = Self {
            b,
            defs,
            root,
            base,
            data_end: inst,
        };
        d.structure(Object {
            hash: root,
            pos: base,
        })?;
        Ok(d)
    }
    fn structure(&self, obj: Object) -> Result<&Def> {
        let d = self
            .defs
            .get(&obj.hash)
            .ok_or_else(|| bad("type de structure inconnu"))?;
        if d.kind != 1
            || obj.pos < self.base
            || obj
                .pos
                .checked_add(d.size)
                .is_none_or(|e| e > self.data_end)
        {
            return Err(bad("structure hors instance"));
        }
        Ok(d)
    }
    fn field(&self, obj: Object, key: &str) -> Result<Option<(Field, usize)>> {
        let d = self.structure(obj)?;
        Ok(d.fields
            .iter()
            .find(|f| f.name == key)
            .map(|f| (f.clone(), obj.pos + f.offset)))
    }
    fn scalar(&self, obj: Object, key: &str) -> Result<Option<u64>> {
        let Some((f, p)) = self.field(obj, key)? else {
            return Ok(None);
        };
        let (width, value) = match f.hash {
            0x0ca2821d => (1, u64::from(bytes(self.b, p, 1)?[0])),
            0x86d152bd => (
                2,
                u64::from(u16::from_le_bytes(
                    bytes(self.b, p, 2)?.try_into().map_err(|_| bad("u16"))?,
                )),
            ),
            0x075e4e4f => (4, u64::from(u32_at(self.b, p)?)),
            0xa139e01f => (
                8,
                u64::from_le_bytes(bytes(self.b, p, 8)?.try_into().map_err(|_| bad("u64"))?),
            ),
            _ => return Err(bad(format!("type entier inattendu : {key} {:08X}", f.hash))),
        };
        if f.offset + width > self.structure(obj)?.size {
            return Err(bad("entier hors structure"));
        }
        Ok(Some(value))
    }
    fn float(&self, obj: Object, key: &str) -> Result<Option<f32>> {
        let Some((f, p)) = self.field(obj, key)? else {
            return Ok(None);
        };
        if f.hash != 0x7515a207 || f.offset + 4 > self.structure(obj)?.size {
            return Err(bad("type flottant inattendu"));
        }
        let v = f32::from_bits(u32_at(self.b, p)?);
        if !v.is_finite() || v < 0.0 {
            return Err(bad("flottant non fini ou négatif"));
        }
        Ok(Some(v))
    }
    fn nested(&self, obj: Object, key: &str) -> Result<Option<Object>> {
        let Some((f, p)) = self.field(obj, key)? else {
            return Ok(None);
        };
        let n = Object {
            hash: f.hash,
            pos: p,
        };
        self.structure(n)?;
        Ok(Some(n))
    }
    fn array(&self, obj: Object, key: &str) -> Result<Vec<Object>> {
        let (f, p) = self
            .field(obj, key)?
            .ok_or_else(|| bad(format!("champ {key} absent")))?;
        let d = self
            .defs
            .get(&f.hash)
            .ok_or_else(|| bad("type tableau absent"))?;
        if d.kind != 3 || f.offset + 16 > self.structure(obj)?.size {
            return Err(bad("tableau attendu"));
        }
        let count = num(self.b, p + 8)?;
        let _capacity = num(self.b, p + 4)?;
        if count > 100_000 {
            return Err(bad("taille de tableau"));
        }
        if count == 0 {
            return Ok(Vec::new());
        }
        let elem = self
            .defs
            .get(&d.element)
            .ok_or_else(|| bad("élément de tableau inconnu"))?;
        if elem.kind != 1 || elem.size == 0 {
            return Err(bad("structure de tableau attendue"));
        }
        let start = self
            .base
            .checked_add(num(self.b, p)?)
            .ok_or_else(|| bad("offset tableau"))?;
        let size = count
            .checked_mul(elem.size)
            .ok_or_else(|| bad("taille tableau"))?;
        if start < self.base
            || start
                .checked_add(size)
                .is_none_or(|end| end > self.data_end)
        {
            return Err(bad("tableau hors données"));
        }
        Ok((0..count)
            .map(|i| Object {
                hash: d.element,
                pos: start + i * elem.size,
            })
            .collect())
    }
}
fn unpack(raw: &[u8]) -> Result<Vec<u8>> {
    if raw.len() > LIMIT || bytes(raw, 0, 4)? != b"SAVE" || bytes(raw, 16, 4)? != b"COMP" {
        return Err(bad("conteneur SAVE/COMP attendu"));
    }
    let version = u32_at(raw, 4)?;
    // Observed old/current local versions and the reference version. The current build
    // writes 00341639 with ADF v4 AnimalPopulationReserveData_9 / AnimalData_5.
    // Fields are still resolved by their documented names and serialized types below.
    if ![0x002d9cfd, 0x00335d13, 0x00341639].contains(&version) {
        return Err(bad(format!("version SAVE inconnue : {version:08X}")));
    }
    let expected = num(raw, 8)?;
    if !(69..=LIMIT).contains(&expected) {
        return Err(bad("taille décompressée hors limite"));
    }
    let stream = bytes(raw, 32, raw.len().saturating_sub(32))?;
    let mut out = vec![0; expected + 1];
    let mut dec = Decompress::new(true);
    let status = dec
        .decompress(stream, &mut out, FlushDecompress::Finish)
        .map_err(|e| bad(format!("zlib : {e}")))?;
    if status != Status::StreamEnd
        || dec.total_out() != expected as u64
        || dec.total_in() != stream.len() as u64
    {
        return Err(bad(
            "flux zlib tronqué, taille incorrecte ou données supplémentaires",
        ));
    }
    out.truncate(expected);
    if bytes(&out, 0, 5)? != [1, 1, 0, 0, 0] {
        return Err(bad("préfixe SAVE inconnu"));
    }
    Ok(out)
}

mod hunting_log;
pub use hunting_log::{HarvestEntry, hunting_log};
pub fn parse(raw: &[u8], reserve: u32) -> Result<Population> {
    let out = unpack(raw)?;
    let doc = Doc::new(&out[5..])?;
    let root = Object {
        hash: doc.root,
        pos: doc.base,
    };
    let schema = doc.structure(root)?.name.clone();
    if !schema.starts_with("AnimalPopulationReserveData_") {
        return Err(bad("document non population"));
    }
    let mut animals = Vec::new();
    for pop in doc.array(root, "Populations")? {
        let hash = doc
            .scalar(pop, "NameHashId")?
            .ok_or_else(|| bad("NameHashId absent"))? as u32;
        for group in doc.array(pop, "Groups")? {
            for a in doc.array(group, "Animals")? {
                if animals.len() >= 100_000 {
                    return Err(bad("limite animaux"));
                }
                let (flag, evidence) = if let Some(v) = doc.scalar(a, "IsGreatOne")? {
                    (Some(v), Some("IsGreatOne".to_owned()))
                } else if let Some(f) = doc.nested(a, "FeatureModifiers")? {
                    (
                        doc.scalar(f, "Flags")?,
                        Some("FeatureModifiers.Flags (APC)".to_owned()),
                    )
                } else {
                    (None, None)
                };
                let great_one = match flag {
                    Some(0) => Some(false),
                    Some(1) => Some(true),
                    _ => None,
                };
                // Explicit direct field is stronger than the legacy Flags interpretation.
                let confidence = match (great_one, evidence.as_deref()) {
                    (Some(true), Some("IsGreatOne")) => Confidence::Confirmed,
                    (Some(true), _) => Confidence::Potential,
                    _ => Confidence::Unknown,
                };
                animals.push(Animal {
                    species_hash: hash,
                    species: species_name(hash),
                    id: doc.scalar(a, "Id")?,
                    seed: doc.scalar(a, "VisualVariationSeed")?.map(|v| v as u32),
                    gender: doc.scalar(a, "Gender")?.map(|v| v as u32),
                    weight: doc.float(a, "Weight")?,
                    score: doc.float(a, "Score")?,
                    great_one,
                    evidence,
                    confidence,
                });
            }
        }
    }
    Ok(Population {
        reserve,
        save_version: u32_at(raw, 4)?,
        schema,
        fingerprint: format!("{:x}", Sha256::digest(raw)),
        animals,
    })
}
pub fn read(path: &Path, reserve: u32) -> Result<Population> {
    let mut raw = Vec::new();
    std::fs::File::open(path)?
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut raw)?;
    parse(&raw, reserve)
}
#[cfg(test)]
mod tests {
    use super::*;

    fn modern_population(version: u32) -> Vec<u8> {
        use flate2::{Compression, write::ZlibEncoder};
        use std::io::Write;
        fn put(b: &mut [u8], offset: usize, value: u32) {
            b[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let names = [
            "0",
            "AnimalPopulationReserveData_9",
            "Populations",
            "Population",
            "NameHashId",
            "Groups",
            "Group",
            "Animals",
            "AnimalData_5",
            "Gender",
            "Weight",
            "Score",
            "FeatureModifiers",
            "Flags",
            "VisualVariationSeed",
            "Id",
            "animalFeatureModifiers_1",
            "PopulationArray",
            "GroupArray",
            "AnimalArray",
        ];
        let mut b = vec![0; 176];
        put(&mut b, 0, 0x41444620);
        put(&mut b, 4, 4);
        put(&mut b, 8, 1);
        // Root is at 64; arrays use offsets relative to that root, not parent objects.
        put(&mut b, 64, 16);
        put(&mut b, 68, 1);
        put(&mut b, 72, 1);
        put(&mut b, 80, 40);
        put(&mut b, 84, 1);
        put(&mut b, 88, 1);
        put(&mut b, 96, 0x0941ABE8);
        put(&mut b, 104, 56);
        put(&mut b, 108, 1);
        put(&mut b, 112, 1);
        b[120] = 1;
        put(&mut b, 124, 528.5f32.to_bits());
        put(&mut b, 128, 190.75f32.to_bits());
        b[132] = 1;
        put(&mut b, 136, 736786925);
        put(&mut b, 140, 42);
        let inst = b.len();
        b.resize(inst + 24, 0);
        put(&mut b, inst + 4, 100);
        put(&mut b, inst + 8, 64);
        put(&mut b, inst + 12, 16);
        let defs_offset = b.len();
        let defs = [
            (1, 16, 100, 1, 0, vec![(2, 101, 0)]),
            (3, 16, 101, 17, 102, vec![]),
            (1, 24, 102, 3, 0, vec![(4, 0x075e4e4f, 16), (5, 103, 0)]),
            (3, 16, 103, 18, 104, vec![]),
            (1, 16, 104, 6, 0, vec![(7, 105, 0)]),
            (3, 16, 105, 19, 106, vec![]),
            (
                1,
                32,
                106,
                8,
                0,
                vec![
                    (9, 0x0ca2821d, 0),
                    (10, 0x7515a207, 4),
                    (11, 0x7515a207, 8),
                    (12, 107, 12),
                    (14, 0x075e4e4f, 16),
                    (15, 0x075e4e4f, 20),
                ],
            ),
            (1, 1, 107, 16, 0, vec![(13, 0x0ca2821d, 0)]),
        ];
        for (kind, size, hash, name, element, fields) in &defs {
            let p = b.len();
            b.resize(p + 40, 0);
            put(&mut b, p, *kind);
            put(&mut b, p + 4, *size);
            put(&mut b, p + 12, *hash);
            put(&mut b, p + 16, *name);
            put(&mut b, p + 28, *element);
            put(&mut b, p + 36, fields.len() as u32);
            for (name, hash, offset) in fields {
                let p = b.len();
                b.resize(p + 32, 0);
                put(&mut b, p, *name);
                put(&mut b, p + 8, *hash);
                put(&mut b, p + 16, *offset);
            }
        }
        let names_offset = b.len();
        b.extend(names.iter().map(|name| name.len() as u8));
        for name in names {
            b.extend(name.as_bytes());
            b.push(0);
        }
        let total = b.len();
        put(&mut b, 12, inst as u32);
        put(&mut b, 16, defs.len() as u32);
        put(&mut b, 20, defs_offset as u32);
        put(&mut b, 32, names.len() as u32);
        put(&mut b, 36, names_offset as u32);
        put(&mut b, 40, total as u32);
        let mut payload = vec![1, 1, 0, 0, 0];
        payload.extend(b);
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&payload).expect("compress");
        let mut raw = vec![0; 32];
        raw[..4].copy_from_slice(b"SAVE");
        raw[16..20].copy_from_slice(b"COMP");
        put(&mut raw, 4, version);
        put(&mut raw, 8, payload.len() as u32);
        raw.extend(encoder.finish().expect("zlib"));
        raw
    }
    #[test]
    fn current_game_population_with_feature_modifiers_is_read() {
        let population =
            parse(&modern_population(0x00341639), 1).expect("SAVE written by current COTW build");
        assert_eq!(population.schema, "AnimalPopulationReserveData_9");
        assert_eq!(population.animals.len(), 1);
        let animal = &population.animals[0];
        assert_eq!(animal.species_hash, 0x0941ABE8);
        assert_eq!(animal.id, Some(42));
        assert_eq!(animal.weight, Some(528.5));
        assert_eq!(animal.score, Some(190.75));
        assert_eq!(animal.seed, Some(736786925));
        assert_eq!(animal.great_one, Some(true));
        assert_eq!(animal.confidence, Confidence::Potential);
    }
    #[test]
    fn undocumented_container_versions_are_still_rejected() {
        let error = parse(&modern_population(0xFFFF_FFFF), 1).expect_err("unknown SAVE version");
        assert!(error.to_string().contains("version SAVE inconnue"));
    }
    #[test]
    fn rejects_truncated_and_random_without_panics() {
        for n in 0..1024 {
            let b = vec![n as u8; n];
            assert!(parse(&b, 0).is_err());
        }
    }
    #[test]
    fn rejects_bomb_size() {
        let mut b = vec![0; 40];
        b[..4].copy_from_slice(b"SAVE");
        b[16..20].copy_from_slice(b"COMP");
        b[4..8].copy_from_slice(&0x002d9cfdu32.to_le_bytes());
        b[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse(&b, 0).is_err());
    }
    #[test]
    fn local_saves_are_read_only() {
        let Ok(dir) = std::env::var("COTW_TEST_SAVE_DIR") else {
            return;
        };
        for e in std::fs::read_dir(dir).expect("dossier").flatten() {
            if e.file_name()
                .to_string_lossy()
                .starts_with("animal_population_")
            {
                let before = std::fs::read(e.path()).expect("lecture");
                let p = parse(&before, 0).expect("population réelle");
                assert!(!p.schema.is_empty());
                assert_eq!(before, std::fs::read(e.path()).expect("relecture"));
            }
        }
    }
}

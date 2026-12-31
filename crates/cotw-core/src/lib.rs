use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidence {
    Confirmed,
    Potential,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    GreatOne,
    SuperRare,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Animal {
    pub species_hash: u32,
    pub species: Option<String>,
    pub id: Option<u64>,
    pub seed: Option<u32>,
    pub gender: Option<u32>,
    pub weight: Option<f32>,
    pub score: Option<f32>,
    pub great_one: Option<bool>,
    pub evidence: Option<String>,
    pub confidence: Confidence,
}
impl Animal {
    // A seed is not guaranteed unique. Multiset differences below preserve collisions.
    pub fn identity(&self) -> String {
        format!(
            "{:08X}:{:?}:{:?}:{:?}",
            self.species_hash,
            self.id.filter(|x| *x != 0),
            self.seed,
            self.gender
        )
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Population {
    pub reserve: u32,
    pub save_version: u32,
    pub schema: String,
    pub fingerprint: String,
    pub animals: Vec<Animal>,
}
pub fn species_name(hash: u32) -> Option<String> {
    static SPECIES: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    let v = SPECIES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/species.json")).unwrap_or_default()
    });
    v.get(format!("{hash:08X}"))?
        .as_str()
        .filter(|s| *s != "???")
        .map(str::to_owned)
}
pub fn reserve_name(id: u32) -> String {
    let v: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/reserves.json")).unwrap_or_default();
    v.get(id.to_string())
        .and_then(|v| v.get("display"))
        .and_then(|v| v.as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Réserve {id} — nom inconnu"))
}
pub fn counts(animals: &[Animal]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for a in animals {
        *m.entry(a.identity()).or_default() += 1;
    }
    m
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Delta {
    pub added: usize,
    pub removed: usize,
}
pub fn difference(previous: Option<&[Animal]>, next: &[Animal]) -> Delta {
    let Some(previous) = previous else {
        return Delta::default();
    };
    let a = counts(previous);
    let b = counts(next);
    let keys: BTreeSet<_> = a.keys().chain(b.keys()).collect();
    let mut d = Delta::default();
    for k in keys {
        let old = a.get(k).copied().unwrap_or_default();
        let new = b.get(k).copied().unwrap_or_default();
        d.added += new.saturating_sub(old);
        d.removed += old.saturating_sub(new);
    }
    d
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_scan_is_baseline() {
        assert_eq!(difference(None, &[]), Delta::default());
    }
    #[test]
    fn unknown_species_is_none() {
        assert!(species_name(0).is_none());
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    #[test]
    fn colliding_seeds_preserve_multiplicity() {
        let a = Animal {
            species_hash: 1,
            species: None,
            id: Some(0),
            seed: Some(42),
            gender: Some(1),
            weight: None,
            score: None,
            great_one: Some(false),
            evidence: None,
            confidence: Confidence::Unknown,
        };
        let before = vec![a.clone(), a.clone()];
        assert_eq!(
            difference(Some(&before), &[a]),
            Delta {
                added: 0,
                removed: 1
            }
        );
    }
}

use super::{Doc, Object, Result, bad, unpack};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HarvestEntry {
    pub species: u32,
    pub score_bits: u32,
    pub rank: u32,
    pub coat: u32,
    pub timestamp: u32,
    pub region: u32,
}
impl HarvestEntry {
    pub fn valid(&self) -> bool {
        self.species != 0
            && self.timestamp >= 1_400_000_000
            && self.rank <= 5
            && (0.0..=1_000_000.).contains(&f32::from_bits(self.score_bits))
    }
}
/// Only the recent confirmed harvests. The per-species leaderboard can contain duplicates.
pub fn hunting_log(raw: &[u8]) -> Result<Vec<HarvestEntry>> {
    let out = unpack(raw)?;
    let doc = Doc::new(&out[5..])?;
    let root = Object {
        hash: doc.root,
        pos: doc.base,
    };
    if doc.structure(root)?.name != "HuntingLog_2" {
        return Err(bad("format du journal inconnu"));
    }
    let entries = doc.array(root, "HarvestHistory")?;
    if entries.len() > 256 {
        return Err(bad("journal hors limite"));
    }
    entries
        .into_iter()
        .map(|item| {
            if doc.structure(item)?.name != "AnimalEntry_2" {
                return Err(bad("entrée de journal inconnue"));
            }
            let field = |k| {
                doc.scalar(item, k)?
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| bad(format!("champ {k} manquant")))
            };
            let entry = HarvestEntry {
                species: field("SpeciesName")?,
                score_bits: doc
                    .float(item, "Score")?
                    .ok_or_else(|| bad("score absent"))?
                    .to_bits(),
                rank: field("TrophyScore")?,
                coat: field("VariationName")?,
                timestamp: field("Timestamp")?,
                region: field("RegionName")?,
            };
            if !entry.valid() {
                return Err(bad("récolte invalide"));
            }
            Ok(entry)
        })
        .collect()
}

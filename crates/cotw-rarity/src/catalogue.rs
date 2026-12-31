use cotw_core::{Animal, Confidence};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Filter {
    GreatOne,
    SuperRare,
    Diamond,
    Gold,
    Silver,
    Bronze,
    VeryRare,
    Rare,
    Uncommon,
    Common,
}
impl Filter {
    pub const ALL: [Self; 10] = [
        Self::GreatOne,
        Self::SuperRare,
        Self::Diamond,
        Self::Gold,
        Self::Silver,
        Self::Bronze,
        Self::VeryRare,
        Self::Rare,
        Self::Uncommon,
        Self::Common,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::GreatOne => "Great One",
            Self::SuperRare => "Super Rare potentiel",
            Self::Diamond => "Diamant potentiel",
            Self::Gold => "Or potentiel",
            Self::Silver => "Argent potentiel",
            Self::Bronze => "Bronze potentiel",
            Self::VeryRare => "Pelage très rare (estimé)",
            Self::Rare => "Pelage rare (estimé)",
            Self::Uncommon => "Pelage peu commun (estimé)",
            Self::Common => "Pelage commun (estimé)",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::GreatOne => [255, 215, 0],
            Self::SuperRare => [255, 68, 68],
            Self::Diamond => [116, 221, 255],
            Self::Gold => [220, 173, 66],
            Self::Silver => [185, 200, 210],
            Self::Bronze => [190, 127, 82],
            Self::VeryRare => [203, 143, 239],
            Self::Rare => [101, 174, 246],
            Self::Uncommon => [125, 190, 126],
            Self::Common => [188, 192, 177],
        }
    }
}
#[derive(Clone, Debug)]
pub struct Evaluation {
    pub categories: Vec<Filter>,
    pub fur: Option<String>,
    pub fur_probability: Option<f64>,
}
pub(crate) fn data() -> &'static Value {
    static DATA: OnceLock<Value> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/animal_details.json")).unwrap_or_default()
    })
}
fn species(a: &Animal) -> Option<&'static Value> {
    data().get(crate::species::key(a.species.as_deref()?)?)
}
/// Read-only APC visual PRNG conversion; never used for security.
pub fn seed_probability(seed: u32) -> Option<f64> {
    let converted = (((0x343fdu64 * u64::from(seed) + 0x269ec3) >> 16) | 0x3f8000) << 8;
    let v = f32::from_bits(converted as u32).abs() - 1.;
    if v.is_finite() && (0.0..=1.0).contains(&v) {
        Some(f64::from(v))
    } else {
        None
    }
}
pub fn evaluate(a: &Animal) -> Evaluation {
    let mut e = Evaluation {
        categories: Vec::new(),
        fur: None,
        fur_probability: None,
    };
    if a.great_one == Some(true) {
        e.categories.push(Filter::GreatOne);
        return e;
    }
    if a.great_one.is_none() {
        return e;
    }
    let Some(s) = species(a) else { return e };
    if let Some(score) = a.score {
        for (key, cat) in [
            ("diamond", Filter::Diamond),
            ("gold", Filter::Gold),
            ("silver", Filter::Silver),
            ("bronze", Filter::Bronze),
        ] {
            if s.get("trophy")
                .and_then(|v| v.get(key))
                .and_then(|v| v.get("score_low"))
                .and_then(Value::as_f64)
                .is_some_and(|t| f64::from(score) >= t)
            {
                e.categories.push(cat);
                break;
            }
        }
    }
    let gender = match a.gender {
        Some(1) => "male",
        Some(2) => "female",
        _ => return e,
    };
    let Some(g) = s.get("gender").and_then(|v| v.get(gender)) else {
        return e;
    };
    let (Some(seed), Some(total), Some(furs)) = (
        a.seed,
        g.get("fur_total_probability").and_then(Value::as_f64),
        g.get("furs").and_then(Value::as_object),
    ) else {
        return e;
    };
    if total <= 0. {
        return e;
    }
    let Some(prob) = seed_probability(seed) else {
        return e;
    };
    let mut cumulative = 0.;
    for (name, weight) in furs {
        let Some(weight) = weight.as_f64() else {
            return e;
        };
        if weight <= 0. {
            continue;
        }
        cumulative += weight / total;
        if cumulative >= prob {
            let probability = weight / total;
            e.fur = Some(name.clone());
            e.fur_probability = Some(probability);
            // Waypoint fur_catalogue._meta.rarity_bands: community conventions, not official game classes.
            let cat = coat_grade(probability);
            if matches!(cat, Filter::VeryRare | Filter::Rare)
                && e.categories.contains(&Filter::Diamond)
            {
                e.categories.insert(0, Filter::SuperRare);
            }
            e.categories.push(cat);
            break;
        }
    }
    e
}
fn coat_grade(probability: f64) -> Filter {
    if probability < 0.001 {
        Filter::VeryRare
    } else if probability < 0.005 {
        Filter::Rare
    } else if probability < 0.05 {
        Filter::Uncommon
    } else {
        Filter::Common
    }
}

pub struct SpeciesRecords {
    pub name: String,
    pub max_medal: Option<Filter>,
    pub max_coat: Option<Filter>,
    pub coats: Vec<(String, Filter)>,
}

/// Use the same positive catalogue weights and bands as the population view.
/// Preserve sex-specific rates when two variants have the same name.
pub fn record_catalogue() -> Vec<SpeciesRecords> {
    let Some(species) = data().as_object() else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for (key, s) in species {
        let mut coats = Vec::new();
        let mut great = false;
        for (gender, label) in [("male", "M"), ("female", "F"), ("great_one_male", "GO")] {
            let Some(g) = s.get("gender").and_then(|v| v.get(gender)) else {
                continue;
            };
            if gender == "great_one_male" {
                great = true;
            }
            let Some(total) = g
                .get("fur_total_probability")
                .and_then(Value::as_f64)
                .filter(|n| *n > 0.)
            else {
                continue;
            };
            let Some(furs) = g.get("furs").and_then(Value::as_object) else {
                continue;
            };
            for (fur, v) in furs {
                if let Some(n) = v.as_f64().filter(|n| *n > 0.) {
                    coats.push((
                        format!("{label} · {}", fur.replace('_', " ")),
                        coat_grade(n / total),
                    ));
                }
            }
        }
        coats.sort();
        let max_medal = if great {
            Some(Filter::GreatOne)
        } else {
            [
                ("diamond", Filter::Diamond),
                ("gold", Filter::Gold),
                ("silver", Filter::Silver),
                ("bronze", Filter::Bronze),
            ]
            .into_iter()
            .find(|(k, _)| s["trophy"][k]["score_low"].as_f64().is_some())
            .map(|(_, m)| m)
        };
        let name = crate::catalogue_name(key).unwrap_or(key).to_owned();
        list.push(SpeciesRecords {
            name,
            max_medal,
            max_coat: coats.iter().map(|(_, grade)| *grade).min(),
            coats,
        });
    }
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}
pub fn eligible_go(a: &Animal, allow_potential: bool) -> bool {
    a.great_one == Some(true)
        && (a.confidence == Confidence::Confirmed
            || allow_potential && a.confidence == Confidence::Potential)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_species_and_game_labels_resolve_to_the_catalogue() {
        let labels: Value =
            serde_json::from_str(include_str!("../../../data/animal_names.json")).unwrap();
        let ids: Value = serde_json::from_str(include_str!("../../../data/species.json")).unwrap();
        let known: Vec<_> = ids
            .as_object()
            .unwrap()
            .iter()
            .filter_map(|(id, _)| cotw_core::species_name(u32::from_str_radix(id, 16).ok()?))
            .collect();
        let missing: Vec<_> = known
            .iter()
            .filter(|s| species(&sample(s)).is_none())
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
        for (key, entry) in labels.as_object().unwrap() {
            let name = entry["animal_name"].as_str().unwrap();
            assert_eq!(species(&sample(name)), data().get(key), "{name}");
        }
        assert!(species(&sample("???")).is_none());
    }
    fn sample(name: &str) -> Animal {
        Animal {
            species: Some(name.into()),
            species_hash: 0,
            seed: Some(0),
            id: None,
            gender: Some(1),
            great_one: Some(false),
            confidence: Confidence::Potential,
            weight: None,
            evidence: None,
            score: None,
        }
    }
    #[test]
    fn visual_probability_reference() {
        assert_eq!(seed_probability(0), Some(0.00115966796875));
    }
    #[test]
    fn filters_are_distinct() {
        assert_eq!(Filter::ALL.len(), 10);
    }
}

use cotw_core::{Animal, Category, Confidence};
#[derive(Debug)]
pub struct FurEvidence {
    pub rare: bool,
    pub source: String,
}
#[derive(Debug)]
pub struct TrophyRule {
    pub species_hash: u32,
    pub diamond_score: f32,
    pub gender: Option<u32>,
    pub source: String,
}
/// Harvest confirmation cannot be inferred from a population score.
pub fn classify(
    a: &Animal,
    rule: Option<&TrophyRule>,
    fur: Option<&FurEvidence>,
) -> Option<(Category, Confidence)> {
    if a.great_one == Some(true) {
        return Some((Category::GreatOne, a.confidence));
    }
    a.great_one?;
    let (Some(rule), Some(fur), Some(score)) = (rule, fur, a.score) else {
        return None;
    };
    if rule.species_hash != a.species_hash
        || rule.source.is_empty()
        || fur.source.is_empty()
        || !rule.diamond_score.is_finite()
        || rule.diamond_score <= 0.0
    {
        return None;
    }
    if fur.rare && score >= rule.diamond_score && rule.gender.is_none_or(|g| a.gender == Some(g)) {
        Some((Category::SuperRare, Confidence::Potential))
    } else {
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn animal() -> Animal {
        Animal {
            species_hash: 1,
            species: None,
            id: None,
            seed: None,
            gender: Some(1),
            weight: Some(99999.),
            score: Some(99999.),
            great_one: Some(false),
            evidence: None,
            confidence: Confidence::Unknown,
        }
    }
    #[test]
    fn high_score_never_implies_go() {
        assert_eq!(classify(&animal(), None, None), None);
    }
    #[test]
    fn insufficient_fur_never_implies_super_rare() {
        let r = TrophyRule {
            species_hash: 1,
            diamond_score: 100.,
            gender: Some(1),
            source: "test fixture".into(),
        };
        assert_eq!(classify(&animal(), Some(&r), None), None);
    }
    #[test]
    fn super_rare_is_always_potential() {
        let r = TrophyRule {
            species_hash: 1,
            diamond_score: 100.,
            gender: Some(1),
            source: "test fixture".into(),
        };
        let f = FurEvidence {
            rare: true,
            source: "test fixture".into(),
        };
        assert_eq!(
            classify(&animal(), Some(&r), Some(&f)),
            Some((Category::SuperRare, Confidence::Potential))
        );
    }
    #[test]
    fn go_has_priority() {
        let mut a = animal();
        a.great_one = Some(true);
        a.confidence = Confidence::Confirmed;
        assert_eq!(
            classify(&a, None, None),
            Some((Category::GreatOne, Confidence::Confirmed))
        );
    }
}

mod catalogue;
mod species;
pub use catalogue::*;
pub use species::catalogue_name;

#[cfg(test)]
mod catalogue_regressions {
    use super::*;
    use cotw_core::{Animal, Confidence};
    #[test]
    fn known_apc_record_matches_medal_and_pelage_filters() {
        let a = Animal {
            species_hash: 0xE53D3987,
            species: Some("Whitetail Deer".into()),
            id: None,
            seed: Some(0),
            gender: Some(1),
            weight: Some(96.),
            score: Some(255.1),
            great_one: Some(false),
            evidence: None,
            confidence: Confidence::Unknown,
        };
        let e = evaluate(&a);
        assert_eq!(e.fur.as_deref(), Some("piebald"));
        assert_eq!(
            e.categories,
            vec![Filter::SuperRare, Filter::Diamond, Filter::Rare]
        );
    }
    #[test]
    fn unknown_species_is_not_common_by_default() {
        let a = Animal {
            species_hash: 0,
            species: None,
            id: None,
            seed: Some(0),
            gender: Some(1),
            weight: Some(96.),
            score: Some(255.1),
            great_one: Some(false),
            evidence: None,
            confidence: Confidence::Unknown,
        };
        assert!(evaluate(&a).categories.is_empty());
    }
}

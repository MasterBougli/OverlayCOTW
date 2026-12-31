use super::{Config, Filter, Snapshot};
use std::{collections::BTreeMap, sync::Arc};
#[derive(Default)]
pub(crate) struct SpeciesCount {
    pub total: usize,
    pub matched: usize,
    pub unknown: usize,
    pub categories: BTreeMap<Filter, usize>,
}
#[derive(Clone)]
pub struct Counter {
    pub category: Filter,
    pub label: String,
}
impl Snapshot {
    pub(crate) fn update(&mut self, animals: Result<&[cotw_core::Animal], &str>, config: &Config) {
        self.total = None;
        self.counters = Arc::default();
        self.by_species = Arc::default();
        self.matched = 0;
        let animals = match animals {
            Ok(a) => a,
            Err(e) => {
                self.status = e.to_string();
                return;
            }
        };
        let mut totals = BTreeMap::new();
        let mut species = BTreeMap::<String, SpeciesCount>::new();
        let mut unknown = 0;
        for animal in animals {
            let evaluation = cotw_rarity::evaluate(animal);
            let raw = animal.species.as_deref().unwrap_or("Espèce inconnue");
            let name = cotw_rarity::catalogue_name(raw).unwrap_or(raw);
            let row = match species.get_mut(name) {
                Some(row) => row,
                None => species.entry(name.to_owned()).or_default(),
            };
            row.total += 1;
            if evaluation.categories.is_empty() {
                unknown += 1;
                row.unknown += 1;
            }
            if !config.allows(name, &self.completed) {
                continue;
            }
            let Some(category) = evaluation
                .categories
                .into_iter()
                .find(|c| config.filters.contains(c))
            else {
                continue;
            };
            *totals.entry(category).or_insert(0usize) += 1;
            *row.categories.entry(category).or_default() += 1;
            row.matched += 1;
            self.matched += 1;
        }
        self.by_species = Arc::new(species);
        self.total = Some(animals.len());
        self.status = format!(
            "{} animaux en mémoire · {} retenus · {} non classés",
            animals.len(),
            self.matched,
            unknown
        );
        self.counters = Arc::new(
            totals
                .into_iter()
                .map(|(category, count)| Counter {
                    category,
                    label: format!("×{count:02}"),
                })
                .collect(),
        );
    }
}

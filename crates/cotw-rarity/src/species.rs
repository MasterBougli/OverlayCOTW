//! Resolve local game labels and abbreviations to the same catalogue entry.
use crate::catalogue::data;
use serde_json::Value;
use std::{collections::BTreeMap, sync::OnceLock};

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'è' => 'e',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

// Only explicit aliases. Unknown labels must not inherit another species' thresholds.
const ALIASES: &[(&str, &str)] = &[
    ("Euro Rabbit", "eu_rabbit"),
    ("Euro Bison", "eu_bison"),
    ("Musk Deer", "siberian_musk_deer"),
    ("S-Striped Jackal", "sidestriped_jackal"),
    ("Cin Teal", "cinnamon_teal"),
    ("H Duck", "harlequin_duck"),
    ("Grey Wolf", "gray_wolf"),
    ("SES Ibex", "southeastern_ibex"),
    ("RM Elk", "rockymountain_elk"),
    ("Turkey", "wild_turkey"),
    ("Merriam's Turkey", "wild_turkey"),
    ("Ant. Jackrabbit", "antelope_jackrabbit"),
    ("Coll. Peccary", "collared_peccary"),
    ("RG Turkey", "rio_grande_turkey"),
    ("EW Turkey", "eastern_wild_turkey"),
    ("ECt Rabbit", "eastern_cottontail_rabbit"),
    ("Am. Alligator", "american_alligator"),
    ("Eu.Wigeon", "eurasian_wigeon"),
    ("T.Bean Goose", "tundra_bean_goose"),
    ("Eu.Teal", "eurasian_teal"),
    ("W.Capercaillie", "western_capercaillie"),
    ("EG Kangaroo", "eastern_grey_kangaroo"),
    ("SW Crocodile", "saltwater_crocodile"),
    ("Muntjac", "northern_red_muntjac"),
    ("Pintail", "northern_pintail"),
    ("Beaver", "north_american_beaver"),
    ("Woodcock", "eurasian_woodcock"),
    ("Euro Badger", "european_badger"),
    ("Pine Marten", "eurasian_pine_marten"),
    ("WM Coati", "western_mountain_coati"),
    ("SA Tapir", "south_american_tapir"),
];

pub(crate) fn key(name: &str) -> Option<&'static str> {
    static INDEX: OnceLock<BTreeMap<String, &'static str>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let names: Value = serde_json::from_str(include_str!("../../../data/animal_names.json"))
            .unwrap_or_default();
        let mut map = BTreeMap::new();
        if let Some(details) = data().as_object() {
            for k in details.keys() {
                map.insert(norm(k), k.as_str());
                if let Some(label) = names[k]["animal_name"].as_str() {
                    map.insert(norm(label), k.as_str());
                }
            }
            for &(alias, k) in ALIASES {
                if details.contains_key(k) {
                    map.insert(norm(alias), k);
                }
            }
        }
        map
    });
    index.get(&norm(name)).copied()
}
pub fn catalogue_name(name: &str) -> Option<&'static str> {
    static TITLES: OnceLock<BTreeMap<&'static str, String>> = OnceLock::new();
    let k = key(name)?;
    TITLES
        .get_or_init(|| {
            data()
                .as_object()
                .into_iter()
                .flat_map(|m| m.keys())
                .map(|k| {
                    let title = k
                        .split('_')
                        .filter_map(|word| {
                            let mut chars = word.chars();
                            Some(chars.next()?.to_uppercase().collect::<String>() + chars.as_str())
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    (k.as_str(), title)
                })
                .collect()
        })
        .get(k)
        .map(String::as_str)
}

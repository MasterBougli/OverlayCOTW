use cotw_rarity::Filter;
pub(super) fn short_label(filter: Filter) -> &'static str {
    match filter {
        Filter::GreatOne => "Great One potentiel",
        Filter::SuperRare => "Super Rare",
        Filter::Diamond => "Diamant",
        Filter::Gold => "Or",
        Filter::Silver => "Argent",
        Filter::Bronze => "Bronze",
        Filter::VeryRare => "Très rare",
        Filter::Rare => "Rare",
        Filter::Uncommon => "Peu commun",
        Filter::Common => "Commun",
    }
}

pub(crate) fn species_name(name: &str) -> &str {
    match name {
        "Whitetail Deer" => "Cerf de Virginie",
        "Blacktail Deer" => "Cerf à queue noire",
        "Moose" => "Élan",
        "Black Bear" => "Ours noir",
        "Roosevelt Elk" => "Wapiti de Roosevelt",
        "Mallard" => "Canard colvert",
        "Jackrabbit" => "Lièvre à queue blanche",
        "Wild Turkey" => "Dindon sauvage",
        _ => name,
    }
}

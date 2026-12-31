use cotw_rarity::Filter;
pub(super) fn card(target: crate::live::Target) -> Vec<String> {
    let a = &target.animal;
    let e = cotw_rarity::evaluate(a);
    let level = match target.level {
        1 => " Dérisoire",
        2 => " Insignifiant",
        _ => "",
    };
    let state = if target.awareness == 0 {
        " · Calme"
    } else {
        ""
    };
    let sex = if a.gender == Some(1) {
        "Mâle"
    } else {
        "Femelle"
    };
    let medal = e
        .categories
        .iter()
        .find(|f| {
            matches!(
                f,
                Filter::Diamond | Filter::Gold | Filter::Silver | Filter::Bronze
            )
        })
        .map(|&f| crate::short_label(f))
        .unwrap_or("—");
    let rarity = e
        .categories
        .iter()
        .find(|f| {
            matches!(
                f,
                Filter::VeryRare | Filter::Rare | Filter::Uncommon | Filter::Common
            )
        })
        .map(|&f| crate::short_label(f))
        .unwrap_or("inconnu");
    let fur = e.fur.as_deref().unwrap_or("—").replace('_', " ");
    let special = if target.level == 10 {
        "Great One potentiel".to_owned()
    } else if e.categories.contains(&Filter::SuperRare) {
        "Super Rare potentiel".to_owned()
    } else {
        format!("Pelage estimé · {fur} · {rarity}")
    };
    vec![
        format!("{} · {sex}{state}", target.name),
        format!(
            "Difficulté {}{level} · Classe {}",
            target.level, target.class
        ),
        format!(
            "{:.1} kg · Score {:.1} · Médaille possible {medal}",
            a.weight.unwrap_or_default(),
            a.score.unwrap_or_default()
        ),
        special,
    ]
}

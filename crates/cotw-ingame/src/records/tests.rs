use super::*;
#[test]
fn medals_above_gold_count_and_challenge_reset_keeps_personal_bests() {
    let mut b = Book::default();
    for (i, m) in MEDALS.into_iter().enumerate() {
        b.entries.push(Harvest {
            species: "Moose".into(),
            medal: m,
            coat: if i == 1 {
                Some(("F · albino".into(), Filter::VeryRare))
            } else {
                None
            },
            timestamp: 0,
            origin: None,
            raw_coat: None,
        });
    }
    assert_eq!(b.progress(), [3, 1]);
    assert_eq!(b.completed().into_iter().collect::<Vec<_>>(), ["Moose"]);
    b.new_challenge([5, 2]);
    assert!(b.completed().is_empty());
    assert_eq!(b.progress(), [0, 0]);
    let best = b.best();
    assert_eq!(best["Moose"].count, 6);
    assert_eq!(best["Moose"].medal, Some(Filter::GreatOne));
    assert_eq!(best["Moose"].coat.as_ref().unwrap().1, Filter::VeryRare);
    let path = std::env::temp_dir().join(format!(
        "cotw-records-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    b.save(&path).unwrap();
    let saved = Book::load(&path).unwrap();
    assert_eq!(saved.start, 6);
    assert_eq!(saved.goals, [5, 2]);
    fs::write(&path, "{").unwrap();
    assert!(Book::load(&path).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{");
    fs::remove_file(path).unwrap();
}
#[test]
fn maxima_depend_on_species_and_exclude_zero_weight_furs() {
    let list = record_catalogue();
    let deer = list.iter().find(|s| s.name == "Whitetail Deer").unwrap();
    assert_eq!(deer.max_medal, Some(Filter::GreatOne));
    assert_eq!(deer.max_coat, Some(Filter::VeryRare));
    assert!(!deer.coats.iter().any(|(s, _)| s.contains("sweetheart")));
    assert!(list.iter().any(|s| s.max_medal == Some(Filter::Diamond)));
}

use super::{Book, imgui, label};
use crate::{Snapshot, short_label};

const GOLD: [f32; 4] = [0.94, 0.83, 0.56, 1.];

pub(super) fn reserve(ui: &imgui::Ui, snapshot: &Snapshot) {
    ui.text_wrapped(&snapshot.status);
    if snapshot.total.is_none() {
        return;
    }
    ui.text_wrapped("Raretés cochées · une catégorie par animal. Médailles et pelages estimés.");
    ui.child_window("##reserve").size([0., 0.]).build(|| {
        for (name, row) in snapshot.by_species.iter() {
            ui.text_colored(GOLD, format!("{name}  ×{:02}", row.total));
            let matched = row.matched;
            let mut line = format!("Filtres · {matched} sur {}", row.total);
            if row.unknown > 0 {
                line.push_str(&format!("   ·   Non classés ×{}", row.unknown));
            }
            ui.text_wrapped(line);
            if row.matched > 0 {
                let detail = row
                    .categories
                    .iter()
                    .map(|(&category, n)| format!("{} ×{n:02}", short_label(category)))
                    .collect::<Vec<_>>()
                    .join("   ·   ");
                ui.text_wrapped(detail);
            }
            ui.separator();
        }
    });
}

pub(super) fn harvests(ui: &imgui::Ui, book: &Book) {
    if book.entries.is_empty() {
        ui.text_wrapped("Les prochaines récoltes confirmées apparaîtront ici.");
        return;
    }
    ui.text_disabled("De la plus récente à la plus ancienne");
    ui.child_window("##recoltes").size([0., 0.]).build(|| {
        // Two fixed-height lines per entry, even for long-running challenges.
        for i in imgui::ListClipper::new(book.entries.len() as i32)
            .begin(ui)
            .iter()
        {
            let n = book.entries.len() - i as usize;
            let entry = &book.entries[n - 1];
            let name = cotw_rarity::catalogue_name(&entry.species).unwrap_or(&entry.species);
            let medal = if entry.medal.is_some() {
                label(entry.medal)
            } else {
                "Sans médaille"
            };
            ui.text_colored(GOLD, format!("#{n}   {name}   ·   {medal}"));
            match (&entry.coat, &entry.raw_coat) {
                (Some((coat, grade)), _) => {
                    ui.text(format!("{coat}   ·   {}", short_label(*grade)))
                }
                (None, Some(coat)) => ui.text(format!("{coat}   ·   Rareté inconnue")),
                _ => ui.text_disabled("Pelage inconnu"),
            }
            ui.separator();
        }
    });
}

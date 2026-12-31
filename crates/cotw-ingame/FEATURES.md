# Où intervenir dans le module en jeu

Chemins relatifs à `src/`. Pour une correction, commencer par le fichier de la fonctionnalité.

| Fonction | Fichiers |
| --- | --- |
| Démarrage et raccourcis | lib.rs, render.rs |
| Menu et choix des espèces | menu.rs, menu/species.rs |
| Commandes pendant le menu | focus.rs, controls.rs |
| Compteurs et icônes | counters.rs, icons.rs, display.rs |
| Effectifs et récoltes par prise | records/views.rs |
| Correspondance des espèces et noms abrégés | ../../cotw-rarity/src/species.rs |
| Jumelles | live/spotting.rs, target.rs |
| Réserve | live/population.rs |
| Journal en mémoire | live/journal.rs |
| Journal de secours | ../../cotw-parser/src/hunting_log.rs |
| Détection des récoltes | records/collect.rs, records/names.rs |
| Historique, records et défis | records.rs, records/menu.rs, records/challenges.rs |
| Actualisation et journal technique | service.rs, diagnostics.rs |

Tests ciblés avec `cargo test -p cotw-ingame records` ou `cargo test -p cotw-ingame live`. Le test facultatif de correspondance des noms attend `COTW_TEST_ARCHIVE_DIR` pointant sur `archives_win64` et utilise un historique temporaire.

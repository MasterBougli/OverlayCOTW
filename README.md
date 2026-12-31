# COTW Rare Hunter

![Version 0.3.10](https://img.shields.io/badge/version-0.3.10-254f44)
![Windows x64](https://img.shields.io/badge/Windows-x64-2563aa)
![Direct3D 11](https://img.shields.io/badge/Direct3D-11-536372)
![Solo](https://img.shields.io/badge/mode-solo-b5822c)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-47634d)](LICENSE)

**Suis les animaux de ta réserve, compare tes trophées et organise tes défis dans *theHunter: Call of the Wild*.**

Rare Hunter affiche un bandeau de compteurs et un menu en français dans le jeu. Il lit la population en mémoire et enregistre automatiquement les nouvelles récoltes confirmées. La version 0.3.10 cible **COTW sur Steam, build 27286122, en solo**.

**[Télécharger Rare Hunter 0.3.10 pour Windows x64 · ZIP portable](https://github.com/MasterBougli/OverlayCOTW/releases/download/v0.3.10/COTW-Rare-Hunter-0.3.10-win64.zip)** · [Notes de version](https://github.com/MasterBougli/OverlayCOTW/releases/tag/v0.3.10)

[Installation](#installation) · [Raccourcis](#raccourcis) · [Défi Or](#défi-or-par-espèce) · [Récoltes](#récoltes-et-records) · [Fiabilité](#fiabilité-des-estimations) · [Compilation](#compilation)

![Menu Rare Hunter 0.3.10 avec les compteurs, les filtres de rareté et une fiche d’élan](docs/images/rare-hunter.png)

*Aperçu Direct3D 11 avec des données fictives. Les chiffres illustrent le fonctionnement du bandeau.*

## Installation

1. Télécharge le [ZIP portable pour Windows x64](https://github.com/MasterBougli/OverlayCOTW/releases/download/v0.3.10/COTW-Rare-Hunter-0.3.10-win64.zip) et extrais le dossier complet. Il contient les fichiers prêts à lancer.
2. Ouvre une réserve en solo dans COTW. Attends que ton chasseur soit en jeu.
3. Lance **COTW-Rare-Hunter.exe** avec **cotw_ingame.dll** dans le même dossier. Le chargeur vérifie l’empreinte de l’exécutable Steam.
4. Dans le menu, coche **Afficher les compteurs** et choisis les raretés qui t’intéressent. Active **Informations de l’animal repéré** pour voir la fiche aux jumelles.
5. Ferme le menu avec **Inser**. Le bandeau s’actualise toutes les deux secondes environ.

Le module se charge dans le processus du jeu et utilise Direct3D 11 pour dessiner l’interface. Il lit les données de COTW en lecture seule. Les paramètres et les trophées sont enregistrés localement dans `%LOCALAPPDATA%\COTW-Rare-Hunter`.

## Raccourcis

| Touche | Action en jeu |
| --- | --- |
| **Inser** | Ouvrir ou fermer le menu |
| **F8** | Afficher ou masquer le bandeau |
| **F9** | Actualiser la population |
| **F10** | Consulter la réserve, les récoltes et les records |
| **Fin** | Décharger Rare Hunter en laissant COTW ouvert |

## Défi Or par espèce

Pour obtenir au moins une médaille Or par espèce dans ta réserve, ouvre **F10 → Records et défis** puis lance un **Nouveau défi**. Dans **Inser → Filtrer les espèces**, active **Masquer les espèces déjà en Or ou mieux**.

Dès que tu récoltes un cerf de Virginie en Or, Diamant ou Great One, l’espèce disparaît du bandeau pour le reste du défi. Le compteur d’espèces distinctes progresse d’une unité. Les récoltes suivantes restent enregistrées.

Tu peux aussi décocher une espèce manuellement. **Tout décocher** permet de repartir d’une liste vide et de choisir seulement quelques espèces. Tes choix manuels s’appliquent à toutes les réserves et persistent entre les défis.

## Récoltes et records

| Onglet F10 | Contenu |
| --- | --- |
| **Réserve** | Population en mémoire, effectif retenu par les filtres et animaux non classés, par espèce |
| **Récoltes** | Historique individuel avec médaille et pelage, de la prise la plus récente à la plus ancienne |
| **Records et défis** | Meilleure médaille et pelage le plus rare par espèce, maximums du catalogue et progression des objectifs |

Le suivi démarre après la première lecture du journal. Les nouvelles prises sont enregistrées même lorsque le menu est fermé, après deux lectures concordantes de la médaille. Le journal en mémoire est prioritaire. En secours, Rare Hunter lit uniquement `hunting_log_adf` lorsqu’un profil unique est identifiable.

**Or ou mieux** inclut Diamant et Great One. Un Great One valide les deux objectifs. **Nouveau défi** remet la progression à zéro et conserve l’historique. Le fichier `recoltes.json` contient les résultats et `recoltes.bak` la copie précédente.

L’option **Toutes les espèces du catalogue, DLC inclus** affiche les 131 fiches locales, y compris les espèces sans récolte. Seule la réserve chargée fournit les effectifs en direct.

## Fiabilité des estimations

**La médaille du journal fait foi pour les défis.** La fiche aux jumelles affiche une médaille potentielle basée sur le score de l’animal. Les règles de prélèvement peuvent modifier le résultat final.

- Les estimations de pelage utilisent les probabilités APC et les catégories communautaires de Waypoint. Un pelage ambigu conserve son nom et sa rareté reste inconnue.
- Chaque individu compte une seule fois dans le bandeau. La priorité va à Great One, puis Super Rare, puis à la médaille et enfin au pelage, parmi les filtres choisis.
- Le classement Great One reste à confirmer sur une récolte réelle. Une lecture instable de la réserve suspend les compteurs jusqu’au prochain relevé.

Consulte [les limites connues](docs/limitations.md), [l’intégration en jeu](docs/integration_ingame.md) et [les sources des données](docs/sources.json).

## Compilation

Prérequis Windows x64 avec Rust stable **1.98 ou plus récent**, cible `x86_64-pc-windows-msvc`, Visual Studio Build Tools C++ et Windows SDK.

```powershell
git clone https://github.com/MasterBougli/OverlayCOTW.git
Set-Location OverlayCOTW
.\scripts\setup.ps1
.\scripts\build.ps1
.\scripts\package.ps1
```

Si tu as téléchargé l’archive des sources, ouvre PowerShell dans son dossier extrait et commence à `./scripts/setup.ps1`.

Le script de compilation vérifie le formatage, les dépendances verrouillées, Clippy et les tests avant de produire les binaires. Le script de packaging crée le dossier portable, l’archive ZIP et les empreintes SHA-256 sous `dist/`.

### Tester sans lancer COTW

```powershell
cargo test --workspace --locked
cargo build -p cotw-ingame --lib --example dx11_host --locked
$env:LOCALAPPDATA = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
.\target\debug\examples\dx11_host.exe apercu.png --keys --preview
```

Exécute ce test dans une session PowerShell dédiée. Le banc de test vérifie l’affichage du menu, les raccourcis, le redimensionnement et le déchargement du module. Le profil temporaire isole les données du test.

## Mode bureau

Lance `Configurer-sur-le-bureau.cmd` ou `COTW-Rare-Hunter.exe --desktop` pour consulter les populations enregistrées sur disque. Le mode bureau demande de sélectionner le profil et la réserve. Le mode `--demo` utilise des données fictives.

[Guide du mode bureau](docs/mode-bureau.md) · [Architecture](docs/architecture.md) · [Organisation du code](crates/cotw-ingame/FEATURES.md)

## Licence et crédits

Projet sous [licence MIT](LICENSE). Les adaptations et les dépendances sont détaillées dans [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voir aussi [l’historique des versions](CHANGELOG.md).

Projet communautaire indépendant d’Avalanche Studios, d’Expansive Worlds et de Valve. Les noms du jeu et des espèces servent à identifier la compatibilité.

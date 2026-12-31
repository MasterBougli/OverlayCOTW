# COTW Rare Hunter

Prototype Windows x64 en français pour theHunter: Call of the Wild. Le mode intégré utilise Direct3D 11 et lit la population en mémoire. **Version de test solo. Les médailles potentielles et les pelages sont des estimations.**

## Démarrer

Depuis les sources, exécuter `scripts/build.ps1` puis `scripts/package.ps1` dans PowerShell. Le dossier portable est créé sous `dist/`. Les prérequis Windows sont détaillés dans la section compilation.

En mode normal, aucun menu Rare Hunter n’est créé sur le bureau :

1. Lancer COTW et rester dans une session solo.
2. Lancer **COTW-Rare-Hunter.exe**, en gardant **cotw_ingame.dll** à côté. Le chargeur vise uniquement l’exécutable de l’installation Steam détectée, build 27286122 identifié par son empreinte.
3. Le menu est dessiné dans le rendu du jeu. **Inser** l’ouvre ou le ferme ; **Fin** retire le module sans fermer le jeu.
4. Cocher **Afficher les compteurs** et **Informations de l’animal repéré**. Les réglages existants sont conservés, même si les deux cases étaient décochées. Sélectionner des raretés, puis fermer le menu avec **Inser** pour dégager la vue.
5. Le compteur affiche les animaux retenus sur la population chargée en mémoire, y compris les animaux jamais repérés. Il est actualisé toutes les deux secondes environ. **F8** masque ou réaffiche les compteurs. **F9** force la prochaine lecture. Aucun profil de sauvegarde à sélectionner.
6. Repérer un animal aux jumelles. La fiche est indépendante des filtres et de F8. Elle peut indiquer espèce, sexe, difficulté, classe, poids et score de base, médaille possible et pelage estimé. Seuls les libellés de difficulté 1 et 2 et l’état calme ont été vérifiés. Les autres difficultés sont numériques.

Une incohérence entre les listes annule le décompte jusqu’à la prochaine lecture. Les compteurs utilisent exclusivement la mémoire du jeu. Si le problème persiste, consulter le statut **Réserve en direct** et les dernières lignes de `%LOCALAPPDATA%\COTW-Rare-Hunter\ingame.log`. Voir [l’état de l’intégration](docs/integration_ingame.md).

Le bandeau affiche une icône par catégorie non vide, dans l’ordre du menu. Couronne, étoile, diamant, médailles et empreintes reprennent les couleurs du menu. Chaque individu est compté une seule fois. La fiche indépendante se place à droite à 36 % de la hauteur, sous la zone prévue pour les jumelles. Cette position dépend de la taille de l’écran, pas de l’échelle de l’interface de COTW.

### Suivi et records · F10

- **Réserve** détaille les effectifs de la réserve chargée en solo, par espèce. Le total inclut tous les individus en mémoire, même sans position ou estimation. La répartition suit les cases cochées et la priorité du bandeau. Une erreur de lecture vide les effectifs.
- **Récoltes** affiche les prises locales de la plus récente à la plus ancienne avec la médaille du journal et le pelage. Une nouvelle médaille doit être identique sur deux lectures. Une espèce dont le libellé est inconnu conserve son identifiant et sa médaille.
- **Records et défis** compare les records aux maximums par espèce. Cocher **Toutes les espèces du catalogue, DLC inclus** pour afficher aussi les espèces sans récolte. Le catalogue est intégré et indépendant des achats. Une réserve absente de la partie ne fournit aucun effectif en direct. Le module ne donne pas accès aux DLC.

**F10** ouvre les records ou revient au menu principal. Après la première lecture, le suivi automatique enregistre les nouvelles récoltes confirmées, même quand les menus sont fermés. Les prises déjà présentes au démarrage et les simples repérages restent hors du défi. Le statut indique la source. Le module privilégie le journal en mémoire et lit uniquement `hunting_log_adf` en secours si un seul profil est identifiable. Un pelage ambigu garde son nom sans modifier le record de rareté. Les maximums et les classes de rareté des pelages proviennent du catalogue local. Les records de médaille et de pelage peuvent provenir de deux prises différentes.

Définir les deux objectifs, cliquer sur **Nouveau défi** et confirmer. Une valeur de zéro laisse l’objectif libre. Or ou mieux compte Or, Diamant et Great One. Un Great One fait progresser les deux compteurs. Le nouveau défi recommence à zéro en conservant toutes les récoltes. **Annuler la dernière récolte** retire la dernière prise du défi en cours. **Effacer l’historique** demande confirmation et réinitialise aussi les records. Le journal est local dans `%LOCALAPPDATA%\COTW-Rare-Hunter\recoltes.json`. La copie .bak correspond à la version précédente.

### Filtres par espèce · 0.3.10

Dans Inser, ouvrir « Filtrer les espèces ». Tout sélectionner permet d’exclure des espèces en les décochant. Tout décocher permet de ne garder que les espèces cochées ensuite. Les choix sont communs aux réserves. « Masquer les espèces déjà en Or ou mieux » utilise les récoltes du défi actuel. Un nouveau défi réinitialise ce masquage et conserve les cases manuelles. Les filtres déterminent les animaux retenus dans le bandeau. La population totale, les jumelles et la collecte des trophées restent indépendantes.

Rust et Python ne sont pas nécessaires dans le dossier portable. Windows x64, Direct3D 11 et l’environnement Microsoft Visual C++ sont nécessaires selon la machine. Le module utilise hudhook/MinHook ; les modifications des fonctions de rendu résident dans le processus, sans modification de l’exécutable du jeu sur disque.

## Ancien mode de bureau et diagnostic sur fichiers

**Interface de bureau optionnelle** : lancer `Configurer-sur-le-bureau.cmd` dans le dossier portable, ou `COTW-Rare-Hunter.exe --desktop`. Les écrans ci-dessous restent accessibles via **Options avancées…**. Ne pas modifier simultanément la configuration depuis les deux interfaces. Les silhouettes importées sont réservées au mode bureau.

1. Ouvrir **Paramètres**, choisir le dossier du profil Steam contenant `animal_population_*`, puis **Analyser ce profil**. Le dossier Documents est résolu via Windows, y compris les redirections.
2. Choisir explicitement sa réserve dans **Réserves** ou le tableau de bord. La réserve active n’est pas détectée automatiquement.
3. Dans **Raretés & filtres**, cocher les catégories souhaitées. **Tout sélectionner** et **Great Ones uniquement** sont disponibles.
4. Importer les silhouettes PNG transparentes dans **Silhouettes**, en choisissant l’espèce dans la liste ou en indiquant son identifiant hexadécimal. Le fichier data/species.json contient le référentiel.
5. Pour l’ancien overlay de bureau, jouer en mode fenêtré sans bordure ; son comportement en plein écran diffère de celui du rendu intégré.
6. L’analyse suit les enregistrements du jeu, avec surveillance notify et temporisation ; elle n’est pas instantanée entre deux sauvegardes.

Great Ones seuls activés initialement. Super Rares et autres catégories sont optionnels. Les données inconnues ne sont jamais transformées en valeurs communes. Une absence de résultat est distincte d’une erreur de lecture. En cas d’erreur, le dernier résultat valide reste visible avec un avertissement.

## Catégories et fiabilité

- En jeu, un marqueur associé à la difficulté 10 signale un Great One potentiel. Il reste à vérifier avec un véritable spécimen. En mode bureau, le champ IsGreatOne est direct et FeatureModifiers.Flags est une indication potentielle, masquée par défaut.
- Super Rare : combinaison d’un diamant potentiel et d’un pelage rare estimé.
- Diamant, Or, Argent, Bronze : **potentiels**, à partir du score et des seuils APC. Aucune médaille après récolte n’est garantie.
- Très rare, Rare, Peu commun, Commun : pelage **estimé**, à partir de la graine visuelle et des probabilités APC. Les bandes de fréquence sont une convention communautaire issue de Waypoint, pas un classement officiel universel.

Une espèce non associée au référentiel reste non classée. L’algorithme de pelage est annoncé comme imparfait par sa source ; ses résultats restent toujours des estimations. Quand plusieurs filtres correspondent, l’overlay retient une seule catégorie par individu (Great One prioritaire, puis Super Rare, puis médaille, puis pelage). Les compteurs ne doublonnent pas un individu pour ses différentes catégories.

La lecture des populations réelles a été testée localement. **Une détection positive de Great One doit encore être comparée à une sauvegarde de référence contenant un véritable spécimen** ; un test construit ne prouve pas une détection en jeu.

## Démonstration

Cocher **Mode DEMO** ou lancer avec `--demo`. Les données sont fictives et séparées des populations réelles : un cerf Great One, deux élans Great Ones, un ours Super Rare et des exemples des autres catégories. Les silhouettes géométriques sont des créations temporaires et ne proviennent pas du jeu. L’overlay porte la mention DEMO.

La démo permet de régler les couleurs, la position, les compteurs, le halo et les filtres sans jeu installé. Elle n’est pas un scanner.

## Overlay et raccourcis

Mode normal : menu et compteurs rendus par Dear ImGui dans la swap chain Direct3D 11 du jeu. Aucun HWND Rare Hunter visible supplémentaire. Le menu ouvert filtre les messages clavier/souris/raw input ; le comportement des périphériques interrogés directement par le jeu reste à vérifier en partie. Inser ferme le menu et rend ces messages au jeu. Fin termine les services puis demande la suppression des intercepteurs et le déchargement.

Mode `--desktop` : fenêtre Win32 topmost, layered, transparent, noactivate, toolwindow ; rendu BGRA prémultiplié via UpdateLayeredWindow.

- F8 : afficher ou masquer l’overlay.
- F9 : relire les populations.
- F10 : mettre la fenêtre principale au premier plan.

Les conflits de raccourcis apparaissent dans Paramètres. Fermer l’application libère les raccourcis. Le changement de touche et F11 déplacement ne sont pas encore implémentés. La position se règle dans Personnalisation.

Le moniteur de la fenêtre au premier plan sert au positionnement. Huit ancrages et un mode personnalisé sont disponibles ; les décalages personnalisés sont limités au moniteur. Les coordonnées sont actuellement en pixels physiques ; le suivi DPI et le choix explicite d’un écran restent à valider/améliorer.

## Silhouettes et modèles

Le cache conserve un masque blanc avec alpha, la couleur étant appliquée à l’affichage. Les imports opaques sont refusés ; détourer une capture avec un outil externe puis importer son PNG transparent. Le masque est recadré et son manifeste documente sa provenance et son empreinte.

La découverte des archives .arc/.tab et la lecture native des index TAB v3 sont disponibles. Les 151 index de l’installation terminée (build Steam 27286122) ont passé les tests en lecture seule. L’identification des ressources animales, l’extraction des modèles, l’assemblage corps/bois et le rendu Blender ne sont **pas implémentés**. Aucun modèle original n’est livré. Sans silhouette importée, la détection apparaît dans l’interface mais pas comme animal approximatif dans l’overlay réel.

Les imports SVG, le détourage assisté, la suppression de cache depuis l’interface et la génération automatisée restent à développer.

## Données locales

`%LOCALAPPDATA%/COTW-Rare-Hunter/` :
- config.json et sauvegarde config.bak ;
- history.sqlite (variations de population, heures UTC) ;
- cache/silhouettes/ (PNG et manifestes).

La configuration possède un schéma versionné ; une version inconnue est refusée et préservée. La démo n’est jamais enregistrée comme détection réelle. L’historique actuel compte les apparitions/retraits par réserve, pas encore tous les attributs de chaque animal.

Rare Hunter ne lance aucun serveur, ne collecte aucune télémétrie et n’écrit pas dans les sauvegardes. La DLL lit la population en mémoire et intercepte la présentation Direct3D 11. Utiliser uniquement en solo. Les fichiers de population servent exclusivement au mode bureau et au diagnostic explicite.

## Compiler

Rust stable 1.98 ou plus récent avec Edition 2024, cible x86_64-pc-windows-msvc et Visual Studio Build Tools C++/Windows SDK. Consulter scripts/setup.ps1, scripts/build.ps1 et scripts/package.ps1.

```powershell
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

Le build du workspace produit l’exécutable et `cotw_ingame.dll`. Un test indépendant du jeu est disponible : `cargo build --workspace --examples --locked`, puis `target/debug/examples/dx11_host.exe`. Il charge la vraie DLL de `target/debug`, inspecte les pixels du back buffer, redimensionne et demande un déchargement propre. Pour isoler ses paramètres, utiliser un dossier LOCALAPPDATA de test. L’hôte est un outil de validation, pas le menu livré à l’utilisateur.

Validation optionnelle sur des fichiers personnels, toujours en lecture seule :

```powershell
$env:COTW_TEST_SAVE_DIR = 'C:\chemin\vers\profil'
cargo test -p cotw-parser --locked -- --nocapture
cargo run -p cotw-app --locked -- --scan 'C:\chemin\vers\profil'
```

Ne pas ajouter les sauvegardes ou les ressources propriétaires au dépôt. Le dossier research/ est ignoré ; il sert aux comparaisons locales des lecteurs, sans être nécessaire à l’application.

## Dépannage du mode bureau

- Aucun jeu détecté : terminer l’installation Steam ; le manifeste seul n’est pas une preuve d’installation.
- Aucun résultat : vérifier profil, réserve, filtres et niveau de confiance. La majorité des réserves jamais visitées sont vides.
- Mode bureau uniquement, détections mais overlay vide : importer les silhouettes des espèces correspondantes.
- Overlay invisible hors démo : le jeu doit être au premier plan par défaut.
- Erreur de format/version : ne pas forcer une analyse avec des offsets supposés ; fournir une copie de référence pour développer une prise en charge documentée.
- Sauvegarde verrouillée : trois tentatives ; au prochain enregistrement, notify relance l’analyse.
- Raccourci en conflit : fermer le logiciel qui l’a enregistré ; les touches ne sont pas reconfigurables dans ce prototype.

Architecture, formats, sources et limitations : voir docs/. Les dépendances et adaptations MIT sont recensées dans THIRD_PARTY_NOTICES.md.

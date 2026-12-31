# Architecture

Workspace de neuf crates, Rust Edition 2024. Version centralisée dans Cargo.toml, héritée par toutes les crates.

- cotw-core : animaux, populations, niveaux de confiance, identités de comparaison, référentiels.
- cotw-parser : décompression bornée, schéma ADF auto-descriptif, parcours population/groupes/animaux.
- cotw-rarity : règles Great One et Super Rare, évaluation des dix filtres, estimations de pelage/médaille.
- cotw-platform : dossiers connus Windows, registre Steam, KeyValues, profils, processus et premier plan.
- cotw-assets::asset_pipeline : découverte d’archives, import PNG, recadrage alpha et manifeste.
- cotw-overlay : fenêtre Win32, GDI, composition alpha, raccourcis.
- cotw-app : interface eframe, worker notify, configuration et SQLite.
- cotw-runtime contient les réglages partagés et la surveillance des fichiers réservée au bureau.
- cotw-ingame : DLL Direct3D 11, menu Dear ImGui et compteurs intégrés, service de classification en arrière-plan. Le chargeur est isolé dans cotw-platform::ingame ; cotw-app lance ce mode par défaut et n’ouvre eframe qu’avec --desktop/--demo.

En mode bureau, le service de lecture reçoit les demandes par canal standard. notify déclenche après 700 ms sans nouvel événement pertinent. Les lectures échouées sont réessayées trois fois, avec 200 ms d’intervalle. Deux lectures doivent produire la même empreinte avant publication. Le thread graphique ne décompresse pas les populations. Le service se termine explicitement à la fermeture.

L’interface utilise un rafraîchissement de contrôle de 500 ms pour recevoir les résultats/raccourcis. Les textures d’aperçu sont conservées et ne sont recalculées que si les paramètres ou données changent. Le rendu overlay est CPU/2D, sans scène 3D permanente. Un plafond de 20 groupes est appliqué au rendu ; une pagination/adaptation sur petits écrans reste à faire.

Les graines visuelles ne sont pas garanties uniques. La comparaison emploie un multiensemble des clés espèce/ID non nul/graine/sexe. Les doublons identiques gardent leur multiplicité, sans inventer un identifiant stable. Le changement d’attributs à identité identique n’est pas considéré comme une apparition d’animal.

Les API unsafe de notre code résident dans cotw-platform, cotw-overlay, le lecteur local et le point d’entrée de cotw-ingame et son hôte de test. Les blocs documentent leurs pointeurs/handles ; hudhook encapsule les intercepteurs Direct3D et le renderer. Le point d’entrée DLL ne fait qu’amorcer un thread : configuration, scanner et graphisme sont initialisés hors du verrou du chargeur Windows. Les fichiers de sauvegarde sont ouverts via File::open uniquement.

Le module intégré lit les données du jeu courant en mémoire. Il ne lance pas le service de surveillance de fichiers, réservé au bureau. La population est interrogée environ toutes les deux secondes et la cible toutes les 100 ms si la fiche est activée. Son service reçoit les modifications de configuration par canal, temporise les sauvegardes et publie des instantanés ; le thread graphique ne parcourt ni les populations ni les PNG. Les textures sont chargées une fois par espèce. Fin arrête et joint les services avant de demander le déchargement à hudhook.

# Historique

## 0.3.10
- Retrait des zones de recherche, des commandes de carte et des lectures de position associées.
- Filtres par espèce, compteurs, fiche des jumelles et récoltes automatiques en solo.

## 0.3.9
- Survol des territoires avec rareté et effectifs par espèce, sans révéler les positions précises.
- Contours renforcés et panneau compact en haut de la carte. F7 réutilise la dernière échelle au même zoom, depuis l’icône du chasseur.
- Vérification du calage avec deux relevés de la carte de Balmont.

## 0.3.8
- Zones de recherche irrégulières à la place du repère personnel. Calage manuel avec F6 sur la carte solo.
- Choix ou exclusion d’espèces dans les compteurs et sur la carte. Masquage facultatif des espèces ayant déjà obtenu Or, Diamant ou Great One pendant le défi en cours.
- Le total de la réserve et la collecte automatique des trophées restent indépendants des filtres.

## 0.3.7
- F10 présente les effectifs par espèce, les récoltes individuelles et les records avec affichage optionnel du catalogue complet, DLC inclus.
- Correspondance des libellés du jeu et des noms abrégés avec les fiches du catalogue local.
- Vérification de la médaille sur deux lectures. Un identifiant d’espèce inconnu ne bloque plus les autres prises du journal.

## 0.3.6
- Correction des médailles du journal et du calcul des défis. Une prise Argent ne compte plus pour Or. Le déchargement tient compte des touches du processus actif uniquement.
- Le suivi retire le point précédent avant chaque déplacement, vérifie que la carte est libre puis confirme la nouvelle position. Garder les jumelles en main pendant le suivi.
- Priorité à la cible des jumelles si elle correspond aux filtres, actualisation à l’ouverture du menu et décompte des déplacements confirmés du repère.

## 0.3.5
- Récoltes automatiques en solo depuis le journal en mémoire, avec lecture de hunting_log_adf en secours. Détection des doublons et conservation des records.
- Protection des commandes de jeu dans les deux menus et pendant leur fermeture.
- Repère et suivi limités aux animaux chargés dont les positions concordent avec la simulation. Les compteurs gardent la population entière.
- Code du module en jeu réparti par fonctionnalité. Voir [le guide des fichiers](crates/cotw-ingame/FEATURES.md).

## 0.3.3
- Compteurs en ligne avec un pictogramme par rareté et au moins deux chiffres. La fiche de la cible est indépendante à droite, sous le panneau de repérage.
- Le ping exige une cible aux jumelles ou un mouvement récent entre deux lectures compatibles. Un avertissement signale un point fixe depuis huit secondes. La correspondance avec l’animal sur le terrain reste expérimentale.
- Records et défis avec F10, saisie manuelle des récoltes confirmées, comparaison aux maximums du catalogue et historique local. Or ou mieux inclut Diamant et Great One. Repartir à zéro pour un défi conserve les records.

## 0.3.2
- Nouvelle case « Suivre l’animal » sous le bouton de ping. Désactivée par défaut, elle est enregistrée avec les préférences.
- Après un ping confirmé, le suivi vérifie le même animal environ une fois par seconde et déplace le point à partir d’un mètre de déplacement horizontal.
- Arrêt en cas de perte de l’animal, de changement de réserve ou de modification manuelle du repère. Décocher la case laisse le dernier point sur la carte.
- Tests hors jeu sur la cadence, l’identité et les interruptions. Le déplacement réel reste à valider en partie solo.

## 0.3.1
- Repère personnel expérimental en solo via la commande native de COTW. La pose en partie reste à vérifier.
- Sélection de l’animal localisable le plus proche dans les raretés cochées ou dans une seule de ces catégories. Aperçu de l’espèce et de la distance.
- Relecture de l’identité et de la position de l’animal avant la commande. Refus si un repère existe, si les données changent ou si une session multijoueur est détectée.
- Expiration de la commande après trois secondes et contrôle des coordonnées enregistrées dans la carte avant confirmation.

## 0.3.0
- Lecture expérimentale de la population en mémoire du jeu solo et contrôle de cohérence des listes. Le mode intégré ne consulte plus les sauvegardes.
- Fiche liée à la cible des jumelles, indépendante de la visibilité des compteurs. Les médailles, pelages et Great Ones restent estimés.
- Compteurs avec total, groupes par catégorie si la liste est trop longue et actualisation avec F9. Affichage du statut en jeu et dans ingame.log.
- Version SAVE 00341639 prise en charge pour les outils de bureau.
- Validation en partie encore nécessaire. Le bouton de repère reste désactivé.

## 0.2.0
- Mode intégré Direct3D 11 : menu et compteurs dessinés dans la swap chain, via cotw_ingame.dll.
- Le lancement normal charge le module dans COTW ; l’interface de bureau est désormais explicite via --desktop.
- Inser ouvre/ferme le menu, F8 contrôle l’overlay, F9 relance le scanner et Fin demande le déchargement.
- Le menu intégré conserve les huit ancrages, les cases de rareté, la préférence de fiche et le futur waypoint réel.
- Scanner et configuration partagés dans cotw-runtime ; lectures et sauvegarde des paramètres sur des threads dédiés.
- Les silhouettes importées sont chargées comme textures ; sans silhouette, les compteurs restent lisibles en texte.
- Chargeur limité à l’exécutable Steam local identifié, build 27286122 ; détection d’un module déjà chargé.
- Hôte Direct3D 11 de validation des pixels du menu, du redimensionnement et du déchargement.
- Le dossier portable inclut la DLL. L’accès aux attributs de l’animal ciblé et le waypoint restent à connecter.

## 0.1.2
- Menu principal simplifié : position, cases de rareté, préférence de fiche animal et sélection de catégorie pour un futur repère réel en jeu.
- Huit ancrages de l’overlay et position personnalisée, avec maintien dans les limites du moniteur ; anciennes positions conservées.
- Accès séparé aux options avancées. Fiche ciblée et waypoint signalés comme non disponibles ; aucun faux ping présenté comme réel.
- Étude statique locale de l’intégration solo Direct3D 11/DXGI, du repérage et du waypoint ; injection non implémentée.
- Un dossier sans populations conserve un message explicite au lieu d’annoncer une analyse réussie.
- Les événements de lecture et les fichiers de sauvegarde annexes ne relancent plus l’analyse ; les événements des anciens profils sont ignorés.
- Changer de profil arrête l’ancienne surveillance et réinitialise les informations affichées.
- Les erreurs de surveillance restent visibles après l’analyse et une relance réessaie l’abonnement aux fichiers.
- Les erreurs d’écriture de l’historique ne sont plus écrasées par le statut de fin d’analyse.
- Tests de régression pour la surveillance, le changement de profil et les statuts.

## 0.1.1
- Prototype Rust natif : lecture SAVE/ADF, interface française, surveillance et overlay Windows.
- Sélection multiple de toutes les raretés demandées : Great One, Super Rare, Diamant, Or, Argent, Bronze, Très rare, Rare, Peu commun, Commun.
- Distinction explicite entre drapeau direct, détection potentielle, estimation et données de démonstration.
- Import PNG transparent et cache alpha ; extraction 3D encore indisponible.
- Validation initiale sur les sauvegardes locales, sans les modifier.

## 0.1.0
- Initialisation du workspace, sans version préalable dans le dossier vide.

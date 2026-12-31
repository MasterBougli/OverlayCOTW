# Mode bureau

## Choisir une réserve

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

## Dépannage du mode bureau

- Aucun jeu détecté : terminer l’installation Steam ; le manifeste seul n’est pas une preuve d’installation.
- Aucun résultat : vérifier profil, réserve, filtres et niveau de confiance. La majorité des réserves jamais visitées sont vides.
- Mode bureau uniquement, détections mais overlay vide : importer les silhouettes des espèces correspondantes.
- Overlay invisible hors démo : le jeu doit être au premier plan par défaut.
- Erreur de format/version : ne pas forcer une analyse avec des offsets supposés ; fournir une copie de référence pour développer une prise en charge documentée.
- Sauvegarde verrouillée : trois tentatives ; au prochain enregistrement, notify relance l’analyse.
- Raccourci en conflit : fermer le logiciel qui l’a enregistré ; les touches ne sont pas reconfigurables dans ce prototype.

[Retour au README](../README.md)

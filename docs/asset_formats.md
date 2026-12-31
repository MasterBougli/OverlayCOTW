# Pipeline de ressources

Le module Rust asset_pipeline découvre les fichiers .arc/.tab localement, sans suivre les liens symboliques, avec profondeur limitée. Les formats Apex/ADF/AVTX/AVAM/AVSA et les convertisseurs doivent être étudiés sur la version réellement installée avant tout parseur d’archives.

Référence exploratoire : DECA, https://github.com/kk49/deca. Les licences du composant précis et les conditions du jeu doivent être vérifiées avant son intégration. Le lecteur TAB v3 est une réimplémentation Rust du schéma DECA ff_arc_tab.py sous MIT ; sa licence est conservée. Aucun modèle propriétaire n’est distribué.

État opérationnel : import PNG transparent, conversion en masque blanc alpha, recadrage, cache par espèce et manifeste avec source, empreinte SHA-256, date, dimensions, provenance et fidélité non vérifiée.

Index TAB v3 implémenté : signature TAB zéro, version 2/1, alignement 2048 ou 4096 ; entrées de 12 octets (hash de nom, offset ARC, taille). Chaque région est vérifiée contre la taille de l’ARC. Les noms ne sont pas déduits des hashes. Les variantes TAB v4/v5 ne sont pas prises en charge par cette API explicitement v3.

Non implémenté : identification des ressources animales, extraction, conversion 3D, association corps/bois/cornes, rendu glTF/Blender, poses et variantes individuelles. L’interface l’indique explicitement. Les archives absentes pendant une installation ne bloquent pas le lecteur de populations.

Les silhouettes de démo sont dessinées par le code avec des polygones originaux très simplifiés. Elles ne sont utilisées qu’en mode démo et ne représentent pas les modèles originaux. Le mode réel exige un PNG importé ; aucun modèle approximatif n’y est substitué silencieusement.

Le cache applique la couleur au rendu. Réimporter remplace le masque de l’espèce ; l’invalidation automatique à la mise à jour du jeu n’est pas encore implémentée.


Installation terminée : build Steam 27286122, code_final 3413561, archives 3412188. Les 151 fichiers TAB totalisent 1 163 424 octets ; les fichiers ARC sont consultés par leurs métadonnées. Aucune ressource n’a été extraite.

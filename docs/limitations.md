# État du prototype

Version 0.3.10 — test solo sur le build Steam 27286122. Les compteurs et médailles de la réserve restent des estimations.

Dans le mode bureau uniquement, workspace Rust, lecteur SAVE/ADF natif, contrôles de limites, profils Documents/OneDrive, détection Steam multi-bibliothèques, processus/ premier plan, sélection manuelle de réserve, dix filtres de rareté, estimations APC, surveillance debounced, dernier résultat valide conservé, interface française, mode démo isolé, overlay Win32 alpha, lecture native des index TAB v3, import PNG/cache, historique agrégé, sauvegarde automatique des paramètres, F8/F9/F10.

À valider : détection positive d’un vrai Great One, concordance des seuils et pelages avec la version actuellement installée, comportement de l’overlay en partie, multi-écran et DPI, performances FPS, lancement sur un Windows vierge.

À développer : extraction originale des modèles, génération automatique, import SVG/capture et détourage intégré, assistant séquentiel complet, réserve active automatique, sélection d’écran, raccourcis reconfigurables et F11, zone de notification, démarrage Windows, notifications sonores et animation d’alerte, historique détaillé par individu, journalisation persistante/rotation, traduction anglaise, cache invalidé selon le build, silhouette spécifique aux trophées individuels, icône de fichier exécutable originale et installateur.

Les probabilités de pelage et les bandes de fréquence sont une estimation communautaire ; aucune certitude de médaille récoltée ou de pelage rare n’en est déduite. La source APC qualifie explicitement son algorithme de pelage d’imparfait. Les noms abrégés non associés au catalogue APC ne sont pas classés.

Le module intégré lit la population en mémoire et affiche les compteurs dans le rendu Direct3D 11. Les sauvegardes sont consultées en lecture seule.

Le jeu était en cours d’installation lors de l’initialisation. L’installation est maintenant terminée ; les 151 index TAB v3 ont été validés localement. Les travaux sur la 3D ne peuvent pas être déclarés terminés sans les ressources locales.

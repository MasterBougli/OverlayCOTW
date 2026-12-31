# Étude de l’intégration en jeu — solo

## Intégration actuelle

**0.3.10 · version de test solo pour le build Steam 27286122**

Dans Inser, ouvrir « Filtrer les espèces ». Tout sélectionner permet d’exclure des espèces en les décochant. Tout décocher permet de ne garder que les espèces cochées ensuite. Les choix sont communs aux réserves. « Masquer les espèces déjà en Or ou mieux » utilise les récoltes du défi actuel. Un nouveau défi réinitialise ce masquage et conserve les cases manuelles. Les filtres déterminent les animaux retenus dans le bandeau. La population totale, les jumelles et la collecte des trophées restent indépendantes.

### Menus et récoltes

F10 regroupe les onglets Réserve, Récoltes et Records et défis. Le catalogue local couvre 131 fiches sans vérifier les achats. Les compteurs utilisent exclusivement la population chargée. Les libellés complets et abrégés sont rapprochés dans le même index. Pour les nouvelles prises, la médaille doit être stable sur deux lectures et le score peut varier entre les sources. Un libellé d’espèce inconnu conserve un identifiant sans bloquer les autres entrées.

Les deux menus neutralisent les commandes de jeu pendant la navigation. Après la fermeture, les commandes clavier et souris surveillées doivent être relâchées pendant deux images consécutives.

F10 indique la source du journal et le nombre de lignes lues. Le lecteur prend la première liste comme référence, puis exige deux lectures successives pour ajouter une nouvelle prise. Le journal en mémoire est prioritaire. En cas d’indisponibilité, seul le journal de chasse d’un profil unique peut être lu, en solo. Les données de l’overlay restent dans `recoltes.json`. Les anciens records sont conservés au lancement d’un défi. Le rang Great One doit encore être confirmé sur une nouvelle prise en jeu.

### Population et fiche de l’animal

Le lecteur vérifie les identifiants, les doublons et la stabilité de l’index de la réserve avant de publier les effectifs. La fiche des jumelles vérifie l’espèce, le sexe et le statut Great One de la cible. Une lecture instable efface les données concernées.

## Références techniques

- [Microsoft : interface IDXGISwapChain, présentation et redimensionnement](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nn-dxgi-idxgiswapchain).
- [Microsoft : IDXGISwapChain::Present](https://learn.microsoft.com/en-us/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-present).
- [Microsoft : bonnes pratiques pour les DLL et restrictions de DllMain](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-best-practices).

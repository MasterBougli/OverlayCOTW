# SAVE et ADF : éléments vérifiés

Sources : Waypoint cotw/save.py, cotw/adf.py (MIT), APC apc/adf.py (MIT). Voir sources.json.

Conteneur SAVE : magic à 0, version little-endian u32 à 4, taille décompressée à 8, tag COMP à 16, flux zlib à 32. Le préfixe décompressé observé est 01 01 00 00 00. Les offsets du document sont relatifs au début ADF après ces cinq octets.

Le lecteur de bureau reconnaît les versions locales 0x002D9CFD et 0x00341639 ainsi que 0x00335D13, documentée par Waypoint. Le module en jeu ne lit pas ces fichiers. Un numéro inconnu est refusé. Il ne faut pas confondre version du conteneur et build Steam courant : les sauvegardes locales peuvent provenir d’une ancienne installation.

ADF v4 : magic entier 0x41444620, version 4, taille déclarée contrôlée. Table d’instances : entrées de 24 octets. Définitions : en-tête de 40 octets, champs de 32 octets, noms référencés dans un dictionnaire avec longueurs et terminateurs.

Les noms, tailles et offsets de champs sont lus dans le document, pas supposés à des positions fixes d’animal. Array : slot de 16 octets, offset relatif à la racine d’instance, valeur indicative à +4, nombre d’éléments à +8. La valeur indicative de capacité ne borne pas le nombre sérialisé ; cette observation est confirmée par le test local. Toutes les régions sont contrôlées contre les limites de l’instance.

Parcours : Populations / NameHashId / Groups / Animals. Champs optionnels : Id, Gender, Weight, Score, VisualVariationSeed, IsGreatOne, FeatureModifiers.Flags. Les poids/scores négatifs ou non finis sont refusés. Une valeur Great One différente de 0 ou 1 reste inconnue.

APC lit IsGreatOne == 1, ou FeatureModifiers.Flags == 1 en ancien format. Le champ direct constitue une preuve de drapeau dans la sauvegarde, pas une preuve d’observation en jeu. L’ancien Flags est classé potentiel jusqu’à validation positive indépendante. Le poids, le score, une espèce inconnue ou un pelage ne suffisent jamais à confirmer un Great One.

La décompression est bornée à 64 Mio, checksum zlib et fin de flux exigés ; entrée limitée à 64 Mio ; pas d’acceptation d’octets supplémentaires. Définitions, champs, noms et tableaux ont des plafonds. Les types non reconnus produisent une erreur explicite.

À ne pas reprendre aveuglément : la règle Waypoint species == ??? et ses médailles basées sur le percentile relatif. Ces heuristiques ne sont pas utilisées.

Identifiants d’espèces : table NameHashId de Waypoint ; les entrées ??? restent inconnues. L’association aux données APC exige une correspondance normalisée du nom et n’invente pas d’alias.

## Journal de chasse en secours

Le mode intégré peut lire `hunting_log_adf` en cas d’échec de la lecture du journal en mémoire. Seule la liste récente `HuntingLog_2.HarvestHistory` est utilisée. Le classement par espèce pourrait contenir plusieurs fois une même prise. L’identité de la prise associe la date, l’espèce, le pelage et la région pour éviter un doublon lors d’un changement de source. Le score estimé ne détermine pas la médaille.

$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Métadonnées indisponibles' }
    $version = ($metadata.packages | Where-Object name -eq 'cotw-app').version
    $packageDir = Join-Path (Get-Location) "dist/COTW-Rare-Hunter-$version-win64"
    New-Item -ItemType Directory -Force -Path $packageDir | Out-Null
    $executable = Join-Path (Get-Location) 'target/release/COTW-Rare-Hunter.exe'
    if (-not (Test-Path -LiteralPath $executable)) { throw 'Compiler avec scripts/build.ps1 avant le packaging' }
    Copy-Item -LiteralPath $executable -Destination $packageDir
    $module = Join-Path (Get-Location) 'target/release/cotw_ingame.dll'
    if (-not (Test-Path -LiteralPath $module)) { throw 'Module en jeu absent : compiler tout le workspace avec scripts/build.ps1' }
    Copy-Item -LiteralPath $module -Destination $packageDir
    Set-Content -LiteralPath (Join-Path $packageDir 'Configurer-sur-le-bureau.cmd') -Encoding ascii -Value '@"%~dp0COTW-Rare-Hunter.exe" --desktop'
    foreach ($file in @('README.md','LICENSE','THIRD_PARTY_NOTICES.md','CHANGELOG.md')) {
        Copy-Item -LiteralPath $file -Destination $packageDir
    }
    Copy-Item -LiteralPath 'data' -Destination $packageDir -Recurse -Force
    Copy-Item -LiteralPath 'docs' -Destination $packageDir -Recurse -Force
    Copy-Item -LiteralPath 'third-party-licenses' -Destination $packageDir -Recurse -Force
    @"
COTW Rare Hunter $version — test solo, Steam 27286122

1. Extraire le dossier complet et laisser cotw_ingame.dll à côté de l'exécutable.
2. Ouvrir une réserve en solo puis lancer COTW-Rare-Hunter.exe.
3. Cocher « Afficher les compteurs » et « Informations de l’animal repéré ».
4. Choisir les raretés souhaitées. Pour le premier test, inclure « Commun ».
5. Fermer le menu avec Inser et repérer un animal aux jumelles.

Inser ouvre ou ferme le menu. F8 masque ou montre les compteurs.
F9 actualise les données. Fin décharge le module.
Les compteurs utilisent uniquement la mémoire du jeu.
Les pelages, les médailles et les Great Ones restent estimés.

Les compteurs sont regroupés par rareté sur une ligne. La fiche apparaît à droite.
F10 ouvre les onglets Réserve, Récoltes et Records et défis.
Cocher « Toutes les espèces du catalogue, DLC inclus » pour voir les maximums.
Seule la réserve chargée en solo fournit les effectifs en direct.
Les nouvelles récoltes sont enregistrées automatiquement après deux lectures concordantes.
Le journal est lu en mémoire, avec hunting_log_adf en lecture seule en secours.
Les prises déjà présentes à la première lecture ne sont pas ajoutées.
Or ou mieux inclut les Diamants et Great Ones. Un Great One compte pour les deux objectifs.
Nouveau défi remet les compteurs à zéro et conserve les records. Objectif 0 = libre.
Historique local dans %LOCALAPPDATA%\COTW-Rare-Hunter\recoltes.json.

Filtres par espèce
Dans Inser, ouvrir « Filtrer les espèces ». Tout sélectionner permet d’exclure des espèces en les décochant. Tout décocher permet de ne garder que les espèces cochées ensuite. Les choix sont communs aux réserves. « Masquer les espèces déjà en Or ou mieux » utilise les récoltes du défi actuel. Un nouveau défi réinitialise ce masquage et conserve les cases manuelles. Les filtres déterminent les animaux retenus dans le bandeau. La population totale, les jumelles et la collecte des trophées restent indépendantes.

En cas de souci, relever le message « Réserve en direct » et consulter
%LOCALAPPDATA%\COTW-Rare-Hunter\ingame.log.

Configurer-sur-le-bureau.cmd lance l'ancien outil basé sur les sauvegardes.
"@ | Set-Content -LiteralPath (Join-Path $packageDir 'LISEZ-MOI.txt') -Encoding utf8
    $checksums = foreach ($name in @('COTW-Rare-Hunter.exe', 'cotw_ingame.dll')) {
        $digest = Get-FileHash -LiteralPath (Join-Path $packageDir $name) -Algorithm SHA256
        "$($digest.Hash)  $name"
    }
    Set-Content -LiteralPath (Join-Path $packageDir 'SHA256SUMS.txt') -Value $checksums -Encoding ascii
    Compress-Archive -LiteralPath $packageDir -DestinationPath "$packageDir.zip" -Force
    Get-FileHash -LiteralPath (Join-Path $packageDir 'COTW-Rare-Hunter.exe') -Algorithm SHA256
    Get-FileHash -LiteralPath (Join-Path $packageDir 'cotw_ingame.dll') -Algorithm SHA256
} finally { Pop-Location }

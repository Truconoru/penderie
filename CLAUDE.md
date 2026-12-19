# Notes pour Claude : projet Penderie

Ce fichier est lu automatiquement par Claude Code au début de chaque session.
Il résume le contexte, les règles de travail et les décisions déjà prises.
Pour un humain, c'est un mémo de reprise du projet.

## Le projet

Application de bureau pour photographier, cataloguer et combiner ses vêtements,
100 % locale et hors ligne. Tauri 2 (Rust) + Svelte 5 + TypeScript + Vite.

La demande complète est dans `docs/CAHIER_DES_CHARGES.md` : la relire avant chaque étape.

## Règles de travail (demandées par l'utilisateur)

- Avancer **étape par étape** (plan en 9 étapes, section 9 du cahier des charges).
  À la fin de chaque étape : montrer le résultat et **attendre la validation** avant la suivante.
- L'utilisateur débute en programmation : expliquer simplement, **en français**.
- Un commit par étape, message « Étape N : … ».
- Mettre à jour `docs/COMPRENDRE_LE_PROJET.md` à chaque étape (journal des étapes,
  sections concernées, glossaire, exercices).
- Noms dans le code en anglais ; commentaires, interface et documentation en français.
  Commenter les parties importantes, pas chaque ligne triviale.
- Si un choix technique paraît mauvais : le dire **avant** de coder, avec les raisons.

## Contraintes non négociables (résumé, détail dans le cahier des charges)

- 100 % hors ligne : aucune requête réseau, aucun CDN, pas de télémétrie, pas de mise
  à jour automatique. CSP stricte, aucun plugin ni permission réseau dans Tauri.
- Pas d'installateur : un zip par OS + scripts setup / uninstall lisibles, commentés
  ligne par ligne, sans droits administrateur, sans service système.
- Pas d'UPX, pas d'obfuscation, pas de PowerShell encodé, pas de téléchargement au lancement.
- Données séparées de l'application ; partage uniquement par export de fichiers.

## Décisions prises

| Sujet | Décision |
|---|---|
| Interface | Svelte 5 + Vite, sans SvelteKit. TypeScript 6 (TypeScript 7 n'est pas encore supporté par `svelte-check`). |
| Base de données | SQLite via `rusqlite` (option `bundled`) côté Rust ; l'interface passe par des commandes Tauri. Les photos sont des fichiers dans `data/photos/`, la base ne garde que les chemins. |
| **Emplacement des données** (validé par l'utilisateur le 14/12/2026) | Dossier d'application du compte, **pas** Documents (souvent synchronisé avec OneDrive / iCloud) : Windows `%LOCALAPPDATA%\Penderie\data`, macOS `~/Library/Application Support/Penderie/data`, Linux `~/.local/share/penderie/data`. Bouton « Ouvrir le dossier des données » dans l'app ; chemin écrit dans le LISEZMOI. |
| **Sauvegarde automatique** (validé par l'utilisateur le 14/12/2026, précisé à l'étape 6) | Faite **par l'application au démarrage** : copie datée de `data/`, en gardant les N dernières. **Pas** de tâche planifiée. Étape 6 : **une par jour au plus** (aucune automatique datée d'aujourd'hui) au lieu de « si la dernière a plus de 24 h » (ouverte chaque matin vers 9 h, l'app ne sauvegarderait qu'un jour sur deux) ; écart signalé à l'utilisateur dans le compte rendu de l'étape 6. |
| Polices | Inter et Space Grotesk embarquées (`src/assets/fonts/`, licence OFL jointe). |
| Sécurité réseau | CSP stricte (`src-tauri/tauri.conf.json`), permissions `core:default` uniquement, garde-fou de navigation `src-tauri/src/network_guard.rs` (avec tests). |
| Identifiant de l'app | `fr.penderie.garderobe` |
| Structure de la base (étape 2) | Migrations SQL numérotées dans `src-tauri/migrations/`, version dans `PRAGMA user_version` (`db.rs`). **Ne jamais modifier une migration livrée** : en ajouter une. Base plus récente que l'app → on n'y touche pas (`DatabaseTooNew`). Compteurs « porté » calculés depuis `garment_wears` (jamais stockés). |
| Recherche (étape 2) | Faite en Rust (`garments::list` + `keep_matching`) : sans accents ni majuscules (`text::fold`), tous les mots doivent correspondre ; nom, marque, couleur, catégorie (sing. + plur.), saisons, étiquettes. |
| Vêtements d'exemple (étape 2) | 11 fiches (13 depuis l'étape 4 : « Manteau en laine » et « Pantalon en velours », pour l'hiver), images dessinées pour le projet (`src-tauri/samples/`, sources SVG, PNG compressés avec pngquant). Ajoutées **une seule fois**, au premier lancement, si la garde-robe est vide (clé interne `samples_offered` dans `settings`). Marquées `is_sample = 1` : « Retirer les exemples » ne touche jamais aux vrais vêtements. Rechargeables depuis l'état vide. `samples::load` ne fait rien si des exemples existent : une garde-robe qui a déjà les 11 ne reçoit pas les 2 nouveaux. |
| Photos (étape 2) | Fichiers dans `data/photos/`, la base garde le nom du fichier. Affichées par le protocole `asset` : `scope` vide dans `tauri.conf.json`, `state.rs` n'autorise que `data/photos/` au démarrage. CSP `img-src` : `'self' asset: http://asset.localhost blob:` (`data:` retiré à l'étape 9 : aucun usage, ni dans le code ni dans `dist/`). Suppression de fichier seulement si nom simple (`is_plain_file_name`). |
| Thème (étape 2) | `light` / `dark` / `system` ; suit le système tant que l'utilisateur n'a pas cliqué ; choix enregistré dans `settings` (clé `theme`). |
| Dossier en mode dev | `Penderie-dev` (`penderie-dev` sous Linux) en compilation debug, pour ne jamais toucher aux vraies données. |
| **Détourage** (étape 3, confirmé par l'utilisateur le 14/12/2026 en validant l'étape) | Modèle **u2netp** (4,6 Mo, Apache 2.0, fichiers et licence dans `src-tauri/models/`), intégré à l'exécutable (`include_bytes!`), exécuté par **tract 0.23** (pur Rust, `multithread-mm`, 8 fils au plus). Entrée 320 × 320, normalisation identique à rembg. Nettoyage : min-max, courbe en S 0,25 → 0,75, îlots < 1/10 du plus grand effacés. IS-Net (179 Mo, 5× plus lent) et RMBG (non commercial) écartés ; planche de comparaison montrée à l'utilisateur. ONNX Runtime écarté (DLL à livrer, téléchargée à la compilation). |
| Numérisation (étape 3) | Tout le traitement en Rust (`src-tauri/src/scan/`) : `photo.rs` (JPEG, PNG, WebP ; HEIC et AVIF refusés avec explication ; 50 Mo et 20 000 px max ; orientation EXIF ; réduction à 1 280 px), `cutout.rs`, `color.rs` (Lab, k-moyennes k = 5 initialisées par quantiles de clarté, vote ΔE94 textile, 2 alternatives), `mod.rs` (brouillons **en mémoire**, 3 max, rien d'écrit avant « Enregistrer » ; PNG recadré, 1 024 px max, sans EXIF ; nom `slug-AAAAMMJJ-HHMMSS.png`, jamais d'écrasement ; fichier supprimé si la fiche échoue). Photos et masques passent par l'**IPC binaire** (`tauri::ipc::Request` / `Response`, en-tête `draft-id`). |
| Webcam et glisser-déposer (étape 3) | `getUserMedia` dans la WebView. `on_permission_request` (`lib.rs`) n'accorde que `Camera`. Linux : `enable_media_stream` de WebKitGTK activé au démarrage. `dragDropEnabled: false` (fenêtre) pour que le glisser-déposer HTML5 marche (WebView2) : la page reçoit le contenu, jamais les chemins. |
| Profils Cargo (étape 3) | `[profile.dev] opt-level = 1` (notre code) et `[profile.dev.package."*"] opt-level = 3, debug = false` (bibliothèques) : sans ça, détourage et PNG 3 à 10 fois plus lents en mode dev et binaire de près de 1 Go. Première compilation ≈ 10 min. |
| **Tenues** (étape 4) | Migration `002_tenues.sql` : `outfits`, `outfit_items` (`slot` = code de catégorie ; index unique partiel « un vêtement par emplacement sauf `accessory` » ; 4 accessoires max, vérifié en Rust), `outfit_days` (`worn` 0/1, `UNIQUE (day, outfit_id)`), et colonne `garment_wears.from_outfit`. **Une tenue = un ensemble unique de vêtements** (`find_or_create`, ids triés) : un look porté 3 fois = 1 tenue, 3 jours. Prévoir : aujourd'hui ou plus tard ; porter : aujourd'hui ou avant (refusé sinon). Porter écrit `from_outfit = 1` (`INSERT OR IGNORE … SELECT`) ; annuler / retirer ne supprime que ces jours-là, et pas ceux d'une autre tenue portée le même jour. `garments::record_wear` supprimé. `tidy` (dans la transaction de suppression d'un vêtement) : tenue vide supprimée, tenues devenues identiques fusionnées (« portée » l'emporte), tenue sans jour supprimée. |
| **Saison et hasard** (étape 4) | Pas de météo (hors ligne). Saison = mois entiers, hémisphère nord (`seasonOfDay`), modifiable ; vêtement sans saison = toutes ; hors saison permis mais signalé. `surprise` et `suggest` en Rust (`suggestions.rs`) : emplacements non verrouillés tirés parmi les vêtements de saison, accessoire 1 chance sur 2, 20 essais pour ne pas redonner la tenue affichée ; 3 suggestions autour des pièces délaissées (jamais portées, puis date la plus ancienne, puis moins portées), haut + bas obligatoires. Générateur **SplitMix64 maison** (`random.rs`, pas de crate `rand`), graine = horloge, graines fixes dans les tests. « Aujourd'hui » = `date('now', 'localtime')` de SQLite (`dates.rs`, pas de `chrono`). |
| Écrans Tenues et Planning (étape 4) | État partagé `src/lib/composer.svelte.ts` (emplacements, verrous, saison, `targetDay`), gardé tant que l'app est ouverte. « Créer une tenue avec » (garde-robe) place et verrouille le vêtement, passe à sa saison la plus proche (`nearestSeason`) et tire le reste. Semaine lun-ven (+ week-end). Planning : grille du mois (cadre plein = portée, pointillés = prévue, « +N »), détail du jour, confirmation avant de retirer une tenue portée. Étiquettes posées sur les photos : fond `--color-label-bg` (lisibles sur une vraie photo). |
| **Galerie** (étape 5) | Migration `003_galerie.sql` : `occasions` (office / evening / weekend / sport, données fixes), `looks` (`outfit_id UNIQUE`, `ON DELETE CASCADE`, `is_favorite`, `is_sample`), `look_occasions`, `moodboards` (nom unique `COLLATE NOCASE`, `is_sample`), `moodboard_looks` (`added_at`). **Un look = une tenue enregistrée** : `looks::save` passe par `find_or_create` et renvoie le look existant (`created = false`) si la tenue en est déjà un. « Porté N fois », dernière fois, prochain jour prévu : sous-requêtes sur `outfit_days` (jamais stockés). « Idées » = jamais porté (même si prévu). `tidy` garde les tenues qui sont des looks ; tenues fusionnées → `looks::merge` (cœur : MAX, exemple : MIN, occasions et moodboards réunis). Retirer un look : `looks::delete` puis `tidy`, planning et compteurs intacts. Supprimer un moodboard ne touche pas aux looks. Ordre : looks et moodboards `created_at DESC`, looks d'un moodboard `added_at DESC`. |
| **Mise à plat** (étape 5) | `src/lib/flatlay.ts` (`layoutFlatlay`) : surface « naturelle » par emplacement × proportions de la photo (taille lue par Rust, `PhotoSizes`) ; deux colonnes (gauche : veste puis bas ; droite : haut, accessoires 2 par rangée, chaussures ; sans veste, le haut passe à gauche) ; planche 100 × 125 ; inclinaison −3 à +3° tirée du numéro du vêtement. Même calcul pour l'écran (`Flatlay.svelte`) et l'image exportée. Pas de placement à la main. |
| **Export PNG** (étape 5) | Dessiné par l'interface dans un canvas (`src/lib/lookImage.ts`, 1 200 px de large, couleurs fixes du thème clair). Photos reçues **en octets** (`garment_photo`, seulement `data/photos/`) puis Blob / `blob:` : une image `asset` « marquerait » le canvas (autre origine). PNG renvoyé en IPC binaire (en-tête `look-id`) à `export_look_image` : `check_png` (signature, 40 Mo max), « Enregistrer sous » par **rfd 0.18** côté Rust (`file_dialog.rs`, `default-features = false`, Linux `gtk3`), dossier Images puis dernier dossier (en mémoire, `Exports`), `.png` ajouté si absent (refus si ce nom existe), écriture dans `….penderie-tmp` puis `rename`, messages clairs (disque plein, accès refusé…). « Ouvrir le dossier » : `open_in_file_manager`. **Aucune permission ni CSP en plus.** PNG sans métadonnées (IHDR, sBIT, sRGB, IDAT, IEND). |
| Exemples (étape 5) | Images d'exemple recadrées au plus près du vêtement, remplacées une fois dans `data/photos/` (clé `sample_photos_cropped`). 4 looks d'exemple (« Bureau chic », porté il y a 5 et 12 j ; « Balade au marché », il y a 30 j ; « Dîner en ville » et « Week-end au chalet », idées) + moodboard « Envies d'hiver », ajoutés une fois (clé `sample_looks_offered`), aussi dans une garde-robe de l'étape 4 si les vêtements d'exemple y sont. Retirés avec les exemples (le moodboard est gardé s'il contient d'autres looks). |
| Divers (étape 5) | Cœur : `--color-heart` (#b5523b, sombre #e58b74). Toasts avec bouton d'action (« Voir », « Ouvrir le dossier »). Défaut de l'étape 4 corrigé : « Hors saison » (`SlotCard.svelte`) chevauchait le nom de l'emplacement, déplacé en bas de la photo. Version 0.5.0. |
| **Statistiques** (étape 6) | Recalculées à chaque affichage par `stats::compute` (rien de stocké) : la base lit vêtements + nombre de jours portés + dernier jour, Rust classe. Plus portées : 5 (`PODIUM_SIZE`), jours portés desc, dernier jour desc, nom. Moins portées : 5, **hors podium**, jours asc, dernier jour asc (jamais portées d'abord), date d'ajout, nom. Par catégorie (ordre `sort_order`, total porté) ; par couleur (nombre desc, rang dans la palette). « Pas portées depuis » 1 / 3 / 6 / 12 mois (`DORMANT_MONTHS`) : limite `date(aujourd'hui, '-N months', 'floor')` ; jamais portée = oubliée seulement si ajoutée avant la limite (les autres comptées à part, `recent_unworn_count`) ; tri par dernière activité. Interface `StatsScreen.svelte` + `stats/Bar.svelte` (barres HTML, nombre écrit au bout, `--color-chart`), 8 couleurs puis « Afficher les N autres couleurs », 12 pièces oubliées puis « Afficher les N pièces », « Créer une tenue » (même chemin que depuis la garde-robe). |
| **Archives zip** (étape 6) | Crate `zip` 9.9 avec `default-features = false` et seulement `deflate-flate2-zlib-rs`. Contenu : `penderie-sauvegarde.json` (fiche : `format`, `formatVersion` 1, `appVersion`, `schemaVersion`, `createdAt`, `kind` auto / manuelle / avant-import / export, `counts`), `LISEZMOI.txt` (CRLF, restauration avec et sans Penderie), `data/penderie.db` (deflate), `data/photos/…` (stockées sans recompression). Base copiée par `VACUUM INTO` (`archive::snapshot`, seul moment où la base est verrouillée), zip écrit en arrière-plan dans `….penderie-tmp` + `sync_all` + `rename`. Zip fait à la main accepté (un `penderie.db` avec `photos/` à côté, sans fiche). `archive::extract` : seulement la base et les photos (`is_safe_photo_name` : ASCII, png / jpg / jpeg / webp, noms réservés de Windows refusés), `..` refusé, limites 200 000 entrées, base 1 Go, photo 100 Mo, total 32 Go (`Limits::DEFAULT`). |
| **Sauvegardes** (étape 6) | Dossier `sauvegardes/` **à côté** de `data/` (pas dedans : sinon chaque zip contiendrait les précédents). Noms `penderie-AAAA-MM-JJ-HHhMM-{auto,manuelle,avant-import}[-N].zip` ; `parse_name` strict : Penderie n'efface que ses propres fichiers. Automatique 5 s après le démarrage (`AUTOMATIC_DELAY`), en arrière-plan, si activée et aucune automatique datée d'aujourd'hui (`is_due`), puis `prune` : N dernières automatiques gardées (réglage `backup_keep` 3 / 5 / 10 / 20, défaut 5 ; `backup_enabled` on / off) ; manuelles et avant-import jamais effacées par Penderie. Tri : `created_at` desc, puis date du fichier, puis numéro, puis nom. Échec de la dernière automatique : affiché dans « Tes données », l'app s'ouvre quand même. |
| **Import / restauration** (étape 6) | **Remplacement**, jamais de fusion, en deux temps. `restore::prepare` : extraction dans `import-en-cours/`, `check_database` (signature SQLite, `PRAGMA quick_check`, tables `garments` / `categories` / `settings`, version ≤ dernière migration), migration **de la copie**, aperçu (contenu du zip et données actuelles, « Annuler » focalisé, qui efface `import-en-cours/`). `restore::confirm` : réglages locaux lus (`LOCAL_KEYS` : theme, backup_enabled, backup_keep), sauvegarde « avant-import », fermeture de la base, renommages (10 essais espacés de 500 ms : antivirus / indexation sous Windows) `data/` → `data-remplace-<date>` puis `import-en-cours/` → `data/`, retour arrière si échec, réouverture, `restore_local` (une valeur refusée est oubliée), puis `data-remplace-…` effacé si la sauvegarde avant import existe, sinon gardé en `data-mis-de-cote-<date>` (message à l'utilisateur). `recover_interrupted_import` au démarrage (coupure de courant). Interface rechargée (`src/lib/reload.ts` : message gardé dans `sessionStorage`, `location.reload()`). Restaurer une sauvegarde = le même chemin. |
| Écran « Tes données » (étape 6) | Devient un **écran** (`DataScreen.svelte`, ouvert par « Données stockées sur ce PC » ; `DataDialog.svelte` supprimé) : dossier, export (« Enregistrer sous », `penderie-donnees-AAAA-MM-JJ.zip`, Documents puis dernier dossier), import (« Ouvrir » de rfd, Téléchargements), sauvegardes (interrupteur, nombre gardé, « Sauvegarder maintenant », liste avec Restaurer / corbeille confirmée, « Ouvrir le dossier des sauvegardes »), test du blocage d'internet. `StartupError.svelte` : si la base est abîmée (`restorable` = `is_damaged_data` : DatabaseCorrupt, NotADatabase, Unknown), liste des sauvegardes + « Importer un fichier zip… ». |
| Divers (étape 6) | Statistiques remplace `ComingSoon.svelte` (supprimé). Toasts : durée = max(minimum, 60 ms × longueur + 2 s s'il y a un bouton), minimum 7 s (erreur), 6 s (bouton), 3,5 s ; pause au survol et au focus, reprise avec au moins 2 s ; bouton d'action de 44 px. `--color-dot-ring` (liseré des pastilles de couleur, visible en thème sombre). Pas de nouvelle migration (schéma version 3). Version 0.6.0. |
| **Zip Windows** (étape 7) | `Penderie-<version>-windows-x64.zip`, 13 fichiers **à la racine**, noms ASCII : `Penderie.exe`, `Installer Penderie.cmd`, `Desinstaller Penderie.cmd`, `setup.ps1`, `uninstall.ps1`, `LISEZMOI.md` (`packaging/LISEZMOI.md`), `licences/` (Rust Windows, JavaScript, SDK WebView2, 2 polices OFL, modèle u2netp + son LISEZMOI). Fabriqué par `outils/fabriquer-zip-windows.ps1` (double-clic sur le `.cmd`) : vérifie outils, versions (`tauri.conf.json` = `package.json` = `Cargo.toml`), encodages, licences (`--check`, simple avertissement) ; `npm ci` si `node_modules` manque ; `tauri build --no-bundle` ; version de l'exe = version attendue ; dossier `livraison/Penderie-<v>-windows-x64/` puis zip par `ZipArchive` + `CreateEntryFromFile`, noms écrits avec « / » (pas `Compress-Archive` de PS 5.1, ni `CreateFromDirectory` dont le séparateur dépend d'un réglage .NET) ; taille et SHA-256 affichées. `livraison/` ignoré par Git. |
| **Installation Windows** (étape 7) | Pour le compte seulement, **jamais d'admin** : programme copié dans `%LOCALAPPDATA%\Programs\Penderie` (exe, `uninstall.ps1`, LISEZMOI, licences ; ancien dossier supprimé avant, 10 essais), `Unblock-File` sur le zip extrait puis sur la copie, raccourcis `.lnk` par `WScript.Shell` : menu Démarrer (obligatoire) + Bureau (échec = avertissement), clé `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe` (`UninstallString` = powershell.exe par chemin complet, `-NoProfile -ExecutionPolicy Bypass -File …\uninstall.ps1`, `EstimatedSize` en DWord, `NoModify`/`NoRepair`). Refuse un zip extrait dans un **sous-dossier** du dossier d'installation (extrait dans le dossier lui-même : rien à copier). Version plus ancienne → question (défaut non). WebView2 absent → avertissement. Lancé en admin → avertissement (avec le mot de passe d'un autre compte, `%LOCALAPPDATA%` serait le sien) + « Continuer ? » (défaut oui, pour les PC sans UAC), pas de lancement à la fin. Codes de sortie : 0 réussi / annulé, 2 problème expliqué ; le `.cmd` traite 1 (PowerShell n'a pas pu lancer le script). |
| **Désinstallation Windows** (étape 7) | Liste ce qui part / ce qui reste, confirmation (défaut **non**), `Set-Location` dans le profil, attente de la fermeture. Ordre : raccourcis (seulement ceux dont la cible = l'exe installé, même renommés), programme, clé de registre (après le programme : relançable si échec), cache WebView2 `%LOCALAPPDATA%\fr.penderie.garderobe` (échec toléré). **Garde tout `%LOCALAPPDATA%\Penderie`** (data, sauvegardes, `data-mis-de-cote-…`). Message différent si rien n'était installé. |
| **Scripts .ps1 / .cmd** (étape 7) | `.ps1` : UTF-8 **avec BOM**, CRLF (`.gitattributes`), Windows PowerShell 5.1 (pas de syntaxe PS 7), `$ErrorActionPreference = 'Stop'`, `Set-StrictMode -Version 2.0`, `try`/`catch`, `-LiteralPath`, commentés ligne par ligne, options d'essai `-NoPause`, `-NoLaunch` (setup), `-Yes` (uninstall). `.cmd` : UTF-8 **sans BOM**, CRLF, `echo` sans accents (accents seulement dans les `rem`), `goto` plutôt que blocs `( )`, powershell.exe par chemin complet. Vérifiés sous Linux : analyse syntaxique PS 5.1 + simulation (pwsh, doublures de Windows) de 13 scénarios d'installation / désinstallation et 5 de fabrication (scripts dans le scratchpad, non versionnés). |
| **Licences** (étape 7) | `outils/generer-licences.mjs` (`node`, ~1 min ; `--check` = code 0 / 1) : **cargo-about 0.9.3** (`cargo install cargo-about --locked --features cli`), une liste par système (`packaging/licences/bibliotheques-rust-{windows,macos,linux}.txt`), `about.toml` (licences acceptées, sans *workarounds* : celui de tract perdait les textes hors ligne), `publish = false` + `[private] ignore = true` ; JavaScript = build Vite **en mémoire** (seuls `svelte` et `@tauri-apps/api` sont embarqués) ; `microsoft-webview2-sdk.txt` (licence BSD du chargeur WebView2, compilé dans l'exe MSVC) ; empreinte SHA-256 des « nom version » de `Cargo.lock` et `package-lock.json` (`empreinte-des-dependances.txt`). **À relancer après tout changement de dépendances.** |
| **Infos de l'exe** (étape 7) | `bundle.publisher` « Penderie (projet personnel) » et `bundle.copyright` « Penderie, projet personnel, 2026 » (`tauri.conf.json`) : tauri-build écrit CompanyName, LegalCopyright, ProductName, FileDescription, FileVersion / ProductVersion (= version) et l'icône. Pas de signature, pas d'UPX, pas de `[profile.release]` particulier. Exe ≈ 55 Mo estimé (59 Mo en compilation croisée MinGW sans symboles), zip ≈ 21 Mo estimé (17 Mo mesuré à l'étape 8, vraie compilation MSVC). Version 0.7.0. |
| **Dépôt GitHub** (étape 8) | `Truconoru/penderie`, **public** (choisi par l'utilisateur dans le formulaire ; conséquences expliquées : code lisible par tous, Actions gratuites sans limite ; privé = 12 $ de calcul par mois ≈ 190 min de Mac ≈ 8 fabrications d'après les durées mesurées). Écriture de Claude : application GitHub « Claude » à installer sur le dépôt (sinon `push` → 403). Commits de Claude signés `Claude <noreply@anthropic.com>` ; l'utilisateur est invité à configurer Git avec son adresse **noreply** GitHub (`docs/GITHUB_PAS_A_PAS.md`). |
| **Version Mac** (étape 8) | Binaire **universel** : `tauri build --target universal-apple-darwin --bundles app` (marche avec `bundle.active: false`). `bundle.macOS` : `minimumSystemVersion` « 11.0 » (Tauri le passe en `MACOSX_DEPLOYMENT_TARGET`), `signingIdentity` « - » (ad hoc), `hardenedRuntime: false` (ne sert qu'à la notarisation). `src-tauri/Info.plist`, fusionné par Tauri : `NSCameraUsageDescription`, `CFBundleDevelopmentRegion` fr + `CFBundleLocalizations` [fr], `LSApplicationCategoryType` lifestyle. Menu français `src-tauri/src/macos_menu.rs` (compilé sur tous les systèmes, branché seulement sous macOS par `#[cfg(target_os = "macos")]` dans `lib.rs` : son test tourne aussi sous Linux et Windows). ⌘Z affiché sur Mac (`MaskEditor`). Couleur de secours avant chaque `color-mix` (Safari < 16.2). « Données stockées sur ce Mac » (déjà dans `Sidebar.svelte`). Version 0.8.0. |
| **Cartes sur Mac** (étape 8) | Défaut vu sur la capture de la CI (macOS 15.8.3) : cartes de la garde-robe sans photo. Cause mesurée sur les Mac de GitHub (puce Apple et Intel) : la WKWebView de macOS 15 utilise le WebKit **du système** (20621.3.11, branche 7621, époque Safari 18), pas celui de Safari 27.2 installé à côté (20625). Jusqu'à la branche 7621 (sources vérifiées de 610, macOS 11, à 7621 ; retiré à partir de 7622, Safari 26), la feuille de style de WebKit donne `align-items: flex-start` aux boutons : dans un `<button>` en colonne, `.photo` (`aspect-ratio`, contenu en `position: absolute`) n'est pas étirée, donc 0 × 0. Correction : `align-items: stretch` sur les 4 cartes en colonne (`GarmentCard .card`, `GarmentPicker .tile`, `LookCard .main`, `MoodboardCard .card`) ; les autres boutons en flex ou en grille fixaient déjà leur alignement. Vérifié : WKWebView de macOS 15 (0 × 0 → 195 × 195), Chromium avec la règle simulée en `@layer` (8 écrans identiques au pixel près avec et sans la règle), Safari 27.2 inchangé. **Règle** : tout bouton en `display: flex` ou `grid` fixe lui-même `align-items` (ou `place-items`). |
| **Zip Mac** (étape 8) | `Penderie-<v>-macos.zip`, à la racine : `Penderie.app`, `Installer Penderie.command`, `Desinstaller Penderie.command`, `LISEZMOI.md`, `licences/` (liste Rust **macOS** copiée sous le nom `bibliotheques-rust.txt`, JS, 2 OFL, u2netp + son LISEZMOI ; pas de WebView2). Fabriqué par `outils/fabriquer-zip-macos.sh` (bash, `set -euo pipefail` ; jamais `grep -q` / `awk … exit` / `head` dans un tube : here-strings) : versions, scripts LF + 755, licences `--check` ; `npm ci` ; cibles Rust ; build ; PlistBuddy (identifiant, version, `LSMinimumSystemVersion` 11.0, texte de la caméra **affiché**, région fr) ; `lipo -archs` = x86_64 + arm64 ; `minos` 11.0 par architecture (`otool -l`) ; `codesign --verify --deep --strict` + `Signature=adhoc` ; `ditto -c -k --norsrc --noextattr --noacl` (droits gardés, pas de `__MACOSX`) ; `zipinfo` (`-rwxr-xr-x`) ; réextraction + codesign ; taille et SHA-256 (dernière ligne). Mesuré en décembre 2026 : compilation 9 min (x86_64) + 6 min (arm64), job 17 min, `Penderie.app` ≈ 124 Mo, zip ≈ 37 Mo, exécutable `Contents/MacOS/penderie` (minuscule) ; avertissement sans gravité de l'éditeur de liens (`reducing alignment of section __TEXT,__text`). |
| **Installation Mac** (étape 8) | `Installer Penderie.command` (bash **3.2**, LF, 755, commenté ligne par ligne ; `--yes`, `--no-launch` pour la CI) : refuse root ; macOS ≥ 11 (`sw_vers`) ; vérifie l'identifiant et l'exécutable du `.app` ; quarantaine retirée (`xattr -dr`) **seulement** des 5 éléments du zip ; `/Applications` si inscriptible, sinon `~/Applications` — **jamais sudo** ; version installée plus récente → question (défaut non) ; attend la fermeture (`pgrep -f "Penderie.app/Contents/MacOS/"` ; plus de clavier = arrêt expliqué) ; `ditto` vers `.Penderie-installation-<date>-<pid>.app`, puis échange par `mv` (ancienne → `.Penderie-ancienne-…`, effacée ensuite ; restes nettoyés au départ) ; `lsregister -f` ; « Ouvrir Penderie maintenant ? » (O/n). Comparaison de versions par `IFS=. read -r -a`. Codes 0 / 2. |
| **Désinstallation Mac** (étape 8) | `Desinstaller Penderie.command` (`--yes`) : liste ce qui part / ce qui reste, confirmation (défaut **non**), attend la fermeture ; `tccutil reset Camera fr.penderie.garderobe` ; fichiers temporaires par `remove_temporary` (refuse tout chemin sans `/fr.penderie.garderobe`) : `~/Library/Caches`, `WebKit`, `HTTPStorages` (+ `.binarycookies`), `Saved Application State/….savedState`, `Application Support/fr.penderie.garderobe`, préférences (`defaults delete` puis rm) ; programme dans `/Applications` et `~/Applications`, seulement si l'identifiant est le nôtre (`lsregister -u`). **Garde `~/Library/Application Support/Penderie`** (data, sauvegardes), comme sous Windows. Échec d'effacement → message jaune + conseil Finder, code 2. Sur les 3 Mac de la CI (macOS 15 puce Apple et Intel, macOS 26), Penderie ne crée dans `~/Library` que `WebKit/fr.penderie.garderobe` et `Caches/fr.penderie.garderobe` ; les autres chemins restent dans la liste par prudence. |
| **Vérification des scripts Mac** (étape 8) | ShellCheck 0.12 (réglages par défaut : 0 remarque), `bash -n` sous **bash 3.2.48** (paquet Ubuntu old-releases), simulation de 35 scénarios / 170 vérifications sous bash 3.2, avec un utilisateur non root et des doublures (`sw_vers`, `xattr`, `ditto`, `lsregister`, `pgrep`, `tccutil`, `defaults`…), dans le scratchpad (non versionné). Restent pour un vrai Mac : « Ouvrir quand même », question Téléchargements (TCC), webcam, glisser-déposer. |
| **GitHub Actions** (étape 8) | `verifications.yml` (push, pull_request, manuel ; `ubuntu-24.04`) : `Info.plist` lisible + caméra (`python3 {0}`, `plistlib`, **en premier**), `npm ci` / `check` / `build`, `cargo fmt --check`, `clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, licences `--check`, shellcheck + `bash -n` + `-x`. `zips.yml` (manuel + étiquettes `v*`) : `macos` (`macos-15` : fabrique, artifact `archive: false`, essaie, capture), `macos-essais` (matrice `macos-15-intel`, `macos-26` ; artifact téléchargé par son nom de fichier, avec `skip-decompress: true` : sinon `download-artifact@v8` ouvre le zip et l'essai ne le trouve plus), `windows` (`windows-2025`, `shell: powershell` : `fabriquer-zip-windows.ps1`, puis `essayer-zip-windows.ps1`). `permissions: contents: read`, aucun secret, `RUST_VERSION` 1.97.0, `checkout@v7`, `setup-node@v7`, `cache@v6`, `upload-artifact@v7`, `download-artifact@v8`, `timeout-minutes`. `GITHUB_OUTPUT` sous PowerShell 5.1 : `[IO.File]::AppendAllText` (`Out-File` mettrait un BOM). actionlint 1.7.12 : 0 remarque. Zips gardés en artifacts (90 jours), pas de release automatique. |
| **Essais automatiques des zips** (étape 8) | `outils/essayer-zip-macos.sh <zip> <dossier captures>` (Mac neuf : quarantaine posée comme Safari, installation `--yes --no-launch`, pas de quarantaine dans l'app installée, réinstallation, ouverture, `penderie.db` + sauvegarde auto, `screencapture`, liste des fichiers `*fr.penderie.garderobe*` de `~/Library`, fermeture `osascript` puis `pkill`, désinstallation `--yes`, plus aucun fichier temporaire, données gardées). `outils/essayer-zip-windows.ps1 -Zip … -Shots …` (Zone.Identifier ZoneId=3 posé, `setup.ps1 -NoPause -NoLaunch -Yes`, raccourcis, clé Uninstall, réinstallation, ouverture, capture System.Drawing, `uninstall.ps1 -NoPause -Yes`). **Ajout à `setup.ps1` (validé à l'étape 7) : option `-Yes`**, signalé à l'utilisateur. Essai Mac : moins d'une minute ; Gatekeeper refuse bien l'app en quarantaine (`spctl` : rejected), d'où « Ouvrir quand même ». Durées mesurées : Vérifications 11 min la première fois puis 1 à 2 min (cache), zip Windows 12 à 16 min (vraie compilation MSVC, `ml64.exe` compris), zip ≈ 17 Mo. |
| **Docs** (étape 8) | `docs/GITHUB_PAS_A_PAS.md` (cloner, `git config` avec l'adresse noreply, « Fabriquer les zips », artifacts, SHA-256, donner le zip : pas Gmail, jamais recompressé sous Windows ; étiquettes et releases ; croix rouge ; public / privé). LISEZMOI : partie Mac en premier. `COMPRENDRE_LE_PROJET.md` : sections 3 (dont le moteur de macOS et le défaut des cartes), 4, 10 à 13 complétées, exercice 10 (phrase de la caméra, trajet complet par GitHub Actions), glossaire (dont « Feuille de style du navigateur »), annexe. Durées et tailles mesurées reportées. `INSTALLER_LES_OUTILS_WINDOWS.md` : cloner plutôt que le zip du projet. |
| **Relecture finale** (étape 9) | Docs comparées au code et aux faits mesurés. LISEZMOI : macOS 11 « avec ses dernières mises à jour », bouton « Terminé » de l'alerte (jamais « Placer dans la corbeille »), Launchpad ou « Apps » (macOS 26), sauvegardes (5 gardées, réglage 3 / 5 / 10 / 20, arrêt, « Sauvegarder maintenant », « Restaurer »). `Installer Penderie.command` : fin « dans Apps » si macOS ≥ 26, sinon « dans le Launchpad » (essayé sous bash 3.2.48). `LISEZMOI.txt` des sauvegardes (`archive.rs`) : vrai nom du bouton, « Importer un fichier zip… ». CSP `img-src` sans `data:`. Exercices refaits dans une copie du projet : les exercices 2 et 3 font échouer **deux** tests chacun ; l'exercice 4 passe par `GarmentFields.svelte` (champs partagés par `GarmentForm.svelte` et `scan/DetailsStep.svelte`) et touche 13 endroits côté Rust (`samples.rs` + tests). Chiffres mesurés : ≈ 300 bibliothèques compilées (301 pour Windows ; 470 paquets dans `Cargo.lock`), Vérifications 1 à 3 min (≈ 10 sans cache), ≈ 20 min de Mac par fabrication des zips, PNG d'exemple 15 à 49 Ko (350 Ko en tout). Les 115 tests tournent sur tous les systèmes. Version 0.9.0. |

## Décisions de l'utilisateur pour l'étape 7 (16/12/2026)

- La désinstallation **garde les données et les sauvegardes** (dossier `%LOCALAPPDATA%\Penderie`).
- Le setup crée un **raccourci sur le Bureau** (en plus du menu Démarrer) : l'utilisateur ne veut
  **jamais avoir à lancer PowerShell** lui-même (ni pour ouvrir l'app, ni pour l'installer).

## Décision de l'utilisateur pour l'étape 8 (16/12/2026)

- Dépôt GitHub `Truconoru/penderie` créé **public** (je conseillais privé ; conséquences expliquées).

## À vérifier plus tard

- **Sur un vrai Mac** (la personne qui reçoit le zip) : « Ouvrir quand même », question Téléchargements,
  webcam (`NSCameraUsageDescription`), glisser-déposer dans WKWebView, export PNG, export zip.

## État d'avancement

- [x] **Étape 1, préparation** : projet qui s'ouvre, palette et polices, pont interface ↔ Rust
  (`app_info`), verrous réseau, script `outils/verifier-environnement-windows.ps1`,
  guide `docs/INSTALLER_LES_OUTILS_WINDOWS.md`, début de `docs/COMPRENDRE_LE_PROJET.md`.
  Testé sous Linux seulement. **Reste à faire sur le PC Windows** : vérifier les outils
  (lancer le script de vérification), puis `npm install` et `npm run tauri dev`.
- [x] **Étape 2, base de données + écran Garde-robe** : base SQLite + migrations, 11 exemples,
  grille / filtres / recherche / détail / modification / suppression avec confirmation, menu latéral,
  thème sombre, fenêtre « Tes données » (chemin + test du blocage d'internet), écran d'erreur
  au démarrage. 23 tests Rust. Testé sous Linux (Xvfb) seulement.
  **Validée par l'utilisateur** le 14/12/2026.
  La vérification Windows (étapes 1 à 4) reste à faire : pas d'accès au PC depuis la session cloud.
- [x] **Étape 3, numérisation** : assistant Photo → Détourage → Fiche (webcam, glisser-déposer,
  fichiers, import en lot ; détourage u2netp + retouche gomme / pinceau ; couleur détectée
  + 2 alternatives ; catégorie et saisons retenues pendant une série). Testé sous Linux (Xvfb)
  et webcam simulée dans Chromium. **Validée par l'utilisateur** le 14/12/2026 (modèle u2netp conservé).
- [x] **Étape 4, tenues + planning** : écran Tenues (4 emplacements + accessoires, « Changer », cadenas,
  saisons, « Surprends-moi », 3 suggestions, semaine à planifier, « Portée aujourd'hui »), écran Planning
  (mois, détail du jour, marquer / annuler / retirer), « Créer une tenue avec » branché, 2 exemples d'hiver.
  71 tests Rust. Testé sous Linux (Xvfb) seulement, avec la migration d'une base de l'étape 3.
  **Validée par l'utilisateur** le 15/12/2026.
- [x] **Étape 5, galerie de mode + export PNG** : écran Galerie (looks en mise à plat, filtres Tout / Favoris /
  Bureau / Soirée / Week-end / Sport / Idées, cœur, « porté N fois », panneau de détail, Modifier, Ouvrir dans Tenues),
  moodboards (créer, renommer, choisir les looks, supprimer), « Ajouter à la galerie » depuis Tenues, export PNG avec
  « Enregistrer sous ». 4 looks et 1 moodboard d'exemple. 93 tests Rust. Testé sous Linux (Xvfb) seulement, avec la
  migration d'une base de l'étape 4. **Validée par l'utilisateur** le 15/12/2026.
- [x] **Étape 6, statistiques + export/import + sauvegarde auto** : écran Statistiques (plus / moins portées,
  par catégorie, par couleur, pas portées depuis 1 / 3 / 6 / 12 mois avec « Créer une tenue »), écran Tes données
  (export zip, import avec aperçu et sauvegarde avant import, sauvegarde automatique une fois par jour, N gardées,
  « Sauvegarder maintenant », liste avec Restaurer / supprimer), restauration depuis l'écran d'erreur au démarrage.
  114 tests Rust. Testé sous Linux (Xvfb) seulement, avec une base de l'étape 5 (sauvegarde automatique créée au
  premier lancement). **Validée par l'utilisateur** le 16/12/2026.
- [x] **Étape 7, packaging Windows** : zip (programme, lanceurs `.cmd`, `setup.ps1`, `uninstall.ps1`,
  LISEZMOI, licences), installation sans admin dans `%LOCALAPPDATA%\Programs\Penderie` avec raccourcis
  Bureau + menu Démarrer et entrée dans Paramètres > Applications, désinstallation qui garde les données,
  fabrication par double-clic (`outils\fabriquer-zip-windows.cmd`), licences générées. Vérifié sous Linux
  (simulations, compilation croisée, clippy Windows). **Validée par l'utilisateur** le 16/12/2026.
- [x] **Étape 8, GitHub Actions + version Mac** : dépôt `Truconoru/penderie`, workflows « Vérifications » et
  « Fabriquer les zips » (Mac universel signé ad hoc, essayé sur 3 Mac ; Windows en bonus), scripts
  `Installer` / `Desinstaller Penderie.command`, `Info.plist`, menu français, LISEZMOI Mac en premier,
  `docs/GITHUB_PAS_A_PAS.md`, photos des cartes corrigées pour le moteur de macOS 15 et plus ancien. 115 tests Rust.
  Zips de la version 0.8.0 fabriqués et essayés par GitHub Actions (run 50026380341). **Validée par l'utilisateur**
  le 17/12/2026.
- [x] **Étape 9, relecture finale** : COMPRENDRE_LE_PROJET (les 15 sections, journal, état, exercices refaits, glossaire,
  annexe), LISEZMOI, README, GITHUB_PAS_A_PAS et INSTALLER_LES_OUTILS_WINDOWS relus et comparés au code ; chemins, noms
  de code, renvois, schémas Mermaid (15) et orthographe vérifiés par scripts. App 0.9.0 essayée sous Linux (Xvfb) avec la
  CSP resserrée : photos, galerie, export PNG, sauvegarde automatique. 115 tests Rust.
  Zips de la version 0.9.0 fabriqués et essayés par GitHub Actions (run 50069116777 : 3 Mac + Windows).
  **Validée par l'utilisateur** le 19/12/2026 : **les 9 étapes du plan sont faites.**

## Notes pour les étapes suivantes

- **Étape 3 (fait)** : la numérisation appelle `garments::create(conn, input, photo_file)` via
  `scan::save`. Après « Enregistrer », l'app revient à la garde-robe sur le nouveau vêtement
  (`WardrobeScreen` prop `focusId`). Les PNG enregistrés sont recadrés et transparents : prêts à
  être composés dans une tenue (étapes 4 et 5).
- **Étape 4 (fait)** : les jours portés passent uniquement par les tenues (`outfits::add_to_calendar`,
  `set_calendar_worn`, `remove_from_calendar`). Les commandes renvoient `counters_changed` (le nombre
  de compteurs vraiment modifiés) pour les messages.
- **Étape 5 (fait)** : les looks sont une table à part (`looks`, une ligne par tenue gardée) ; `tidy`
  garde leurs tenues. Pour l'export, les photos passent en octets (`garment_photo`) : le canvas n'est
  jamais « marqué » par l'origine `asset`.
- **Étape 6 (fait)** : l'export copie la base entière (`VACUUM INTO`) : tenues, planning,
  `from_outfit`, galerie, réglages, tout y est. Une future migration n'a rien à faire pour l'export ;
  l'import met à jour la **copie** avec les migrations. Si une migration ajoute une table, rien à changer
  non plus. Si un réglage propre à l'ordinateur est ajouté, l'ajouter à `LOCAL_KEYS` (`settings.rs`).
- **Étape 7 (validée le 16/12/2026)** : reste à vérifier sur un vrai Windows (en partie couvert par le job
  « Zip Windows » de GitHub Actions depuis l'étape 8) : SmartScreen sur le `.cmd`,
  raccourcis (Bureau OneDrive), Paramètres > Applications, mise à jour, désinstallation, compilation MSVC
  (`ml64.exe`), taille réelle de l'exe, antivirus et renommages de l'import, durée de l'ouverture avec la
  sauvegarde automatique. Notes d'origine ci-dessous.
- **Étape 7** (scripts) : la WebView crée aussi un dossier à part, nommé d'après l'identifiant :
  `%LOCALAPPDATA%\fr.penderie.garderobe` (WebView2) sous Windows, `~/.local/share/fr.penderie.garderobe`
  sous Linux ; sur macOS, plusieurs dossiers de `~/Library` (traités par `Desinstaller Penderie.command`,
  liste à confirmer par la CI). Le script de désinstallation doit le retirer.
  Demander à l'utilisateur si la désinstallation garde les données par défaut. Depuis l'étape 6, le
  dossier `Penderie` contient aussi `sauvegardes/`, et parfois `data-mis-de-cote-…` (ou, après une
  coupure de courant, `import-en-cours/` et `data-remplace-…`) : la désinstallation doit les traiter
  comme `data/` (même question). Sous Windows, vérifier sur le PC que l'antivirus ne bloque pas les
  renommages de l'import (10 essais sur 5 s) et que la sauvegarde automatique ne ralentit pas l'ouverture.
  Joindre au zip les licences des dépendances Rust et JavaScript, **et** celle du modèle
  (`src-tauri/models/LICENCE-u2netp-Apache-2.0.txt` + `LISEZMOI.md`).
  Sous Windows MSVC, `tract-linalg` assemble ses noyaux avec `ml64.exe` (fourni par les outils
  C++ de Visual Studio, déjà requis) : vérifier la compilation sur le PC.
- **Étape 8 (validée le 17/12/2026)** : le workflow « Vérifications » échoue si les listes de licences ne sont
  plus à jour (`generer-licences.mjs --check`) : après tout changement de dépendances, les régénérer
  (cargo-about) dans le même commit. Les zips ne sont que des artifacts (90 jours) : pas de release
  automatique (dépôt public). Un runner retiré par GitHub (`macos-15`…) se remplace dans `zips.yml`.
  Tout nouveau bouton en `display: flex` ou `grid` doit fixer `align-items` (ou `place-items`) : le moteur de
  macOS 15 et plus ancien donne `flex-start` aux boutons (ligne « Cartes sur Mac »).
  Les scripts Mac doivent rester compatibles **bash 3.2** (pas de tableau vide avec `set -u`, pas de
  `${var,,}`, `mapfile`, `declare -A`), en LF et exécutables (`git update-index --chmod=+x`).
- **Après l'étape 9** (validée le 19/12/2026, les 9 étapes sont faites) : toute modification se note dans le journal de
  `docs/COMPRENDRE_LE_PROJET.md` (son en-tête le demande). Les exercices de la section 14 citent des fichiers, des
  fonctions, des constantes et des noms de tests précis : après un changement de code, vérifier qu'ils sont encore
  justes (les refaire dans une copie du projet). Nouvelle version : `docs/GITHUB_PAS_A_PAS.md`, partie 6 (numéro dans
  `tauri.conf.json`, `package.json`, `Cargo.toml`, recopié dans les deux fichiers lock), puis « Fabriquer les zips ».

## Environnement

- Développement et tests sur le **PC Windows** de l'utilisateur. Pas de Mac : la version
  macOS sera compilée par GitHub Actions (étape 8).
- Dépôt GitHub : `Truconoru/penderie` (public), créé par l'utilisateur le 16/12/2026. La version Mac
  est compilée et essayée par GitHub Actions (`.github/workflows/zips.yml`, lancement manuel).
- Session cloud de Claude : les journaux des jobs se lisent par `gh api repos/Truconoru/penderie/actions/jobs/<id>/logs`
  (aussi pendant le run) ; les artifacts sont servis par `productionresultssaN.blob.core.windows.net`, avec un N
  qui change d'un run à l'autre, et seul `productionresultssa10` est autorisé dans l'environnement : souvent,
  les zips et les captures ne se téléchargent pas d'ici (ne pas contourner : demander à l'utilisateur).

## Commandes

- `npm install`, `npm run tauri dev`, `npm run check` (dossier du projet)
- `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` (dossier `src-tauri`) :
  aucun avertissement à la fin des étapes 2 à 9 (115 tests), à garder ainsi. Le test
  `cutout::tests::detoure_un_objet_sombre_sur_fond_clair` fait tourner le vrai modèle.
  Étape 7 : `cargo clippy --target x86_64-pc-windows-gnu --all-targets` aussi sans avertissement.
- Étape 8 : `shellcheck packaging/macos/*.command outils/*.sh`, `actionlint .github/workflows/*.yml`
  (avec shellcheck) : aucune remarque. Zip Mac : GitHub, onglet Actions, « Fabriquer les zips »,
  « Run workflow » (ou `gh workflow run zips.yml`, puis `gh run watch` / `gh run download`).
- Zip Windows : double-clic sur `outils\fabriquer-zip-windows.cmd` (sur Windows). Licences :
  `node outils/generer-licences.mjs` (`--check` pour vérifier seulement).
- Les scripts `.ps1` doivent rester en UTF-8 **avec BOM** (sinon Windows PowerShell 5.1
  affiche mal les accents) et sans syntaxe propre à PowerShell 7 ; les `.cmd` en UTF-8
  **sans BOM**, fins de ligne CRLF, messages `echo` sans accents.

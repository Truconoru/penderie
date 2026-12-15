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
| **Sauvegarde automatique** (validé par l'utilisateur le 14/12/2026) | Faite **par l'application au démarrage** : copie datée de `data/` si la dernière a plus de 24 h, en gardant les N dernières. **Pas** de tâche planifiée. |
| Polices | Inter et Space Grotesk embarquées (`src/assets/fonts/`, licence OFL jointe). |
| Sécurité réseau | CSP stricte (`src-tauri/tauri.conf.json`), permissions `core:default` uniquement, garde-fou de navigation `src-tauri/src/network_guard.rs` (avec tests). |
| Identifiant de l'app | `fr.penderie.garderobe` |
| Structure de la base (étape 2) | Migrations SQL numérotées dans `src-tauri/migrations/`, version dans `PRAGMA user_version` (`db.rs`). **Ne jamais modifier une migration livrée** : en ajouter une. Base plus récente que l'app → on n'y touche pas (`DatabaseTooNew`). Compteurs « porté » calculés depuis `garment_wears` (jamais stockés). |
| Recherche (étape 2) | Faite en Rust (`garments::list` + `keep_matching`) : sans accents ni majuscules (`text::fold`), tous les mots doivent correspondre ; nom, marque, couleur, catégorie (sing. + plur.), saisons, étiquettes. |
| Vêtements d'exemple (étape 2) | 11 fiches (13 depuis l'étape 4 : « Manteau en laine » et « Pantalon en velours », pour l'hiver), images dessinées pour le projet (`src-tauri/samples/`, sources SVG, PNG compressés avec pngquant). Ajoutées **une seule fois**, au premier lancement, si la garde-robe est vide (clé interne `samples_offered` dans `settings`). Marquées `is_sample = 1` : « Retirer les exemples » ne touche jamais aux vrais vêtements. Rechargeables depuis l'état vide. `samples::load` ne fait rien si des exemples existent : une garde-robe qui a déjà les 11 ne reçoit pas les 2 nouveaux. |
| Photos (étape 2) | Fichiers dans `data/photos/`, la base garde le nom du fichier. Affichées par le protocole `asset` : `scope` vide dans `tauri.conf.json`, `state.rs` n'autorise que `data/photos/` au démarrage. CSP `img-src` : `'self' asset: http://asset.localhost data: blob:`. Suppression de fichier seulement si nom simple (`is_plain_file_name`). |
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

## À décider plus tard

- **Étape 8, macOS.** `setup.command` sera lui-même bloqué par Gatekeeper au premier
  lancement : l'expliquer dans le LISEZMOI. Prévenir qu'il ne faut pas recompresser le zip
  Mac sous Windows (perte des droits d'exécution). Caméra : `NSCameraUsageDescription`
  obligatoire (sinon l'app est tuée à l'ouverture de la webcam) : créer `src-tauri/Info.plist`
  (Tauri le fusionne). Tester webcam et glisser-déposer dans WKWebView.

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
  migration d'une base de l'étape 4. **En attente de validation par l'utilisateur.**
- [ ] Étapes 6 à 9 : voir le cahier des charges.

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
- **Étape 6** : l'écran d'erreur dit « Restaure une sauvegarde » quand la base est abîmée :
  la sauvegarde auto et la façon de restaurer doivent être documentées. L'export / import des
  données doit garder les tenues, le planning **et** la colonne `garment_wears.from_outfit`, ainsi
  que la galerie : `looks`, `look_occasions`, `moodboards`, `moodboard_looks` (avec `is_sample`,
  `created_at`, `added_at`). Les occasions sont des données fixes (migration 003).
- **Étape 7** (scripts) : la WebView crée aussi un dossier à part, nommé d'après l'identifiant :
  `%LOCALAPPDATA%\fr.penderie.garderobe` (WebView2) sous Windows, `~/.local/share/fr.penderie.garderobe`
  sous Linux (macOS : à vérifier à l'étape 8). Le script de désinstallation doit le retirer.
  Demander à l'utilisateur si la désinstallation garde les données par défaut.
  Joindre au zip les licences des dépendances Rust et JavaScript, **et** celle du modèle
  (`src-tauri/models/LICENCE-u2netp-Apache-2.0.txt` + `LISEZMOI.md`).
  Sous Windows MSVC, `tract-linalg` assemble ses noyaux avec `ml64.exe` (fourni par les outils
  C++ de Visual Studio, déjà requis) : vérifier la compilation sur le PC.
- **Étape 9** (relecture) : vérifier si `data:` est encore utile dans la CSP `img-src` (aucun usage
  trouvé à l'étape 5 ; seules des adresses `blob:` servent, pour l'export d'un look).

## Environnement

- Développement et tests sur le **PC Windows** de l'utilisateur. Pas de Mac : la version
  macOS sera compilée par GitHub Actions (étape 8).
- Dépôt GitHub : pas encore créé.

## Commandes

- `npm install`, `npm run tauri dev`, `npm run check` (dossier du projet)
- `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` (dossier `src-tauri`) :
  aucun avertissement à la fin des étapes 2 à 5 (93 tests), à garder ainsi. Le test
  `cutout::tests::detoure_un_objet_sombre_sur_fond_clair` fait tourner le vrai modèle.
- Le script PowerShell doit rester en UTF-8 **avec BOM** (sinon Windows PowerShell 5.1
  affiche mal les accents) et sans syntaxe propre à PowerShell 7.

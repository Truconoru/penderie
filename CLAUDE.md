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
| Vêtements d'exemple (étape 2) | 11 fiches, images dessinées pour le projet (`src-tauri/samples/`, sources SVG, PNG compressés avec pngquant). Ajoutées **une seule fois**, au premier lancement, si la garde-robe est vide (clé interne `samples_offered` dans `settings`). Marquées `is_sample = 1` : « Retirer les exemples » ne touche jamais aux vrais vêtements. Rechargeables depuis l'état vide. |
| Photos (étape 2) | Fichiers dans `data/photos/`, la base garde le nom du fichier. Affichées par le protocole `asset` : `scope` vide dans `tauri.conf.json`, `state.rs` n'autorise que `data/photos/` au démarrage. CSP `img-src` : `'self' asset: http://asset.localhost data: blob:`. Suppression de fichier seulement si nom simple (`is_plain_file_name`). |
| Thème (étape 2) | `light` / `dark` / `system` ; suit le système tant que l'utilisateur n'a pas cliqué ; choix enregistré dans `settings` (clé `theme`). |
| Dossier en mode dev | `Penderie-dev` (`penderie-dev` sous Linux) en compilation debug, pour ne jamais toucher aux vraies données. |
| **Détourage** (étape 3, proposé, à confirmer par l'utilisateur à la validation) | Modèle **u2netp** (4,6 Mo, Apache 2.0, fichiers et licence dans `src-tauri/models/`), intégré à l'exécutable (`include_bytes!`), exécuté par **tract 0.23** (pur Rust, `multithread-mm`, 8 fils au plus). Entrée 320 × 320, normalisation identique à rembg. Nettoyage : min-max, courbe en S 0,25 → 0,75, îlots < 1/10 du plus grand effacés. IS-Net (179 Mo, 5× plus lent) et RMBG (non commercial) écartés ; planche de comparaison montrée à l'utilisateur. ONNX Runtime écarté (DLL à livrer, téléchargée à la compilation). |
| Numérisation (étape 3) | Tout le traitement en Rust (`src-tauri/src/scan/`) : `photo.rs` (JPEG, PNG, WebP ; HEIC et AVIF refusés avec explication ; 50 Mo et 20 000 px max ; orientation EXIF ; réduction à 1 280 px), `cutout.rs`, `color.rs` (Lab, k-moyennes k = 5 initialisées par quantiles de clarté, vote ΔE94 textile, 2 alternatives), `mod.rs` (brouillons **en mémoire**, 3 max, rien d'écrit avant « Enregistrer » ; PNG recadré, 1 024 px max, sans EXIF ; nom `slug-AAAAMMJJ-HHMMSS.png`, jamais d'écrasement ; fichier supprimé si la fiche échoue). Photos et masques passent par l'**IPC binaire** (`tauri::ipc::Request` / `Response`, en-tête `draft-id`). |
| Webcam et glisser-déposer (étape 3) | `getUserMedia` dans la WebView. `on_permission_request` (`lib.rs`) n'accorde que `Camera`. Linux : `enable_media_stream` de WebKitGTK activé au démarrage. `dragDropEnabled: false` (fenêtre) pour que le glisser-déposer HTML5 marche (WebView2) : la page reçoit le contenu, jamais les chemins. |
| Profils Cargo (étape 3) | `[profile.dev] opt-level = 1` (notre code) et `[profile.dev.package."*"] opt-level = 3, debug = false` (bibliothèques) : sans ça, détourage et PNG 3 à 10 fois plus lents en mode dev et binaire de près de 1 Go. Première compilation ≈ 10 min. |

## À décider plus tard

- **Étape 3, modèle de détourage.** u2netp intégré ; l'utilisateur a vu la planche de comparaison
  (u2netp / IS-Net) et doit confirmer son choix en validant l'étape 3. Passer à IS-Net = changer le
  fichier dans `src-tauri/models/`, `INPUT_SIZE` (1024), la normalisation (moyenne 0,5, écart 1)
  dans `cutout.rs`, la doc et les licences ; le zip grossit de ~175 Mo.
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
  La vérification Windows (étapes 1 à 3) reste à faire : pas d'accès au PC depuis la session cloud.
- [x] **Étape 3, numérisation** : assistant Photo → Détourage → Fiche (webcam, glisser-déposer,
  fichiers, import en lot ; détourage u2netp + retouche gomme / pinceau ; couleur détectée
  + 2 alternatives ; catégorie et saisons retenues pendant une série). Testé sous Linux (Xvfb)
  et webcam simulée dans Chromium. **Livrée, en attente de validation** (et de la confirmation
  du modèle u2netp).
- [ ] Étapes 4 à 9 : voir le cahier des charges.

## Notes pour les étapes suivantes

- **Étape 3 (fait)** : la numérisation appelle `garments::create(conn, input, photo_file)` via
  `scan::save`. Après « Enregistrer », l'app revient à la garde-robe sur le nouveau vêtement
  (`WardrobeScreen` prop `focusId`). Les PNG enregistrés sont recadrés et transparents : prêts à
  être composés dans une tenue (étapes 4 et 5).
- **Étape 4** : `garments::record_wear(conn, id, "AAAA-MM-JJ")` existe (un jour = une fois).
  Le bouton « Créer une tenue avec » du panneau de détail est désactivé en attendant.
- **Étape 5** (export PNG d'un look) : les images servies par le protocole `asset` ont une autre
  origine que la page ; à vérifier qu'elles ne « salissent » pas un canvas (sinon composer le PNG
  côté Rust, ou passer les octets de l'image).
- **Étape 6** : l'écran d'erreur dit « Restaure une sauvegarde » quand la base est abîmée :
  la sauvegarde auto et la façon de restaurer doivent être documentées.
- **Étape 7** (scripts) : la WebView crée aussi un dossier à part, nommé d'après l'identifiant :
  `%LOCALAPPDATA%\fr.penderie.garderobe` (WebView2) sous Windows, `~/.local/share/fr.penderie.garderobe`
  sous Linux (macOS : à vérifier à l'étape 8). Le script de désinstallation doit le retirer.
  Demander à l'utilisateur si la désinstallation garde les données par défaut.
  Joindre au zip les licences des dépendances Rust et JavaScript, **et** celle du modèle
  (`src-tauri/models/LICENCE-u2netp-Apache-2.0.txt` + `LISEZMOI.md`).
  Sous Windows MSVC, `tract-linalg` assemble ses noyaux avec `ml64.exe` (fourni par les outils
  C++ de Visual Studio, déjà requis) : vérifier la compilation sur le PC.

## Environnement

- Développement et tests sur le **PC Windows** de l'utilisateur. Pas de Mac : la version
  macOS sera compilée par GitHub Actions (étape 8).
- Dépôt GitHub : pas encore créé.

## Commandes

- `npm install`, `npm run tauri dev`, `npm run check` (dossier du projet)
- `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` (dossier `src-tauri`) :
  aucun avertissement à la fin des étapes 2 et 3, à garder ainsi. Le test
  `cutout::tests::detoure_un_objet_sombre_sur_fond_clair` fait tourner le vrai modèle.
- Le script PowerShell doit rester en UTF-8 **avec BOM** (sinon Windows PowerShell 5.1
  affiche mal les accents) et sans syntaxe propre à PowerShell 7.

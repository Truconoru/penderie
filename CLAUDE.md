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

## À décider plus tard

- **Étape 3, modèle de détourage.** Proposé : `u2netp` (4,6 Mo, Apache 2.0). Alternative :
  IS-Net general-use (179 Mo, Apache 2.0). Montrer les deux résultats à l'utilisateur
  pour qu'il choisisse. RMBG (BRIA) écarté : licence non commerciale. Moteur à mesurer :
  `ort` (ONNX Runtime) ou `tract` (pur Rust, plus simple pour le binaire universel macOS).
- **Étape 8, macOS.** `setup.command` sera lui-même bloqué par Gatekeeper au premier
  lancement : l'expliquer dans le LISEZMOI. Prévenir qu'il ne faut pas recompresser le zip
  Mac sous Windows (perte des droits d'exécution). Caméra : `NSCameraUsageDescription`.

## État d'avancement

- [x] **Étape 1, préparation** : projet qui s'ouvre, palette et polices, pont interface ↔ Rust
  (`app_info`), verrous réseau, script `outils/verifier-environnement-windows.ps1`,
  guide `docs/INSTALLER_LES_OUTILS_WINDOWS.md`, début de `docs/COMPRENDRE_LE_PROJET.md`.
  Testé sous Linux seulement. **Reste à faire sur le PC Windows** : vérifier les outils
  (lancer le script de vérification), puis `npm install` et `npm run tauri dev`.
- [ ] **Étape 2, base de données + écran Garde-robe** avec données d'exemple : validée, à commencer.
- [ ] Étapes 3 à 9 : voir le cahier des charges.

## Environnement

- Développement et tests sur le **PC Windows** de l'utilisateur. Pas de Mac : la version
  macOS sera compilée par GitHub Actions (étape 8).
- Dépôt GitHub : pas encore créé.

## Commandes

- `npm install`, `npm run tauri dev`, `npm run check` (dossier du projet)
- `cargo test` (dossier `src-tauri`)
- Le script PowerShell doit rester en UTF-8 **avec BOM** (sinon Windows PowerShell 5.1
  affiche mal les accents) et sans syntaxe propre à PowerShell 7.

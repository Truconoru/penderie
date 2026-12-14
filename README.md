# Penderie

Application de bureau pour **photographier, cataloguer et combiner ses vêtements**.
100 % locale et hors ligne : aucune connexion internet, aucun compte, aucune télémétrie.

> **État : étape 2 sur 9** (base de données et écran Garde-robe). On peut parcourir, chercher, modifier et supprimer ses vêtements ; 11 exemples sont ajoutés au premier lancement. La numérisation (photo + détourage) arrive à l'étape 3.

## Où sont mes données ?

Dans un dossier **séparé de l'application** : mettre à jour Penderie ne l'efface jamais.

| Système | Dossier des données |
|---|---|
| Windows | `%LOCALAPPDATA%\Penderie\data` |
| macOS | `~/Library/Application Support/Penderie/data` |
| Linux | `~/.local/share/penderie/data` |

Il contient `penderie.db` (la base de données) et le dossier `photos/`. Pour l'ouvrir depuis l'application : en bas du menu, « Données stockées sur ce PC », puis « Ouvrir le dossier des données ». En mode développement (`npm run tauri dev`), le dossier s'appelle `Penderie-dev` (`penderie-dev` sous Linux).

## Documentation

- [`docs/COMPRENDRE_LE_PROJET.md`](docs/COMPRENDRE_LE_PROJET.md) : comment tout fonctionne, expliqué pour débuter.
- [`docs/INSTALLER_LES_OUTILS_WINDOWS.md`](docs/INSTALLER_LES_OUTILS_WINDOWS.md) : préparer un PC Windows pour développer.
- [`docs/CAHIER_DES_CHARGES.md`](docs/CAHIER_DES_CHARGES.md) : la demande complète (ce que l'application doit faire).
- [`CLAUDE.md`](CLAUDE.md) : règles de travail, décisions prises et avancement (lu automatiquement par Claude Code).

## Commandes

Dans le dossier du projet :

```bash
npm install
```

```bash
npm run tauri dev
```

Vérifications :

```bash
npm run check
```

```bash
cd src-tauri && cargo test
```

## Technologies

Tauri 2 (Rust) · Svelte 5 · TypeScript · Vite.

## Licences des éléments tiers

- Polices **Inter** et **Space Grotesk** : SIL Open Font License 1.1 (textes dans `src/assets/fonts/`).
- Images des vêtements d'exemple : dessinées pour ce projet (sources SVG dans `src-tauri/samples/sources/`).

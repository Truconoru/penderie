# Penderie

Application de bureau pour **photographier, cataloguer et combiner ses vêtements**.
100 % locale et hors ligne : aucune connexion internet, aucun compte, aucune télémétrie.

> **État : étape 5 sur 9** (galerie de mode et export). On peut parcourir, chercher, modifier et supprimer ses vêtements (13 exemples au premier lancement), **numériser** les siens (photo par webcam, glisser-déposer ou fichiers, fond retiré automatiquement sur l'ordinateur, fiche pré-remplie), **composer des tenues** (« Surprends-moi » de saison, suggestions autour des pièces délaissées), les **prévoir** dans la semaine et les noter **portées** (compteurs mis à jour), et retrouver le tout dans le **Planning** du mois. La **Galerie** garde les tenues réussies comme **looks** (mise à plat, filtres par occasion, favoris, idées jamais portées, « porté N fois »), les range en **moodboards**, et **exporte un look en image PNG** pour le partager soi-même. Les statistiques et la sauvegarde arrivent à l'étape 6.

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

La première compilation dure une dizaine de minutes (la bibliothèque du détourage est grosse) ; les suivantes ne recompilent que ce qui a changé.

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
- Modèle de détourage **u2netp** (U²-Net, Xuebin Qin et al., 2020) : licence Apache 2.0, usage et redistribution gratuits (texte, auteurs et source dans `src-tauri/models/`).

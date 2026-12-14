# Penderie

Application de bureau pour **photographier, cataloguer et combiner ses vêtements**.
100 % locale et hors ligne : aucune connexion internet, aucun compte, aucune télémétrie.

> **État : étape 1 sur 9** (préparation). L'application s'ouvre ; la gestion des vêtements arrive à l'étape 2.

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

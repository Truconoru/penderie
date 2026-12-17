# Penderie

Application de bureau pour **photographier, cataloguer et combiner ses vêtements**.
100 % locale et hors ligne : aucune connexion internet, aucun compte, aucune télémétrie.

> **État : les 9 étapes sont faites** (version 0.9.0). On peut parcourir, chercher, modifier et supprimer ses vêtements (13 exemples au premier lancement), **numériser** les siens (photo par webcam, glisser-déposer ou fichiers, fond retiré automatiquement sur l'ordinateur, fiche pré-remplie), **composer des tenues** (« Surprends-moi » de saison, suggestions autour des pièces délaissées), les **prévoir** dans la semaine et les noter **portées** (compteurs mis à jour), et retrouver le tout dans le **Planning** du mois. La **Galerie** garde les tenues réussies comme **looks** (mise à plat, filtres par occasion, favoris, idées jamais portées, « porté N fois »), les range en **moodboards**, et **exporte un look en image PNG** pour le partager soi-même. Les **Statistiques** montrent les pièces les plus et les moins portées, la répartition par catégorie et par couleur, et celles qui dorment depuis 1, 3, 6 ou 12 mois. L'écran **Tes données** **exporte** toute la garde-robe dans un fichier zip, l'**importe** sur un autre ordinateur (avec un aperçu avant de remplacer quoi que ce soit) et fait une **sauvegarde automatique** par jour au démarrage (les 5 dernières gardées, réglable). Penderie se livre dans un **zip** par système : on l'ouvre, on double-clique sur « Installer Penderie », sans droits administrateur. La version **Mac** (universelle : puce Apple et Intel) est compilée par **GitHub Actions**, faute de Mac pour la fabriquer.

## Installer Penderie sur Mac (macOS 11 ou plus récent)

1. Double-clic sur le zip `Penderie-…-macos.zip` : un dossier du même nom apparaît.
2. Dans ce dossier, double-clic sur **Installer Penderie**. La première fois, le Mac refuse de l'ouvrir (Penderie n'est pas vérifiée par Apple) : **Terminé** (surtout pas « Placer dans la corbeille »), puis Réglages Système > Confidentialité et sécurité > **Ouvrir quand même**.
3. Le Terminal copie Penderie dans le dossier Applications (ou dans celui du compte, s'il n'est pas administrateur), sans demander de mot de passe ; elle apparaît dans le Launchpad (« Apps » depuis macOS 26). « Desinstaller Penderie », dans le même dossier, la retire en gardant les données et les sauvegardes.

Le zip Mac se fabrique sur GitHub, à la demande : voir [`docs/GITHUB_PAS_A_PAS.md`](docs/GITHUB_PAS_A_PAS.md).

## Installer Penderie sous Windows (10 ou 11)

1. Clic droit sur le zip `Penderie-…-windows-x64.zip`, **Extraire tout…**, puis **Extraire**.
2. Dans le dossier extrait, double-clic sur **Installer Penderie**. Si Windows affiche « Windows a protégé votre ordinateur » : **Informations complémentaires**, puis **Exécuter quand même** (Penderie n'a pas de certificat de signature payant).
3. Penderie est copiée dans `%LOCALAPPDATA%\Programs\Penderie`, avec une icône sur le Bureau et dans le menu Démarrer, et une ligne dans Paramètres > Applications pour la désinstaller. La désinstallation garde les données et les sauvegardes.

Le mode d'emploi complet, écrit pour quelqu'un qui débute, est le `LISEZMOI.md` du zip (source : [`packaging/LISEZMOI.md`](packaging/LISEZMOI.md)).

## Où sont mes données ?

Dans un dossier **séparé de l'application** : mettre à jour Penderie ne l'efface jamais.

| Système | Dossier des données |
|---|---|
| Windows | `%LOCALAPPDATA%\Penderie\data` |
| macOS | `~/Library/Application Support/Penderie/data` |
| Linux | `~/.local/share/penderie/data` |

Il contient `penderie.db` (la base de données) et le dossier `photos/`. Pour l'ouvrir depuis l'application : en bas du menu, « Données stockées sur ce PC » (« sur ce Mac » sur un Mac), puis « Ouvrir le dossier des données ». En mode développement (`npm run tauri dev`), le dossier s'appelle `Penderie-dev` (`penderie-dev` sous Linux).

Les sauvegardes sont rangées **à côté** de `data`, dans le dossier `sauvegardes` : des fichiers `.zip` ordinaires, qui s'ouvrent aussi sans Penderie. Elles sont sur le même disque que les données : elles protègent d'une erreur, pas de la perte de l'ordinateur. Pour ça, exporte tes données de temps en temps sur une clé USB (« Exporter mes données… »).

## Documentation

- [`docs/COMPRENDRE_LE_PROJET.md`](docs/COMPRENDRE_LE_PROJET.md) : comment tout fonctionne, expliqué pour débuter.
- [`docs/INSTALLER_LES_OUTILS_WINDOWS.md`](docs/INSTALLER_LES_OUTILS_WINDOWS.md) : préparer un PC Windows pour développer.
- [`docs/GITHUB_PAS_A_PAS.md`](docs/GITHUB_PAS_A_PAS.md) : faire fabriquer le zip Mac par GitHub, le récupérer et le donner.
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

Fabriquer le zip Mac : sur GitHub, onglet **Actions**, « Fabriquer les zips », **Run workflow** (un Mac prêté par GitHub compile, fabrique le zip et l'essaie ; détails dans [`docs/GITHUB_PAS_A_PAS.md`](docs/GITHUB_PAS_A_PAS.md)). À chaque envoi sur GitHub, le workflow « Vérifications » compile et teste le projet sous Linux.

Fabriquer le zip Windows (sur le PC Windows) : double-clic sur `outils\fabriquer-zip-windows.cmd`. Le zip arrive dans `livraison\` (détails dans [`docs/INSTALLER_LES_OUTILS_WINDOWS.md`](docs/INSTALLER_LES_OUTILS_WINDOWS.md), section 7). Après l'ajout ou la mise à jour d'une bibliothèque, refaire les listes de licences jointes au zip :

```bash
node outils/generer-licences.mjs
```

## Technologies

Tauri 2 (Rust) · Svelte 5 · TypeScript · Vite.

## Licences des éléments tiers

Les licences de toutes les bibliothèques compilées dans Penderie sont dans [`packaging/licences/`](packaging/licences/) et jointes au zip. En particulier :

- Polices **Inter** et **Space Grotesk** : SIL Open Font License 1.1 (textes dans `src/assets/fonts/`).
- Images des vêtements d'exemple : dessinées pour ce projet (sources SVG dans `src-tauri/samples/sources/`).
- Modèle de détourage **u2netp** (U²-Net, Xuebin Qin et al., 2020) : licence Apache 2.0, usage et redistribution gratuits (texte, auteurs et source dans `src-tauri/models/`).

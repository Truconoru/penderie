# Comprendre le projet Penderie

Ce document explique **comment Penderie est construite**, pour apprendre les bases de l'informatique à travers un vrai projet. Il a grandi avec l'application, étape par étape : le journal ci-dessous dit ce que chacune a ajouté. Si tu modifies Penderie, garde-le à jour de la même façon.

> **État actuel : les 9 étapes sont faites (version 0.9.0).** Penderie est complète :
>
> - **Garde-robe** (étape 2) : tes vêtements, rangés dans une base de données sur ton ordinateur, avec une grille, des filtres, une recherche, une fiche à modifier ou à supprimer.
> - **Numériser** (étape 3) : une photo, le **détourage automatique** par un petit modèle d'IA qui tourne sur ton ordinateur, la retouche du contour, une fiche pré-remplie.
> - **Tenues** et **Planning** (étape 4) : composer une tenue (Veste, Haut, Bas, Chaussures et accessoires), en tirer une au hasard avec « Surprends-moi », des suggestions autour des pièces délaissées, la prévoir dans la semaine ou la noter « portée aujourd'hui » ; le mois, avec les tenues portées et prévues.
> - **Galerie** (étape 5) : tes **looks** (les tenues que tu enregistres), posés « à plat » comme sur une photo prise d'en haut, des filtres par occasion, un cœur pour les favoris, des **moodboards**, et l'**export d'un look en image PNG** pour le partager.
> - **Statistiques** et **Tes données** (étape 6) : les pièces les plus et les moins portées, la répartition par catégorie et par couleur, celles que tu n'as pas mises depuis des mois ; l'export et l'import de toute la garde-robe dans un fichier zip, et des **sauvegardes** datées, dont une automatique par jour.
> - **Le zip à donner** (étapes 7 et 8) : pour Windows et pour **Mac** (puce Apple et Intel, macOS 11 ou plus récent). On le décompresse, on double-clique sur **« Installer Penderie »**, sans droits administrateur ; la désinstallation garde tes données. Comme il n'y a pas de Mac ici, c'est un Mac prêté par **GitHub Actions** qui compile la version Mac, fabrique le zip et l'essaie.
> - **La relecture finale** (étape 9) : ce guide, le LISEZMOI et les autres documents relus et comparés au code, et les exercices refaits pour vérifier qu'ils marchent.

**Comment le lire :**

- Pas besoin de tout lire d'un coup : chaque section se lit seule, et renvoie aux autres quand il le faut.
- Les mots techniques sont expliqués dans le **glossaire** (section 15).
- Le texte `écrit comme ceci` est du code, un nom de fichier ou une commande à taper.
- Les schémas s'affichent tout seuls sur GitHub et dans VS Code (avec une extension « Mermaid »). Ailleurs, tu verras leur texte, qui reste lisible.

## Journal des étapes

| Étape | Ce qui a été ajouté | Sections mises à jour |
|---|---|---|
| 1. Préparation | Projet Tauri qui s'ouvre, polices et couleurs de la maquette, pont interface ↔ Rust, verrous anti-internet, script de vérification de Windows | 1, 2, 3, 9, 10, 11, 12, 13, 14, 15 et l'annexe |
| 2. Base de données et Garde-robe | Base SQLite et dossier des données, 11 vêtements d'exemple, écran Garde-robe (filtres, recherche, fiche, modification, suppression), menu latéral, thème sombre, fenêtre « Tes données » | 1, 2, 3, **4**, 9, 10, 11, 13, 14, 15 et l'annexe |
| 3. Numérisation | Assistant Numériser en 3 étapes : photo (webcam, glisser-déposer, fichiers, import en lot), détourage automatique (modèle u2netp exécuté en local) avec retouche à la gomme et au pinceau, fiche pré-remplie (couleur détectée + 2 alternatives, catégorie et saisons retenues d'une photo à l'autre) | **5**, 9, 10, 11, 14, 15 et l'annexe |
| 4. Tenues et planning | Écran Tenues : 4 emplacements + accessoires, « Changer », cadenas, saisons, « Surprends-moi » (tirage au hasard de saison), 3 suggestions autour des pièces délaissées, semaine à planifier, « Portée aujourd'hui » (compteurs mis à jour). Écran Planning : calendrier du mois, tenues portées et prévues, détail du jour. 2 vêtements d'exemple d'hiver | 1, 2, **4**, **6** (nouvelle), 9, 10, 11, 13, 14, 15 et l'annexe |
| 5. Galerie de mode et export | Écran Galerie : les looks (tenues enregistrées) en « mise à plat », filtres Tout, Favoris, Bureau, Soirée, Week-end, Sport et Idées (looks jamais portés), cœur des favoris, « porté N fois », panneau de détail. Moodboards : créer, renommer, choisir les looks, supprimer. « Ajouter à la galerie » depuis l'écran Tenues. Export d'un look en image PNG, avec la fenêtre « Enregistrer sous » du système. 4 looks et 1 moodboard d'exemple, images d'exemple recadrées | 1, 2, 3, 4, 6, **7** (nouvelle), 9, 10, 11, 13, 14, 15 et l'annexe |
| 6. Statistiques et sauvegardes | Écran Statistiques : pièces les plus et les moins portées, répartition par catégorie et par couleur, pièces pas portées depuis 1, 3, 6 ou 12 mois (avec « Créer une tenue »). Écran Tes données : export de toutes les données dans un fichier zip, import avec aperçu et confirmation (copie de sécurité juste avant), sauvegardes datées (automatique une fois par jour au démarrage, manuelle, nombre gardé réglable, restaurer, supprimer). Restauration possible depuis l'écran d'erreur si la base est abîmée. Les messages temporaires restent affichés tant que la souris est dessus | 1, 2, 3, 4, **8** (nouvelle), 9, 10, 11, 12, 13, 14, 15 et l'annexe |
| 7. Packaging Windows | Le zip à donner : `Penderie.exe`, « Installer Penderie » et « Desinstaller Penderie » (un double-clic, sans ouvrir PowerShell), les scripts `setup.ps1` et `uninstall.ps1` commentés ligne par ligne, un LISEZMOI pour une personne qui ne connaît pas l'informatique, et les licences. L'installation copie Penderie dans ton compte (`%LOCALAPPDATA%\Programs\Penderie`), crée les raccourcis du Bureau et du menu Démarrer et l'ajoute à Paramètres > Applications ; la désinstallation retire tout cela et garde tes données et tes sauvegardes. Un double-clic sur `outils\fabriquer-zip-windows.cmd` compile Penderie et fabrique le zip | 2, 3, 4, 9, 10, **11**, **12**, 13, 14, 15 et l'annexe |
| 8. GitHub Actions et version Mac | Le projet sur GitHub (dépôt `Truconoru/penderie`) et deux workflows GitHub Actions : « Vérifications » (compilation et tests sous Linux à chaque envoi) et « Fabriquer les zips » (à la demande : Penderie compilée pour les deux sortes de Mac en un seul programme **universel**, signée « ad hoc », zip Mac fabriqué puis essayé sur trois Mac ; zip Windows en bonus, essayé sur un Windows). Le zip Mac : `Penderie.app`, « Installer Penderie » et « Desinstaller Penderie » (scripts bash commentés ligne par ligne, lancés par un double-clic dans le Finder), le LISEZMOI (partie Mac en premier) et les licences. Penderie sur Mac : la phrase de la demande d'accès à la caméra, un menu en français, les raccourcis ⌘. Le guide `docs/GITHUB_PAS_A_PAS.md` | 2, 3, 4, 9, 10, 11, **12**, **13**, 14, 15 et l'annexe |
| 9. Relecture finale | Relecture de ce guide, du LISEZMOI, du README et des autres guides, comparés au code : chiffres, chemins, noms de boutons et explications des scripts mis à jour. Exercices refaits dans une copie du projet (l'exercice 4 passe maintenant par `GarmentFields.svelte`, les champs partagés par « Modifier la fiche » et « Numériser »). « Apps » remplace le Launchpad depuis macOS 26, dans les scripts Mac et la documentation. Le LISEZMOI explique mieux les sauvegardes. La page n'a plus le droit d'afficher des images `data:`, dont rien ne se servait. Version 0.9.0 | 1, 3, 5, 8, 9, 10, 11, 12, 13, 14, 15 et l'annexe |

Les numéros de la dernière colonne sont ceux d'aujourd'hui : l'étape 4 a inséré la section 6, l'étape 5 la section 7, l'étape 6 la section 8, et les sections suivantes ont avancé d'un cran à chaque fois.

---

## Sommaire

1. [Vue d'ensemble](#1-vue-densemble)
2. [Les langages](#2-les-langages)
3. [Tauri et la WebView](#3-tauri-et-la-webview)
4. [La base de données](#4-la-base-de-données)
5. [Le détourage](#5-le-détourage)
6. [Les tenues et le planning](#6-les-tenues-et-le-planning)
7. [La galerie et l'export d'une image](#7-la-galerie-et-lexport-dune-image)
8. [Les statistiques et tes données](#8-les-statistiques-et-tes-données)
9. [La structure des dossiers](#9-la-structure-des-dossiers)
10. [La compilation](#10-la-compilation)
11. [La sécurité](#11-la-sécurité)
12. [Les scripts](#12-les-scripts)
13. [Git et GitHub](#13-git-et-github)
14. [« Comment je modifie X ? »](#14--comment-je-modifie-x--)
15. [Glossaire](#15-glossaire)
- [Annexe : pourquoi ces choix techniques ?](#annexe--pourquoi-ces-choix-techniques-)

---

## 1. Vue d'ensemble

### L'image du restaurant

Penderie fonctionne comme un petit restaurant :

| Dans un restaurant | Dans Penderie | Fait avec |
|---|---|---|
| **La salle** : ce que le client voit et touche | **L'interface** : les écrans, les boutons, les photos | HTML, CSS, TypeScript (avec Svelte) |
| **La cuisine** : là où le vrai travail se fait | **Le cœur** : lire et écrire les fichiers, la base de données, le traitement des photos | Rust (avec Tauri) |
| **Le passe-plat** : la salle passe une commande, la cuisine renvoie le plat | **Le pont** : l'interface envoie une demande (`invoke`), Rust renvoie une réponse | Tauri |
| **Le garde-manger** | **Le dossier `data/`** : la base de données et les photos | SQLite, fichiers images |
| **Les portes fermées à clé** | **Les verrous** : rien ne sort vers internet | CSP, permissions, garde-fou |

Les clients (toi) ne vont jamais en cuisine : ils passent par le passe-plat. De la même façon, l'interface n'a **pas le droit** de toucher directement aux fichiers de ton ordinateur. Elle doit **demander** à Rust, qui ne répond qu'aux demandes prévues à l'avance.

### Qui parle à qui

```mermaid
flowchart LR
    subgraph PC["Ton ordinateur : tout reste ici"]
        subgraph APP["Application Penderie"]
            UI["Interface<br/>HTML, CSS, TypeScript (Svelte)<br/>affichée par la WebView"]
            CORE["Cœur<br/>Rust + Tauri"]
            UI -- "demande : invoke()" --> CORE
            CORE -- "réponse (JSON)" --> UI
        end
        DATA[("Dossier data/<br/>base SQLite + photos")]
        CORE <--> DATA
    end
    NET(("Internet"))
    APP -- "bloqué" --x NET
```

Version texte du schéma :

```text
┌──────────────── Ton ordinateur (tout reste ici) ─────────────────┐
│  ┌──────────── Application Penderie ─────────────┐                │
│  │  Interface (HTML, CSS, TypeScript)            │                │
│  │        │  demande : invoke("list_garments")   │                │
│  │        ▼          ▲ réponse (JSON)            │                │
│  │  Cœur Rust (Tauri) ─────────────────────────────► dossier data/ │
│  └───────────────────────────────────────────────┘                │
└───────────────────────────────────────────────────────────────────┘
                 ✕ aucune connexion vers internet
```

### Ce qui se passe quand tu cherches « hiver »

```mermaid
sequenceDiagram
    actor Toi
    participant UI as Interface (WardrobeScreen.svelte)
    participant Pont as Pont Tauri
    participant Rust as Cœur Rust (commands.rs, garments.rs)
    participant DB as Base SQLite (penderie.db)
    Toi->>UI: tape « hiver » dans la recherche
    Note over UI: attend 200 ms que tu aies fini de taper
    UI->>Pont: invoke("list_garments", { query: "hiver" })
    Pont->>Rust: appelle list_garments avec le texte « hiver »
    Rust->>DB: requête SQL : lire tous les vêtements
    DB-->>Rust: les lignes de la table
    Note over Rust: garde ceux qui contiennent « hiver »,<br/>sans tenir compte des accents
    Rust-->>Pont: la liste des vêtements trouvés
    Pont-->>UI: la même liste, traduite en JSON
    UI-->>Toi: affiche les 9 cartes trouvées
```

1. Tu tapes « hiver » dans la barre de recherche. L'écran `src/screens/WardrobeScreen.svelte` attend 200 millisecondes que tu aies fini de taper, pour ne pas lancer une recherche à chaque lettre.
2. Il appelle `api.listGarments("hiver")`, une petite fonction de `src/lib/api.ts` qui fait `invoke("list_garments", { query: "hiver" })` : « Rust, exécute ta commande `list_garments` avec ce texte ».
3. Tauri transmet la demande à la fonction Rust `list_garments`, dans `src-tauri/src/commands.rs`. Elle emprunte la connexion à la base et appelle `garments::list`, dans `src-tauri/src/garments.rs`.
4. `garments::list` envoie une **requête SQL** à la base, qui renvoie les vêtements avec leur nombre de jours portés (section 4).
5. Rust garde ceux dont le nom, la couleur, la catégorie, les saisons ou les étiquettes contiennent « hiver », sans tenir compte des majuscules ni des accents.
6. Tauri traduit la liste en **JSON**, un format texte que TypeScript sait lire, et Svelte affiche les cartes.

Toutes les actions suivent ce même chemin : enregistrer une fiche (`update_garment`), supprimer un vêtement (`delete_garment`), retenir le thème choisi (`set_setting`), tirer une tenue au hasard (`surprise_outfit`), noter une tenue portée (`add_to_calendar`), ajouter un look à la galerie (`save_look`), calculer les statistiques (`get_stats`), faire une sauvegarde (`backup_now`)… La liste complète des commandes est dans `src-tauri/src/lib.rs`, et leur version TypeScript dans `src/lib/api.ts`.

---

## 2. Les langages

### Pourquoi plusieurs langages ?

Chaque langage a son métier, comme dans une maison :

| Langage | Son rôle | Dans la maison | Où le trouver dans Penderie |
|---|---|---|---|
| **HTML** | La **structure** : titres, paragraphes, boutons, images | Les murs, les portes, les fenêtres | La partie centrale des fichiers `.svelte`, et `index.html` |
| **CSS** | L'**apparence** : couleurs, polices, tailles, placement | La peinture et la décoration | Les balises `<style>` des fichiers `.svelte`, et `src/styles/` |
| **TypeScript** | Le **comportement** : que faire quand on clique, quoi afficher | L'électricité : un interrupteur allume une lampe | Les balises `<script lang="ts">` et les fichiers `.ts` |
| **Rust** | Le **travail lourd et protégé** : fichiers, base de données, traitement d'images | Le local technique (chaudière, compteur) : invisible mais essentiel | Le dossier `src-tauri/src/` |

La raison principale du mélange : **la WebView ne comprend que HTML, CSS et JavaScript**. Pour tout ce qu'elle ne sait pas ou n'a pas le droit de faire (lire tes fichiers, calculer vite sur des images), on passe par Rust.

### Les trois parties d'un fichier `.svelte`

Svelte permet d'écrire le HTML, le CSS et le TypeScript d'un même morceau d'écran dans **un seul fichier**. Extrait simplifié de `src/screens/wardrobe/GarmentCard.svelte`, la carte d'un vêtement dans la grille :

```svelte
<script lang="ts">
  // 1. LE COMPORTEMENT (TypeScript)
  // Ce que l'écran Garde-robe donne à la carte : le vêtement à afficher,
  // s'il est sélectionné, et quoi faire quand on clique dessus.
  let { garment, selected, onselect } = $props();
</script>

<!-- 2. LA STRUCTURE (HTML) -->
<button class="card" class:selected onclick={onselect}>
  <span class="color-dot" style:background-color={garment.colorHex}></span>
  <span class="name">{garment.name}</span>
</button>

<style>
  /* 3. L'APPARENCE (CSS) : ne s'applique qu'à ce fichier */
  .card { border: 1px solid var(--color-border); }
  .card.selected { border-color: var(--color-accent); }
</style>
```

Les accolades `{garment.name}` insèrent une valeur dans le HTML ; `class:selected` ajoute la classe `selected` seulement si `selected` est vrai. Au moment de la fabrication, Svelte **traduit** ce fichier en HTML, CSS et JavaScript ordinaires.

Un fichier `.svelte` s'appelle un **composant** : un morceau d'interface réutilisable. L'écran Garde-robe affiche une carte par vêtement en réutilisant le même composant `GarmentCard`.

### Les mots magiques de Svelte

Svelte 5 ajoute à TypeScript quelques mots qui commencent par `$`, appelés **runes** :

| Rune | Ce qu'elle fait | Exemple dans Penderie |
|---|---|---|
| `$state(…)` | Une valeur **surveillée** : quand elle change, l'écran se met à jour tout seul | `let query = $state("")` : le texte de la recherche (`WardrobeScreen.svelte`) |
| `$derived(…)` | Une valeur **calculée** à partir d'autres, recalculée automatiquement | `visible` : les vêtements de la catégorie choisie, recalculés à chaque changement de filtre |
| `$props()` | Ce qu'un composant **reçoit** de celui qui l'affiche | la carte reçoit `garment`, le vêtement à afficher |
| `$derived.by(() => { … })` | Comme `$derived`, quand le calcul prend plusieurs lignes | le bilan du mois, « 1 tenue portée · 3 prévues » (`PlanningScreen.svelte`) |
| `$effect(() => { … })` | Du code **relancé tout seul** quand une valeur qu'il lit change | la semaine de « Planifier » est relue quand tu changes de semaine (`WeekPlanner.svelte`) |

Les runes marchent aussi **hors d'un composant**, dans un fichier dont le nom finit par `.svelte.ts`. C'est ainsi que `src/lib/composer.svelte.ts` garde la tenue en cours de composition : tu peux aller voir la garde-robe et revenir, ta tenue est toujours là, tant que l'application reste ouverte.

### JavaScript et TypeScript

- **JavaScript** est le langage que les navigateurs et les WebViews exécutent.
- **TypeScript**, c'est du JavaScript avec des **types** : des étiquettes qui disent « ceci est un texte », « ceci est un nombre ». Si on se trompe (par exemple, additionner un nom et une date), TypeScript le signale **avant** que l'application ne tourne, comme un correcteur d'orthographe.
- La WebView ne lit pas le TypeScript : l'outil **Vite** le traduit en JavaScript.

Exemple tiré de `src/lib/api.ts` (raccourci) : on décrit la forme exacte d'une fiche vêtement envoyée par Rust.

```ts
export type Garment = {
  id: number;            // number = un nombre
  name: string;          // string = du texte
  colorHex: string;
  seasons: string[];     // string[] = une liste de textes
  brand: string | null;  // du texte, ou rien (la marque est facultative)
  wearCount: number;
  // … (la liste complète est dans le fichier)
};
```

### Rust

Rust est un langage **compilé** : le code est traduit à l'avance en instructions pour le processeur (section 10). Résultat : il est **rapide**, et son compilateur est très strict, ce qui évite toute une famille de bugs (plantages, corruption de mémoire). Il sert ici à tout ce qui touche au disque et aux calculs lourds.

La même fiche, côté Rust (`src-tauri/src/garments.rs`, raccourci) :

```rust
#[derive(Serialize)]                  // « sait se transformer en JSON »
#[serde(rename_all = "camelCase")]    // color_hex (Rust) devient colorHex (TypeScript)
pub struct Garment {
    pub id: i64,                      // i64 = un nombre entier
    pub name: String,                 // String = du texte
    pub color_hex: String,
    pub seasons: Vec<String>,         // Vec<String> = une liste de textes
    pub brand: Option<String>,        // Option = « une valeur, ou rien »
    pub wear_count: i64,
    // …
}
```

Les deux descriptions (TypeScript et Rust) doivent rester **identiques** : si tu ajoutes un champ d'un côté, ajoute-le de l'autre.

### Les autres formats du projet

| Format | Exemples | À quoi il sert |
|---|---|---|
| **JSON** | `package.json`, `tauri.conf.json` | Des réglages rangés en paires `"nom": valeur` |
| **TOML** | `Cargo.toml` | La même idée, avec une syntaxe différente, côté Rust |
| **Markdown** | ce document, `README.md` | Du texte avec une mise en forme simple (`#` = titre, `**gras**`) |
| **PowerShell** | `packaging/windows/*.ps1`, `outils/*.ps1` | Des scripts pour Windows : l'installation, la désinstallation, la fabrication du zip (section 12) |
| **Fichier de commandes** (`.cmd`) | `packaging/windows/*.cmd`, `outils/*.cmd` | Le plus ancien langage de script de Windows, qu'un double-clic lance. Ceux de Penderie ne font qu'une chose : lancer un script PowerShell avec les bonnes options (section 12) |
| **bash** (`.command`, `.sh`) | `packaging/macos/*.command`, `outils/*.sh` | Le langage des scripts du Terminal sur Mac (et Linux) : l'installation et la désinstallation sur Mac, la fabrication et l'essai du zip Mac (section 12). Un fichier `.command` s'ouvre dans le Terminal par un double-clic |
| **YAML** | `.github/workflows/*.yml` | Des réglages rangés par **retraits** (les espaces en début de ligne disent ce qui est « dans » quoi) : ici, le travail confié à GitHub Actions (section 13) |
| **plist** (liste de propriétés) | `src-tauri/Info.plist` | La fiche d'identité d'un programme Mac, en XML (des balises `<key>` et `<string>`) : nom, version, phrase de la demande d'accès à la caméra… (section 3) |
| **JavaScript pour Node.js** (`.mjs`) | `outils/generer-licences.mjs` | Un script lancé par Node.js, en dehors de l'application : il refait les listes de licences (section 10) |
| **SQL** | `src-tauri/migrations/*.sql`, et des requêtes dans `src-tauri/src/*.rs` | Le langage pour créer et interroger la base de données (section 4) |
| **SVG** | les icônes (`src/lib/icons.ts`), les dessins des exemples (`src-tauri/samples/sources/`) | Un dessin décrit par du texte (des traits, des courbes) |
| **PNG** | `src-tauri/samples/*.png` | Une image qui peut avoir des zones transparentes : le fond autour du vêtement |
| **ZIP** | les exports et les sauvegardes de tes données (section 8), la version de Penderie à donner (section 12) | Plusieurs fichiers rangés et compressés dans un seul, que tous les systèmes savent ouvrir |

### Une convention de nommage

Dans le code, les **noms** (variables, fonctions, fichiers) sont **en anglais**, comme dans la quasi-totalité des projets et des bibliothèques. Les **commentaires** et tout ce que l'utilisateur voit sont **en français**. Le petit lexique ci-dessous fait le lien :

| Dans le code | En français |
|---|---|
| `garment` | un vêtement |
| `wardrobe` | la garde-robe |
| `category` : `top`, `bottom`, `outerwear`, `shoes`, `accessory` | la catégorie : haut, bas, veste, chaussures, accessoire |
| `season` : `spring`, `summer`, `autumn`, `winter` | la saison : printemps, été, automne, hiver |
| `tag` | une étiquette (« coton », « bureau »…) |
| `wear`, `worn_on`, `wear_count` | porter, porté le, nombre de fois porté |
| `brand` | la marque |
| `sample` | un exemple (les vêtements de démonstration) |
| `settings` | les réglages |
| `screen`, `card`, `detail`, `form` | un écran, une carte, le panneau de détail, un formulaire |
| `outfit` | une tenue |
| `slot` | un emplacement de la tenue (veste, haut, bas, chaussures, accessoires) |
| `calendar`, `entry` | le planning, une tenue placée sur un jour |
| `planned`, `worn` | prévue, portée |
| `locked` | gardé (cadenas fermé) : « Surprends-moi » n'y touche pas |
| `surprise`, `suggest` | « Surprends-moi », proposer des tenues |
| `random`, `seed` | le hasard, la graine (section 6) |
| `day`, `week`, `today` | un jour, une semaine, aujourd'hui |
| `scan` | numériser *(étape 3)* |
| `gallery`, `look` | la galerie, un look : une tenue enregistrée dans la galerie *(étape 5)* |
| `occasion` : `office`, `evening`, `weekend`, `sport` | l'occasion : bureau, soirée, week-end, sport |
| `favorite` | favori (le cœur) |
| `moodboard` | un moodboard : des looks regroupés autour d'un thème |
| `flatlay` | la mise à plat d'un look : ses pièces posées sur une planche |
| `export` | exporter : fabriquer un fichier à partager (l'image d'un look, ou toutes les données dans un zip) |
| `stats`, `most_worn`, `least_worn`, `dormant` | les statistiques, les plus portées, les moins portées, les pièces « endormies » (pas portées depuis longtemps) *(étape 6)* |
| `backup`, `archive`, `manifest` | une sauvegarde, le fichier zip, la fiche qui décrit le zip *(étape 6)* |
| `import`, `restore`, `prepare`, `confirm` | importer, restaurer, préparer (décompresser et vérifier), confirmer *(étape 6)* |
| `keep`, `prune` | garder (le nombre de sauvegardes gardées), élaguer (effacer les plus anciennes) |
| `install`, `uninstall`, `quarantine` | installer, désinstaller, la quarantaine (la marque « téléchargé d'internet » sur Mac) *(étapes 7 et 8)* |
| `bundle`, `universal` | le paquet `.app` d'un programme Mac (un dossier que le Finder montre comme un seul fichier), le programme universel (puce Apple et Intel) *(étape 8)* |

---

## 3. Tauri et la WebView

### Qu'est-ce que Tauri ?

**Tauri** est une « boîte à outils » pour fabriquer des applications de bureau dont l'interface est faite avec des technologies web (HTML, CSS, TypeScript) et le cœur en Rust. Il fournit la fenêtre, la WebView et le pont entre les deux.

### Qu'est-ce qu'une WebView ?

Une **WebView**, c'est un **navigateur sans barre d'adresse ni onglets**, intégré dans une fenêtre d'application. Tauri n'embarque pas son propre navigateur : il utilise celui que le système fournit déjà.

| Système | WebView utilisée | Basée sur |
|---|---|---|
| Windows | **WebView2** | Microsoft Edge (moteur Chromium) |
| macOS | **WKWebView** | Safari (moteur WebKit) |
| Linux | **WebKitGTK** | WebKit |

Conséquence : l'application reste **légère**. Penderie pèse une cinquantaine de Mo sous Windows, modèle d'IA compris (section 10), alors qu'une application Electron, qui embarque un navigateur complet, dépasse souvent 150 Mo avant même d'avoir son propre contenu. Revers de la médaille : les trois moteurs ont de petites différences, donc on teste sur chaque système.

### « Technologie web » ne veut pas dire « internet »

C'est le point le plus important de cette section.

Une page HTML n'est qu'un **fichier texte**, comme un document Word. Tu peux ouvrir un fichier `.html` sur ton ordinateur sans aucune connexion. Dans Penderie, tous les fichiers de l'interface (HTML, CSS, JavaScript, polices) sont **rangés à l'intérieur de l'exécutable** au moment de la fabrication.

Pour les afficher, la WebView utilise une adresse privée :

- sous Windows : `http://tauri.localhost`
- sous macOS et Linux : `tauri://localhost`

Ces adresses **ressemblent** à des adresses web, mais Tauri les intercepte : elles « bouclent » vers l'intérieur de l'application et ne quittent jamais l'ordinateur. C'est comme un DVD qui contiendrait un site : on le regarde sans internet.

### Les quatre verrous anti-internet

L'application doit être 100 % hors ligne. Plutôt que de compter sur la bonne volonté du code, on pose plusieurs verrous, chacun bloquant ce que l'autre pourrait laisser passer.

**Verrou 1 : la CSP (Content Security Policy, « règles de sécurité du contenu »).** C'est une liste de ce que la page a le droit de charger. La WebView refuse tout le reste. Notre CSP, dans `src-tauri/tauri.conf.json` :

| Règle | Notre valeur | Ce qu'elle veut dire |
|---|---|---|
| `default-src` | `'self'` | Par défaut, seulement depuis l'application elle-même |
| `script-src` | `'self'` | Le code JavaScript : seulement celui de l'application |
| `style-src` | `'self' 'unsafe-inline'` | Les styles de l'application, y compris ceux que Svelte ajoute directement dans la page |
| `img-src` | `'self' asset: http://asset.localhost blob:` | Les images de l'application, les photos de tes vêtements (adresse spéciale `asset`, expliquée plus bas), et celles fabriquées en mémoire par la page (adresses `blob:` ; par exemple les photos qui servent à dessiner l'image d'un look, section 7). Les adresses `data:` (une image écrite en toutes lettres dans la page) ne sont pas autorisées : rien ne s'en sert |
| `font-src` | `'self'` | Les polices : seulement celles embarquées |
| `connect-src` | `ipc: http://ipc.localhost` | Les échanges de données : **uniquement** le pont vers Rust. Aucune adresse internet. |
| `object-src`, `frame-src` | `'none'` | Aucun module externe, aucune page dans la page |
| `base-uri`, `form-action` | `'none'` | Empêche de détourner les liens et les formulaires |

Le bouton **« Vérifier le blocage d'internet »** (dans l'écran « Tes données » : en bas du menu, clique sur « Données stockées sur ce PC », ou « sur ce Mac ») tente volontairement une connexion, et montre qu'elle est refusée par la règle `connect-src`. L'adresse utilisée se termine par `.invalid`, un nom réservé qui n'existe nulle part : même si la CSP manquait, rien ne pourrait partir.

**Verrou 2 : les permissions (« capabilities »).** Avec Tauri 2, l'interface n'a **aucun pouvoir** par défaut. On lui en donne au cas par cas dans `src-tauri/capabilities/default.json`. Nous n'accordons que `core:default` (gérer la fenêtre, recevoir des événements). Il n'y a **pas** de module `http` (qui permettrait à Rust de faire des requêtes pour l'interface), **pas** de module d'ouverture de liens, **pas** de mise à jour automatique.

**Verrou 3 : le garde-fou de navigation** (`src-tauri/src/network_guard.rs`). Si un jour un lien vers un site web se glissait dans l'interface, la fenêtre refuserait d'y aller. Ce garde-fou a ses **tests automatiques** (section 10).

**Verrou 4 : côté Rust, aucune bibliothèque réseau.** On n'ajoute aucune « crate » qui sait contacter internet. Pas de télémétrie (statistiques envoyées à un serveur), pas de compte, pas de mise à jour. Quand une bibliothèque propose des options, on n'active que celles dont on a besoin : la bibliothèque **zip** (étape 6), par exemple, est réglée pour ne savoir faire que lire et écrire des fichiers zip (`default-features = false` dans `src-tauri/Cargo.toml`).

> **Honnêteté :** sous Windows, WebView2 est un composant du système, maintenu par Microsoft. Windows le met à jour lui-même, comme Edge : cela ne passe pas par Penderie. Tauri désactive d'ailleurs par défaut la vérification « SmartScreen » des pages dans la WebView (qui enverrait les adresses visitées à Microsoft).

### Afficher les photos sans ouvrir tout le disque : l'adresse `asset`

Les photos de tes vêtements sont des fichiers rangés dans `data/photos/`, **en dehors** de l'application. Or la WebView n'a pas le droit de lire tes fichiers, et c'est voulu. Tauri prévoit une porte étroite : le **protocole `asset`**. Dans l'interface, la fonction `photoUrl()` (`src/lib/api.ts`) transforme le chemin d'une photo en adresse spéciale (`asset://localhost/…` sous macOS et Linux, `http://asset.localhost/…` sous Windows). Tauri lit alors le fichier et le donne à la WebView. Comme `tauri.localhost`, cette adresse ne quitte jamais l'ordinateur.

Cette porte est **limitée au seul dossier des photos**. Dans `tauri.conf.json`, la liste des dossiers permis est vide (`"scope": []`) ; au démarrage, Rust y ajoute `data/photos/` et rien d'autre (`src-tauri/src/state.rs`). Une image située ailleurs sur le disque serait refusée.

### Le mode développement et la version finale

| | Mode développement | Version finale |
|---|---|---|
| Commande | `npm run tauri dev` | Windows : double-clic sur `outils\fabriquer-zip-windows.cmd`, qui lance `tauri build` (section 10). Mac : sur un Mac de GitHub, bouton « Run workflow » (section 13) |
| D'où vient l'interface | Du serveur de **Vite**, à l'adresse `http://127.0.0.1:1420` (`127.0.0.1` = « cet ordinateur uniquement ») | De l'intérieur de l'exécutable |
| Modifications | Visibles **tout de suite** (rechargement à chaud) | Il faut refabriquer l'application |
| Vitesse | Plus lent, mais pratique pour tester | Optimisé |
| Résultat | Une fenêtre ouverte depuis le Terminal | `Penderie.exe` (Windows) ou `Penderie.app` (Mac), rangé avec les scripts dans un zip à donner |

### Le fichier `tauri.conf.json`, clé par clé

| Clé | Valeur | Rôle |
|---|---|---|
| `productName` | `Penderie` | Le nom affiché de l'application |
| `version` | `0.9.0` | Le numéro de version (augmenté à chaque étape : 0.9.0 pour l'étape 9). Il est écrit dans chaque sauvegarde (section 8), dans le nom des zips, dans `Penderie.exe` (Propriétés > Détails) et dans le `Info.plist` de `Penderie.app`, où les scripts d'installation le lisent (section 12) |
| `identifier` | `fr.penderie.garderobe` | L'identifiant unique de l'application, utilisé par macOS (sous forme de « nom de domaine à l'envers ») |
| `build.devUrl` | `http://127.0.0.1:1420` | Où trouver l'interface en mode développement |
| `build.frontendDist` | `../dist` | Où trouver l'interface fabriquée par Vite, pour l'embarquer |
| `build.beforeDevCommand` / `beforeBuildCommand` | `npm run dev` / `npm run build` | Ce que Tauri lance avant de démarrer |
| `app.windows` | 1200 × 780, minimum 900 × 600 | La taille de la fenêtre |
| `app.security.csp` / `devCsp` | voir le tableau plus haut | Les règles de sécurité (version finale / développement) |
| `app.security.freezePrototype` | `true` | Une protection de plus contre certaines attaques en JavaScript |
| `app.security.assetProtocol` | `enable: true`, `scope: []` | Active l'adresse `asset` pour afficher les photos ; la liste des dossiers permis est vide au départ (Rust n'y ajoute que `data/photos/`) |
| `bundle.active` | `false` | Pas d'installateur : `tauri build` fabrique seulement le programme, et notre script le range dans un zip (section 10) |
| `bundle.publisher` | `Penderie (projet personnel)` | Le nom de l'éditeur, écrit dans les informations cachées de `Penderie.exe` (les antivirus les lisent). Le script d'installation affiche le même texte dans Paramètres > Applications |
| `bundle.copyright` | `Penderie, projet personnel, 2026` | La mention « Copyright » écrite dans `Penderie.exe` (Propriétés > Détails) |
| `bundle.icon` | `icons/...` | Les icônes de l'application, à toutes les tailles (`icon.icns` pour le Mac, `icon.ico` pour Windows) |
| `bundle.macOS.minimumSystemVersion` | `11.0` | La plus ancienne version de macOS acceptée (macOS 11, « Big Sur ») : le Mac refuse d'ouvrir Penderie sur un système plus ancien, au lieu de l'ouvrir à moitié cassée (voir « Sur Mac » ci-dessous) |
| `bundle.macOS.signingIdentity` | `-` | La signature du programme Mac : « - » veut dire **ad hoc**, une signature sans certificat (section 11) |
| `bundle.macOS.hardenedRuntime` | `false` | Pas de « runtime renforcé » : il ne sert qu'à la vérification payante d'Apple (la « notarisation », section 11), et il obligerait à déclarer en plus l'accès à la caméra |

### Sur Mac : ce qui change

La même interface tourne sur Mac, avec trois différences.

**Le moteur de la page est celui de Safari** (WKWebView). Il est mis à jour avec macOS, pas séparément comme WebView2 sous Windows, et pas non plus avec Safari : sur le Mac de GitHub sous macOS 15, Safari était en version 27, mais le moteur prêté aux applications était resté celui de macOS 15, de l'époque de Safari 18. Un vieux macOS a donc un vieux moteur : par exemple, la fenêtre de confirmation de Penderie (l'élément HTML `<dialog>`) demande le moteur de Safari 15.4, arrivé avec les mises à jour de macOS 11. D'où la règle du LISEZMOI : « macOS 11 (Big Sur) ou plus récent, **avec ses dernières mises à jour** ». Pour les rares réglages de couleur que ce moteur ne connaît qu'à partir de Safari 16.2 (`color-mix`), le CSS donne d'abord une couleur de secours, que les moteurs plus anciens utilisent à la place (`src/App.svelte`, `src/screens/ScanScreen.svelte`).

Un vieux moteur a aussi ses vieilles habitudes. Chaque navigateur applique d'abord **ses propres styles par défaut** (la « feuille de style du navigateur ») : c'est elle qui donne une bordure grise à un bouton sans style. Jusqu'à macOS 15, celle du moteur de Safari ajoute aux boutons `align-items: flex-start` (« ne pas étirer le contenu »), ce que ne font ni le moteur de Windows ni celui de Linux. La capture d'écran prise par GitHub Actions sur un Mac sous macOS 15 l'a montré : les cartes de la garde-robe s'affichaient **sans photo**. Une carte est un bouton qui range son contenu en colonne ; sa photo n'a pas de contenu à elle (l'image est posée par-dessus, en `position: absolute`), donc, non étirée, elle prenait une largeur nulle, et sa hauteur, calculée par `aspect-ratio: 1`, était nulle aussi. La correction tient en une ligne, `align-items: stretch`, écrite dans les quatre sortes de cartes (garde-robe, choix d'un vêtement, looks, moodboards) : un style écrit par la page passe toujours avant celui du navigateur. Elle a été vérifiée dans le moteur de macOS 15, sur un Mac de GitHub (photo de 0 × 0 point avant, de 195 × 195 après). **À retenir** : un bouton qui range son contenu avec `display: flex` ou `grid` doit fixer lui-même son alignement (`align-items`, ou `place-items` pour une grille).

**Le fichier `src-tauri/Info.plist`.** Sur Mac, chaque application contient une fiche d'identité, le fichier `Info.plist` (nom, version, identifiant, langue…). Tauri l'écrit tout seul et y ajoute le contenu de notre fichier :

| Clé | Notre valeur | Rôle |
|---|---|---|
| `NSCameraUsageDescription` | « Penderie utilise la caméra pour photographier tes vêtements. Les photos restent sur ce Mac. » | Le texte de la question que pose le Mac la première fois que Penderie ouvre la webcam. **Obligatoire** : sans lui, macOS fermerait Penderie à l'instant où elle allume la caméra |
| `CFBundleDevelopmentRegion` et `CFBundleLocalizations` | `fr` | L'application est en français : les boutons fournis par macOS (« Annuler », « Enregistrer » dans « Enregistrer sous ») s'affichent en français |
| `LSApplicationCategoryType` | `public.app-category.lifestyle` | La catégorie « Style de vie », utilisée par le Finder |

**La barre de menus.** Sur Mac, le menu d'une application est en haut de l'écran, pas dans la fenêtre. Celui que Tauri fournit est en anglais (File, Edit, Window…) : `src-tauri/src/macos_menu.rs` le remplace par un menu en français (Penderie, Fichier, Édition, Présentation, Fenêtre), avec « À propos de Penderie » et « Quitter Penderie ». Le menu Édition n'est pas décoratif : c'est lui qui fait marcher Cmd+C, Cmd+V et Cmd+Z dans les champs de texte. Ce fichier n'est compilé que pour le Mac (`#[cfg(target_os = "macos")]` dans `lib.rs`). Dans l'interface, les raccourcis affichés s'adaptent : « Annuler (⌘Z) » sur Mac, « Annuler (Ctrl+Z) » ailleurs.

---

## 4. La base de données

### Où sont rangées tes données ?

Tout ce que tu enregistres dans Penderie est rangé dans **un seul dossier**, `data/`, **séparé de l'application** :

| Système | Emplacement du dossier `data/` |
|---|---|
| Windows | `C:\Users\<ton nom>\AppData\Local\Penderie\data` (raccourci : `%LOCALAPPDATA%\Penderie\data`) |
| macOS | `~/Library/Application Support/Penderie/data` (`~` = ton dossier personnel) |
| Linux | `~/.local/share/penderie/data` |

Le plus simple pour l'ouvrir : en bas du menu, clique sur **« Données stockées sur ce PC »** (« sur ce Mac » sur un Mac : l'écran « Tes données », section 8), puis sur **« Ouvrir le dossier des données »**.

```text
Penderie/
├── data/               TES DONNÉES
│   ├── penderie.db     La base de données : toutes les fiches, dans un seul fichier
│   └── photos/         Les images des vêtements (un fichier par vêtement)
└── sauvegardes/        Les copies datées de data/, en fichiers .zip (depuis l'étape 6, section 8)
```

Mettre à jour l'application ne touche **jamais** à ce dossier : l'application et tes données vivent à deux endroits différents.

Depuis l'étape 7, c'est vrai aussi pour l'installation. Sous Windows, le programme est copié dans un **autre** dossier, `%LOCALAPPDATA%\Programs\Penderie`. Installer une nouvelle version remplace ce dossier-là ; désinstaller Penderie le supprime, mais **garde** le dossier `Penderie` de tes données et de tes sauvegardes (section 12). Sur Mac (étape 8), c'est pareil : le programme, `Penderie.app`, est dans le dossier Applications, et tes données restent dans `~/Library/Application Support/Penderie`.

Les **sauvegardes** sont rangées **à côté** de `data/`, pas dedans : sinon, chaque sauvegarde contiendrait toutes les précédentes, et grossirait à chaque fois.

> **En mode développement** (`npm run tauri dev`), Penderie utilise un autre dossier, `Penderie-dev` au lieu de `Penderie` (`penderie-dev` sous Linux) : tes essais de programmation ne peuvent pas abîmer tes vraies données.

### Qu'est-ce qu'une base de données ?

Une **base de données**, c'est un classeur très bien rangé. Elle contient des **tables** : des tableaux avec des **colonnes** fixes et **une ligne par élément**. Voici le début de la table `garments` (les vêtements), remplie avec les exemples :

| id | name | category | color_name | color_hex | is_sample |
|---|---|---|---|---|---|
| 1 | T-shirt blanc | top | Blanc | #F5F5F0 | 1 |
| 2 | Chemise en jean | top | Bleu jean | #4A6A8C | 1 |
| 3 | Pull col roulé | top | Vert sapin | #2F5D50 | 1 |
| 4 | Jean brut | bottom | Bleu marine | #1F2A44 | 1 |

**SQLite** est le moteur qui gère cette base. Sa particularité : toute la base tient dans **un seul fichier** (`penderie.db`), sans serveur ni installation. Le moteur est **inclus dans l'exécutable** de Penderie (option `bundled` dans `src-tauri/Cargo.toml`). C'est la base de données la plus répandue au monde : il y en a dans chaque téléphone et dans chaque navigateur.

Pourquoi pas un simple fichier texte ? Parce qu'une base de données :

- retrouve vite une information, même parmi des milliers ;
- fait respecter des règles (un vêtement a forcément un nom ; sa catégorie doit exister) ;
- ne laisse jamais un fichier à moitié écrit, même si l'ordinateur s'éteint d'un coup (voir « Les transactions » plus bas).

Les **photos ne sont pas dans la base** : elles sont rangées à côté, dans `data/photos/`, et la base ne garde que leur **nom de fichier** (colonne `photo_file`). La base reste ainsi petite et rapide, et tes photos restent des fichiers ordinaires.

### Le schéma : les tables de Penderie

Les tables sont créées par les fichiers SQL de `src-tauri/migrations/`, commentés ligne par ligne : `001_garde_robe.sql` pour la garde-robe (étape 2), `002_tenues.sql` pour les tenues et le planning (étape 4), `003_galerie.sql` pour la galerie (étape 5).

| Table | Ce qu'elle contient | Une ligne = |
|---|---|---|
| `garments` | Les fiches des vêtements | un vêtement |
| `categories` | Les 5 catégories : Hauts, Bas, Vestes, Chaussures, Accessoires | une catégorie |
| `seasons` | Les 4 saisons | une saison |
| `garment_seasons` | Les saisons de chaque vêtement | un couple (vêtement, saison) |
| `tags` | Les étiquettes (« coton », « bureau »…), chacune écrite une seule fois | une étiquette |
| `garment_tags` | Quelles étiquettes sur quels vêtements | un couple (vêtement, étiquette) |
| `garment_wears` | Les jours où chaque vêtement a été porté | un vêtement porté un jour donné |
| `outfits` | Les tenues (section 6) | une tenue |
| `outfit_items` | Les pièces de chaque tenue, avec leur emplacement | un couple (tenue, vêtement) |
| `outfit_days` | Le planning : quelle tenue, quel jour, prévue ou portée | une tenue placée sur un jour |
| `looks` | Les looks de la galerie : une tenue enregistrée, avec un nom et un cœur (section 7) | un look |
| `occasions` | Les 4 occasions : Bureau, Soirée, Week-end, Sport | une occasion |
| `look_occasions` | Les occasions de chaque look | un couple (look, occasion) |
| `moodboards` | Les moodboards (« Automne 2026 »…) | un moodboard |
| `moodboard_looks` | Quels looks dans quels moodboards | un couple (moodboard, look) |
| `settings` | Les réglages, comme le thème clair ou sombre | un réglage |

Le même schéma en image, avec les colonnes principales (`PK` = clé primaire, `FK` = clé étrangère, expliquées plus bas). Chaque trait relie deux tables et se lit : « **un** élément du côté `||` pour **zéro, un ou plusieurs** du côté `o{` ». Par exemple : une catégorie contient plusieurs vêtements, mais un vêtement n'a qu'une catégorie. La table `settings`, reliée à aucune autre, n'y figure pas ; les tables des tenues et celles de la galerie ont leur propre schéma, sections 6 et 7.

```mermaid
erDiagram
    categories ||--o{ garments : "contient"
    garments ||--o{ garment_seasons : "se porte en"
    seasons ||--o{ garment_seasons : "concerne"
    garments ||--o{ garment_tags : "reçoit"
    tags ||--o{ garment_tags : "posée sur"
    garments ||--o{ garment_wears : "a été porté"

    garments {
        INTEGER id PK
        TEXT name "ex. T-shirt blanc"
        TEXT category FK "ex. top"
        TEXT brand "facultative"
        TEXT color_name "ex. Blanc"
        TEXT color_hex "code couleur"
        TEXT photo_file "nom du fichier photo"
        INTEGER is_sample "1 = exemple"
    }
    categories {
        TEXT code PK "ex. top"
        TEXT label "ex. Haut"
        TEXT label_plural "ex. Hauts"
    }
    seasons {
        TEXT code PK "ex. winter"
        TEXT label "ex. Hiver"
    }
    garment_seasons {
        INTEGER garment_id FK
        TEXT season FK
    }
    tags {
        INTEGER id PK
        TEXT name "ex. coton"
    }
    garment_tags {
        INTEGER garment_id FK
        INTEGER tag_id FK
    }
    garment_wears {
        INTEGER id PK
        INTEGER garment_id FK
        TEXT worn_on "ex. 2026-12-12"
        INTEGER from_outfit "1 = noté par une tenue"
    }
```

### Pourquoi tant de tables ?

Un vêtement peut avoir **plusieurs saisons**. On pourrait écrire « automne, hiver » dans une seule case, mais chercher « tous les vêtements d'hiver » deviendrait fragile, et une faute de frappe (« hivers ») passerait inaperçue. La règle d'or des bases de données : **une case = une seule information**. D'où la table `garment_seasons`, avec une ligne par couple :

| garment_id | season |
|---|---|
| 3 *(Pull col roulé)* | autumn |
| 3 *(Pull col roulé)* | winter |

Même idée pour les étiquettes : `tags` contient chaque étiquette **une seule fois**, et `garment_tags` dit lesquelles vont sur quel vêtement. C'est une relation **« plusieurs à plusieurs »** : un vêtement a plusieurs étiquettes, et une étiquette sert à plusieurs vêtements.

### Les clés : comment les tables se relient

- **La clé primaire** (`PRIMARY KEY`) identifie chaque ligne de façon unique, comme un numéro de dossier. Pour `garments`, c'est `id` : SQLite donne automatiquement le numéro suivant à chaque nouveau vêtement.
- **Une clé étrangère** (`REFERENCES`) est une colonne qui **pointe vers** la clé primaire d'une autre table. `garments.category` pointe vers `categories.code` : SQLite refuse un vêtement de catégorie `chaussettes` tant que cette catégorie n'existe pas.
- **`ON DELETE CASCADE`** (« suppression en cascade ») : quand on supprime un vêtement, SQLite supprime **automatiquement** ses saisons, ses étiquettes et ses jours portés. Rien ne reste à l'abandon.

> SQLite ne vérifie les clés étrangères que si on le lui demande, à chaque ouverture : c'est la ligne `connection.pragma_update(None, "foreign_keys", true)` de `src-tauri/src/db.rs`.

### Les compteurs sont calculés, jamais stockés

« Porté 14 fois », « Dernière fois : il y a 2 jours » : ces chiffres ne sont écrits **nulle part**. La base garde seulement **la liste des jours** où chaque vêtement a été porté (table `garment_wears`), et Rust compte au moment d'afficher. Voici, simplifiée, la requête qui lit les vêtements (`SELECT_GARMENTS` dans `src-tauri/src/garments.rs`) :

```sql
SELECT g.id, g.name,
       COUNT(w.id)    AS wear_count,    -- le nombre de jours portés
       MAX(w.worn_on) AS last_worn_on   -- le jour le plus récent
FROM garments AS g
LEFT JOIN garment_wears AS w ON w.garment_id = g.id
GROUP BY g.id;
```

| Morceau | Ce qu'il veut dire |
|---|---|
| `SELECT …` | « Donne-moi ces colonnes… » |
| `FROM garments AS g` | « … de la table des vêtements », surnommée `g` pour écrire moins |
| `LEFT JOIN garment_wears AS w ON w.garment_id = g.id` | « Rattache à chaque vêtement ses jours portés. » **LEFT** : garde aussi les vêtements jamais portés |
| `COUNT(w.id)`, `MAX(w.worn_on)` | Compte les jours ; prend la date la plus récente |
| `GROUP BY g.id` | « Une seule ligne de résultat par vêtement » |
| `-- …` | Un commentaire : ignoré par SQLite |

Pourquoi calculer plutôt que ranger un compteur ? Un compteur rangé à part pourrait un jour ne plus correspondre à la réalité. Calculé à partir de la liste, il est **toujours juste**. Et la règle `UNIQUE (garment_id, worn_on)` empêche de compter deux fois le même jour.

Depuis l'étape 4, ce sont surtout les **tenues** qui remplissent cette liste : noter une tenue « portée » ajoute le jour à **chacune de ses pièces**, et l'annuler l'en retire (section 6). La façon de compter, elle, ne change pas.

> Les dates sont écrites `AAAA-MM-JJ` (année, mois, jour). Dans cet ordre, l'ordre alphabétique est aussi l'ordre du calendrier : `MAX` donne donc bien la date la plus récente.

### Quatre phrases de SQL à connaître

```sql
-- Lire : les hauts, par ordre alphabétique
SELECT name, color_name FROM garments WHERE category = 'top' ORDER BY name;

-- Ajouter une ligne
INSERT INTO tags (name) VALUES ('lin');

-- Modifier : renommer le vêtement n° 4
UPDATE garments SET name = 'Jean brut foncé' WHERE id = 4;

-- Supprimer le vêtement n° 4 (ses saisons, étiquettes et jours portés partent avec lui)
DELETE FROM garments WHERE id = 4;
```

> **Attention :** sans `WHERE`, `UPDATE` et `DELETE` s'appliquent à **toutes** les lignes de la table.

Pour regarder dans la base de tes propres yeux, le logiciel libre **DB Browser for SQLite** ouvre les fichiers `.db`. Ferme Penderie avant, et travaille sur une **copie** de `penderie.db`, jamais sur l'original.

### Les migrations : faire évoluer la base sans rien perdre

La structure de la base (les tables et leurs colonnes) est créée par des **migrations** : des scripts SQL numérotés, rangés dans `src-tauri/migrations/`. Il y en a trois : `001_garde_robe.sql` (étape 2), `002_tenues.sql` (étape 4) et `003_galerie.sql` (étape 5).

La base retient le numéro de la dernière migration appliquée (dans une case spéciale de SQLite, `PRAGMA user_version`). À chaque démarrage, `src-tauri/src/db.rs` compare ce numéro au nombre de migrations connues :

```mermaid
flowchart TD
    A["Démarrage de Penderie"] --> B{"Numéro noté dans la base,<br/>comparé au nombre de migrations"}
    B -- "plus petit (0 = base neuve)" --> C["Applique les migrations manquantes,<br/>dans l'ordre, puis note le nouveau numéro"]
    B -- "égal" --> D["Rien à faire"]
    B -- "plus grand" --> E["N'y touche pas et affiche :<br/>« données créées par une version plus récente »"]
```

**Règle d'or :** on ne modifie **jamais** une migration déjà livrée. Elle a déjà été appliquée chez toi : la changer n'aurait aucun effet sur ta base, et les bases deviendraient différentes d'un ordinateur à l'autre. Pour faire évoluer la structure, on **ajoute** une migration, qui complète la base existante. C'est ce qui garantit qu'une mise à jour de Penderie **n'efface jamais tes données**. L'étape 4 l'a fait : `002_tenues.sql` crée les trois tables des tenues et ajoute une colonne à `garment_wears`, sans toucher aux vêtements déjà enregistrés. Au premier lancement de la version 0.4, ta base passe toute seule de la version 1 à la version 2 ; un test le vérifie (`une_ancienne_base_est_mise_a_jour_sans_perte`). L'étape 5 a recommencé avec `003_galerie.sql`, qui ajoute les tables de la galerie : au premier lancement de la version 0.5, ta base passe de la version 2 à la version 3, avec ses tenues et son planning intacts (test `une_base_de_l_etape_4_recoit_la_galerie`). L'étape 6 n'a pas eu besoin de migration : les statistiques se calculent avec les tables existantes. Les migrations servent aussi à l'**import** : un zip exporté par une version plus ancienne de Penderie est mis à jour de la même façon avant d'être utilisé (section 8). Tu écriras toi-même une migration à l'exercice 3 (section 14).

### Les transactions : tout ou rien

Enregistrer une fiche touche plusieurs tables : le vêtement, ses saisons, ses étiquettes. Si l'ordinateur s'éteignait au milieu, on aurait une fiche à moitié enregistrée. Pour l'éviter, ces écritures sont regroupées dans une **transaction** : SQLite garantit que **soit tout est enregistré, soit rien ne change**. Comme un virement bancaire : l'argent ne peut pas quitter un compte sans arriver sur l'autre.

```rust
// Extrait simplifié de la fonction update, dans src-tauri/src/garments.rs
let transaction = connection.unchecked_transaction()?;   // début de la transaction
transaction.execute("UPDATE garments SET name = ?1, … WHERE id = ?6", …)?;
save_seasons(&transaction, id, &clean.seasons)?;
save_tags(&transaction, id, &clean.tags)?;
transaction.commit()?;                                    // fin : tout est enregistré d'un coup
```

Le `?` en fin de ligne veut dire « en cas d'erreur, arrête-toi là et renvoie l'erreur ». Si la fonction s'arrête avant `commit()`, la transaction est **annulée** automatiquement : la base reste comme avant.

Même principe pour « Portée aujourd'hui » (`add_to_calendar` dans `src-tauri/src/outfits.rs`) : la tenue, sa place dans le planning et le jour ajouté à chaque pièce sont écrits dans **une seule** transaction. Une tenue n'est jamais notée portée sans que les compteurs suivent.

### Les requêtes paramétrées : ne jamais mélanger données et ordres

Dans la requête ci-dessus, `?1` et `?6` sont des **cases à remplir** : SQLite y place lui-même les valeurs (le nom, le numéro du vêtement). On ne colle **jamais** un texte tapé par l'utilisateur au milieu d'une phrase SQL. Sinon, un nom de vêtement bizarre comme `x'; DELETE FROM garments; --` pourrait être compris comme un ordre ! C'est une attaque classique, l'**injection SQL**. Avec les cases à remplir, ce texte reste un simple nom.

### Rust vérifie tout ce qu'il reçoit

Avant d'écrire dans la base, Rust contrôle chaque fiche (fonction `validate` dans `garments.rs`) : nom obligatoire (80 caractères au plus), catégorie existante, code couleur valide, saisons connues, étiquettes de 30 caractères au plus et 20 au maximum par vêtement. Il nettoie aussi : espaces en trop, étiquettes en double (« Coton » et « coton » comptent pour une). En cas de problème, il renvoie une phrase claire, affichée en haut du formulaire. Le formulaire fait déjà quelques vérifications, mais c'est **Rust qui a le dernier mot** : c'est lui qui garde la porte de la base.

### La recherche

La barre de recherche passe aussi par Rust (fonction `keep_matching` dans `garments.rs`). Pour chaque vêtement, Rust assemble un texte avec son nom, sa marque, sa couleur, sa catégorie (au singulier et au pluriel), ses saisons et ses étiquettes. Il le simplifie (minuscules, sans accents : « Été » devient « ete », grâce à `text.rs`), fait de même avec ce que tu as tapé, puis compare. Avec plusieurs mots (« pull hiver »), un vêtement doit les contenir **tous**.

### Les vêtements d'exemple

Au **tout premier lancement**, si la garde-robe est vide, Penderie ajoute **13 vêtements d'exemple**, avec un historique « porté » inventé, pour que l'écran ne soit pas vide (`src-tauri/src/samples.rs`). Il y en avait 11 à l'étape 2 ; l'étape 4 a ajouté un manteau en laine et un pantalon en velours, pour que « Surprends-moi » ait du choix en hiver. Une garde-robe qui a déjà ses exemples ne reçoit pas ces deux-là : ils arrivent avec « Charger des exemples », sur une garde-robe vide. Ils sont marqués `is_sample = 1` dans la base :

- le bouton **« Retirer les exemples »** supprime ces fiches et leurs images, **sans toucher** à tes vrais vêtements ;
- une fois retirés, ils ne reviennent pas tout seuls (la base retient qu'ils ont déjà été proposés) ;
- quand la garde-robe est vide, le bouton **« Charger des exemples »** les remet.

Leurs images ont été dessinées pour le projet (fichiers `src-tauri/samples/sources/*.svg`), puis converties en PNG : aucune ne vient d'internet. Elles sont rangées **dans l'exécutable**, et copiées dans `data/photos/` (noms commençant par `exemple-`) quand les exemples sont chargés. À l'étape 5, elles ont été **recadrées** au plus près du vêtement, pour bien remplir la mise à plat de la galerie : celles déjà copiées par une version précédente sont remplacées une seule fois (jamais tes propres photos).

Depuis l'étape 5, les exemples comprennent aussi **4 looks** et **1 moodboard** dans la galerie (section 7). Eux aussi sont marqués `is_sample = 1`, et partent avec « Retirer les exemples ».

### Les réglages

Au départ, Penderie suit le thème clair ou sombre de ton système. Dès que tu cliques sur le bouton soleil / lune (en haut du menu), ton choix est enregistré dans la table `settings` et conservé d'un lancement à l'autre.

Depuis l'étape 6, deux autres réglages y sont rangés : la sauvegarde automatique activée ou non (`backup_enabled` : `on` ou `off`) et le nombre de sauvegardes automatiques gardées (`backup_keep` : 3, 5, 10 ou 20). Rust refuse toute autre clé et toute autre valeur (liste `ALLOWED` dans `src-tauri/src/settings.rs`). Ces trois réglages sont **propres à l'ordinateur** : importer les données d'une autre personne ne change ni ton thème, ni tes réglages de sauvegarde (section 8).

---

## 5. Le détourage

Numériser un vêtement, c'est passer d'une photo prise n'importe où à une fiche propre, avec le vêtement seul sur un fond transparent. Le plus difficile est de **retirer le fond** : c'est le **détourage**. Penderie le fait avec un petit **modèle d'intelligence artificielle**, qui tourne sur ton ordinateur, sans internet.

### Le trajet d'une photo

```mermaid
sequenceDiagram
    actor Toi
    participant UI as Interface (ScanScreen.svelte)
    participant Rust as Cœur Rust (dossier scan/)
    participant Disque as Dossier data/
    Toi->>UI: choisis, déposes ou prends une photo
    UI->>Rust: scan_photo (les octets bruts de la photo)
    Note over Rust: photo.rs : vérifie le format,<br/>redresse, réduit à 1280 pixels
    Note over Rust: cutout.rs : le modèle calcule le masque,<br/>puis on le nettoie
    Note over Rust: color.rs : mesure la couleur dominante
    Rust-->>UI: n° de brouillon, couleurs proposées
    UI->>Rust: scan_pixels (n° de brouillon)
    Rust-->>UI: la photo et son masque
    UI-->>Toi: le vêtement sur un damier
    opt Retouche
        Toi->>UI: gomme, pinceau
        UI->>Rust: scan_set_mask (le masque retouché)
        Rust-->>UI: les couleurs recalculées
    end
    Toi->>UI: remplis la fiche, clique « Enregistrer »
    UI->>Rust: scan_save (n° de brouillon + fiche)
    Note over Rust: recadre, réduit à 1024 pixels,<br/>fabrique un PNG transparent
    Rust->>Disque: photos/pull-col-roule-20261214-153012.png
    Rust->>Disque: la fiche, dans penderie.db
    Rust-->>UI: le vêtement créé
```

1. La photo arrive par l'un des trois chemins de l'étape « Photo » : la **webcam**, le **glisser-déposer** ou le bouton **« Choisir des photos »** (plusieurs à la fois si tu veux : elles sont traitées l'une après l'autre).
2. L'interface envoie les octets de la photo à Rust (commande `scan_photo`). Ces octets voyagent tels quels, sans être traduits en JSON (ce serait quatre fois plus gros) : c'est le **pont binaire** de Tauri.
3. Rust lit la photo, la détoure et mesure sa couleur (détails plus bas). Il garde le résultat **en mémoire** sous forme de **brouillon** numéroté et renvoie ce numéro à l'interface.
4. L'interface redemande la photo et son masque (`scan_pixels`) pour les afficher sur un **damier** : les cases grises et blanches montrent les parties transparentes.
5. Si tu retouches le contour, le nouveau masque repart vers Rust (`scan_set_mask`), qui recalcule la couleur.
6. Quand tu cliques sur « Enregistrer », Rust fabrique l'image finale, l'écrit dans `data/photos/` et crée la fiche dans la base (`scan_save`).

**Rien n'est écrit sur le disque avant « Enregistrer ».** Si tu cliques sur « Reprendre » ou quittes l'écran, le brouillon est oublié. Penderie en garde trois au plus en mémoire, pour ne pas la remplir si quelque chose se passe mal.

### Qu'est-ce qu'un modèle d'IA ?

Un programme classique suit des **règles écrites à la main** : « si la recherche contient *hiver*, garde le vêtement ». Pour reconnaître un vêtement sur une photo, impossible d'écrire ces règles : un pull noir sur un parquet sombre, un t-shirt blanc sur un drap blanc, une ombre, un pli…

Un **modèle d'IA** est une très grande formule mathématique, avec énormément de « boutons de réglage » : ses **poids** (on dit aussi **paramètres**). Au départ, ils sont réglés au hasard et la formule répond n'importe quoi. Puis on l'**entraîne** : on lui montre des milliers de photos avec la bonne réponse, et un programme tourne un peu chaque bouton pour que ses réponses se rapprochent des bonnes. Après des milliers de passages, le modèle a acquis le « coup d'œil », un peu comme un apprenti qui a regardé un professionnel détourer 10 000 photos : il ne connaît aucune règle, mais il sait faire. On fige alors les poids et on les enregistre dans un fichier : c'est ce fichier qu'on appelle « le modèle ».

Le modèle de Penderie s'appelle **u2netp** (la version « petite » de U²-Net) :

| | |
|---|---|
| Auteurs | Xuebin Qin et son équipe (université de l'Alberta, Canada), 2020 |
| Poids | 1,1 million de nombres (1 125 485 exactement) |
| Fichier | `src-tauri/models/u2netp.onnx`, 4,6 Mo |
| Entraînement | 10 553 photos variées (la collection « DUTS-TR ») sur lesquelles une personne a colorié à la main l'objet principal |
| Ce qu'il reçoit | la photo réduite à 320 × 320 pixels, soit 307 200 nombres (3 couleurs × 320 × 320) |
| Ce qu'il renvoie | 102 400 notes entre 0 et 1, une par pixel : « ce pixel fait-il partie de l'objet principal ? » |

Ces notes forment le **masque** : une image en niveaux de gris, blanche là où est le vêtement, noire là où est le fond. Appliquer le masque à la photo, c'est rendre transparent tout ce qui est noir.

Point important : u2netp n'a jamais appris ce qu'est un vêtement. Il a appris à trouver **l'objet qui attire l'œil** dans une photo (les chercheurs parlent de « détection d'objet saillant »). C'est pour cela que l'écran « Photo » donne ces conseils : **un seul vêtement, à plat ou sur un cintre, sur un fond uni qui contraste**. Plus le vêtement « saute aux yeux », meilleur est le détourage.

### ONNX : le format du fichier

Les chercheurs créent et entraînent leurs modèles avec des outils comme **PyTorch** (en Python). Pour qu'un modèle soit utilisable ailleurs, on l'enregistre au format **ONNX** (*Open Neural Network Exchange*) : un format standard, un peu comme le PDF pour les documents. On l'écrit avec un outil, on le lit avec un autre.

Le fichier `u2netp.onnx` contient deux choses :

- **la recette** : la liste des calculs à faire, dans l'ordre (119 « convolutions », qui comparent chaque petit carré de l'image à des motifs appris, et quelques dizaines d'autres opérations : agrandir, additionner, assembler…) ;
- **les ingrédients** : les 1,1 million de poids, stockés comme des nombres à virgule de 4 octets chacun (1,1 million × 4 octets ≈ 4,5 Mo : c'est presque toute la taille du fichier).

### L'inférence locale

**Faire tourner** un modèle déjà entraîné pour obtenir une réponse s'appelle l'**inférence** (le contraire de l'entraînement, qui le fabrique). Beaucoup d'applications font l'inférence **sur un serveur** : elles envoient ta photo sur internet, un ordinateur puissant la détoure et renvoie le résultat. Penderie la fait **en local**, c'est-à-dire sur ton processeur :

- le fichier du modèle est **intégré à l'exécutable** au moment de la compilation (`include_bytes!` dans `src-tauri/src/scan/cutout.rs`) : rien à télécharger, rien à installer à côté ;
- le calcul est fait par **tract**, une bibliothèque écrite en Rust qui sait lire les fichiers ONNX et exécuter leur recette ;
- la photo ne quitte jamais la mémoire de ton ordinateur.

Il existait une autre possibilité : **ONNX Runtime**, le moteur de Microsoft. Il est plus rapide sur les gros modèles, mais c'est une bibliothèque à part (un fichier `.dll` sous Windows, `.dylib` sur Mac) qu'il aurait fallu livrer à côté de l'application, en deux versions pour le Mac (Intel et Apple Silicon) ; et sa bibliothèque Rust la télécharge par défaut pendant la compilation. tract, lui, est compilé **dans** l'exécutable de Penderie comme le reste du code. Avec un modèle aussi petit que u2netp, la différence de vitesse ne se sent pas.

### Pourquoi c'est un calcul lourd

Pour **une seule photo**, u2netp fait environ **20 milliards de multiplications** (19,8 milliards : je les ai comptées couche par couche). C'est énorme, même pour un ordinateur. Trois choses permettent d'y arriver en une demi-seconde :

- le processeur sait faire **8 ou 16 multiplications d'un coup** avec des instructions spéciales (on parle de **SIMD**), que tract utilise ;
- tract répartit le travail sur **plusieurs cœurs** du processeur (jusqu'à 8) ;
- le modèle ne regarde qu'une **petite version** de la photo (320 × 320 pixels) ; le masque est ensuite agrandi à la taille réelle.

Ce que coûte le détourage, en résumé :

| | u2netp (choisi) | IS-Net (l'autre candidat) |
|---|---|---|
| Poids | 1,1 million | 44 millions |
| Taille du fichier | 4,6 Mo | 179 Mo |
| Image regardée par le modèle | 320 × 320 pixels | 1 024 × 1 024 pixels |
| Multiplications par photo | ~20 milliards | ~160 milliards |
| Temps mesuré par photo (4 cœurs) | ~0,6 seconde | ~2,9 secondes |

Le calcul lourd se paie aussi ailleurs :

- **La première photo** prend un peu plus de temps : Penderie prépare le modèle (lecture et optimisation pour ton processeur), puis le garde en mémoire pour les suivantes.
- **La compilation** : tract est une grosse bibliothèque. La toute première compilation de Penderie prend une dizaine de minutes (ensuite, seules les parties modifiées sont recompilées).
- **Le mode développement** : sans optimisation, ces calculs seraient des dizaines de fois plus lents. C'est pourquoi `Cargo.toml` demande d'optimiser les bibliothèques même en mode développement (section 10).

### Le nettoyage du masque

La réponse brute du modèle est un peu floue au bord du vêtement, et contient parfois de petites taches : une ombre, un reflet, un objet oublié dans un coin. La fonction `clean_up` (dans `cutout.rs`) la corrige en trois temps :

1. **Étirer les notes** : la plus basse devient 0, la plus haute 1.
2. **Trancher net, mais pas trop** : sous 0,25, c'est du fond ; au-dessus de 0,75, c'est le vêtement ; entre les deux, une **courbe en S** fait une transition douce. Le contour est net sans faire d'escaliers.
3. **Effacer les îlots** : on regroupe les pixels du masque qui se touchent, et on efface les groupes **10 fois plus petits** que le plus grand. On garde ainsi les deux chaussures d'une paire, mais pas une tache sur le parquet.

Enfin, le masque de 320 × 320 est agrandi à la taille de la photo, en douceur pour ne pas créer d'escaliers.

**Cas particulier :** si tu importes une image **déjà détourée** (un PNG avec un fond transparent, trouvé sur le site d'une marque par exemple), Penderie garde sa transparence telle quelle et ne fait pas tourner le modèle.

### La couleur dominante

Pourquoi ne pas simplement faire la **moyenne** de tous les pixels du vêtement ? Parce qu'un jean bleu avec ses coutures claires, ses plis et ses ombres donnerait un gris-bleu terne qui ne correspond à rien. La méthode de `src-tauri/src/scan/color.rs`, sans IA :

1. **Garder les pixels sûrs** : seulement ceux où le masque est presque blanc (au moins 230 sur 255), pour ne pas mesurer le bord ni le fond. Au plus 20 000, pris régulièrement dans l'image.
2. **Les traduire en Lab** : un espace de couleurs construit pour ressembler à la vision humaine. `L` est la clarté (0 noir, 100 blanc), `a` va du vert au rouge, `b` du bleu au jaune. Deux couleurs proches en Lab **paraissent** proches à l'œil, ce qui n'est pas vrai avec le rouge-vert-bleu des écrans.
3. **Faire 5 groupes de couleurs voisines** avec la méthode des **k-moyennes** : on place 5 « centres », on range chaque pixel dans le groupe du centre le plus proche, on déplace chaque centre au milieu de son groupe, et on recommence jusqu'à ce que plus rien ne bouge (20 tours au plus). On obtient par exemple : « bleu jean », « bleu jean à l'ombre », « couture claire », « étiquette »…
4. **Voter** : chaque groupe vote pour la couleur de la palette la plus proche, avec autant de voix que de pixels. La distance utilisée (une formule appelée ΔE, « delta E », dans sa version prévue pour les textiles) tolère les écarts de clarté : une ombre sur un pull rouge vote quand même « Rouge ».
5. **Proposer** : la couleur gagnante, plus les **deux couleurs de la palette les plus proches** de la couleur réellement mesurée, au cas où la première ne conviendrait pas.

Le calcul ne fait appel à aucun hasard : la même photo donne toujours la même réponse.

### La retouche du contour

Le masque est une image en niveaux de gris de la taille de la photo, à **un octet par pixel** : 0 = transparent, 255 = opaque. Dans l'éditeur (`src/screens/scan/MaskEditor.svelte`) :

- la **gomme** peint du noir dans le masque (elle efface), le **pinceau** peint du blanc (il fait réapparaître) ;
- les parties retirées restent visibles en transparence, teintées de rouge, pour savoir où repasser le pinceau ;
- **Annuler** (ou Ctrl+Z, ⌘Z sur Mac) revient en arrière, jusqu'à 15 gestes ; « Détourage automatique » reprend le masque du modèle ; « Tout garder » rend toute la photo opaque.

Le dessin se fait dans un **canvas**, une zone de la page où le code peut dessiner pixel par pixel. À la validation, le masque retouché repart vers Rust, qui recalcule la couleur.

### Ce qui est enregistré

Au clic sur « Enregistrer » (fonction `save` de `src-tauri/src/scan/mod.rs`) :

1. **Recadrage** autour du vêtement, avec une petite marge (3 % de la taille de l'image).
2. **Nettoyage du contour** (fonction `clean_edge_colors` de `cutout.rs`) : les pixels du bord, à moitié transparents, mélangent la couleur du vêtement et celle du fond. Une veste sombre posée sur un drap rouge garderait un fin liseré rouge. Chacun de ces pixels prend donc la couleur du pixel du vêtement le plus proche. Seule l'image enregistrée est concernée : la photo d'origine reste intacte tant que tu retouches.
3. **Réduction** à 1 024 pixels au plus sur le grand côté : assez pour l'écran, et le dossier `data/` reste léger (100 à 500 Ko par vêtement environ).
4. **PNG transparent** : le format PNG garde la transparence (le JPEG ne sait pas le faire).
5. **Nom du fichier** : le nom du vêtement simplifié, plus la date et l'heure, par exemple `pull-col-roule-20261214-153012.png`. Un fichier existant n'est **jamais écrasé** : s'il y a déjà ce nom, Penderie ajoute `-2`, `-3`…
6. **La fiche** est créée dans la base, avec le nom du fichier. Si cette étape échoue, le fichier photo est supprimé : pas de photo orpheline dans le dossier.

### Les photos acceptées et les garde-fous

La lecture de la photo (`src-tauri/src/scan/photo.rs`) vérifie tout avant de travailler, avec un message clair à chaque problème :

- **Formats lus** : JPEG, PNG et WebP. Le **HEIC** des iPhone n'est pas lu : sa compression (HEVC) est couverte par des brevets, et la lire demanderait d'ajouter une grosse bibliothèque externe, écrite en C, à livrer à côté de l'application. Pour que l'iPhone enregistre en JPEG : Réglages, Appareil photo, Formats, « Le plus compatible ». Même chose pour l'**AVIF**, plus rare.
- **Taille** : 50 Mo au plus, 20 000 pixels de côté au plus, 64 pixels au moins. La limite en pixels protège contre les images piégées : un petit fichier peut se « décompresser » en plusieurs gigaoctets en mémoire.
- **Sens de la photo** : un téléphone enregistre souvent la photo couchée, avec une petite note « à tourner de 90° » (les données **EXIF**). Penderie lit cette note et remet la photo à l'endroit.
- **Taille de travail** : la photo est réduite à 1 280 pixels au plus dès la lecture. Le modèle n'en regarde que 320 et l'image enregistrée en fait 1 024 : inutile de garder les 12 millions de pixels d'un appareil photo.

### La webcam

La webcam passe par une fonction standard des navigateurs, `getUserMedia`, à l'intérieur de la WebView. Trois autorisations s'enchaînent :

1. **La WebView demande à Penderie.** Le code Rust (`on_permission_request` dans `src-tauri/src/lib.rs`) n'accepte **que la caméra** et refuse tout le reste : micro, localisation, notifications…
2. **Le système peut demander à toi.** Sous Windows, si la caméra est bloquée : Paramètres, Confidentialité et sécurité, Caméra, « Autoriser les applications de bureau à accéder à votre caméra ». Sur Mac, une fenêtre le demande la première fois (réglage dans Réglages Système, Confidentialité et sécurité, Caméra).
3. **Tu déclenches la photo** : l'image de la vidéo est copiée, compressée en JPEG **en mémoire**, et suit le même chemin qu'un fichier. Rien n'est enregistré, et la caméra s'éteint dès que tu quittes l'écran (son voyant aussi).

### Le choix du modèle et sa licence

J'ai comparé les deux candidats sur 36 photos de vêtements (la planche de comparaison t'a été montrée pendant l'étape 3). Sur des vêtements photographiés sur un fond uni, u2netp fait presque aussi bien qu'IS-Net, pour un fichier **39 fois plus petit** et un calcul **5 fois plus rapide**. IS-Net reste meilleur pour les détails fins (lacets, franges) et les fonds chargés : c'est la piste à suivre si un jour le détourage ne suffit plus.

| Modèle | Licence vérifiée | Taille | Remarque |
|---|---|---|---|
| **U²-Net « petit » (u2netp)**, choisi | Apache 2.0 : usage et redistribution gratuits, y compris commerciaux | 4,6 Mo | Léger et rapide, bon résultat sur fond uni |
| IS-Net (usage général) | Apache 2.0 | 179 Mo | Contours plus précis, mais zip bien plus lourd et calcul 5 fois plus lent |
| BiRefNet | MIT (libre) | plusieurs centaines de Mo | Excellent mais trop lourd pour nous |
| RMBG 1.4 / 2.0 (BRIA) | **Non commercial** | 40 à 900 Mo | Écarté (voir ci-dessous) |

**Ce qu'exige la licence Apache 2.0** : joindre le texte de la licence, garder le nom des auteurs et signaler les modifications éventuelles. C'est fait dans `src-tauri/models/` : `LICENCE-u2netp-Apache-2.0.txt` (le texte), et `LISEZMOI.md` (auteurs, source, empreinte du fichier, aucune modification). Le fichier `.onnx` lui-même a été converti depuis PyTorch par le projet libre **rembg** (licence MIT), qui le publie tel quel.

**Que veut dire « non commercial » ?** Le modèle est gratuit **seulement** pour un usage sans but lucratif. Concrètement : interdit de vendre l'application ou de s'en servir dans une activité payante (et une zone grise apparaît vite, par exemple pour détourer des photos de vêtements qu'on revend en ligne). Il faut aussi garder la mention de l'auteur, et certains de ces modèles exigent d'accepter des conditions avant de les télécharger, ce qui complique leur redistribution dans un zip. Les licences **Apache 2.0** et **MIT** n'ont aucune de ces contraintes : il suffit de joindre le texte de la licence.

### Les limites à connaître

- **Fond chargé, ou de la même couleur que le vêtement** : le détourage peut mordre sur le vêtement ou garder un bout de fond. Le pinceau et la gomme sont là pour ça.
- **Vêtement porté ou sur un cintre** : le modèle cherche « l'objet principal » et peut garder le cintre ou la personne. Un coup de gomme suffit en général.
- **Ombre forte** : une ombre bien nette, collée au vêtement, est parfois gardée avec lui. Sur une photo de test, des chaussures posées en plein soleil sur une table verte ont gardé un morceau de leur ombre, vert foncé. Un coup de gomme l'efface ; une lumière douce (près d'une fenêtre, sans soleil direct) l'évite.
- **Blanc à l'ombre** : un vêtement blanc mal éclairé est parfois lu « Gris clair ». Le blanc figure alors souvent parmi les deux alternatives.
- **Lumière d'ampoule** : un éclairage jaune ou orangé change vraiment les couleurs **enregistrées par l'appareil**. Sur une photo de test, un t-shirt gris photographié le soir avait des pixels brun-rosé : Penderie a proposé « Marron ». La lumière du jour évite ce piège ; sinon, « Autres couleurs… » permet de choisir.
- **Motifs** (rayures, carreaux, imprimés) : Penderie propose la couleur qui occupe le plus de place.
- **HEIC et AVIF** : non lus (voir plus haut).

---

## 6. Les tenues et le planning

Une **tenue**, c'est un ensemble de vêtements portés ensemble. L'écran **Tenues** sert à la composer, à se laisser surprendre, à la prévoir dans la semaine et à noter celle que tu portes. L'écran **Planning** montre le mois : les tenues portées et les tenues prévues.

### L'écran Tenues en un coup d'œil

| Zone | Ce qu'elle fait |
|---|---|
| **Les 4 emplacements** : Veste, Haut, Bas, Chaussures | Un vêtement par emplacement. « Changer » (ou « Choisir ») ouvre la liste des vêtements de cette catégorie, ceux de la saison ou tous ; la croix retire le vêtement de la tenue |
| **Les accessoires** | Facultatifs, jusqu'à 4 (écharpe, sac…) |
| **Le cadenas** de chaque emplacement | « Garder » : « Surprends-moi » n'y touchera pas |
| **Les saisons** (Printemps, Été, Automne, Hiver) | La saison pour laquelle on s'habille. Le petit point marque la saison actuelle, choisie au départ |
| **« Surprends-moi »** | Tire une tenue au hasard, cohérente avec la saison |
| **« Portée aujourd'hui »** | Note la tenue dans le planning d'aujourd'hui et ajoute un « porté » au compteur de chaque pièce |
| **« Planifier »** (à droite) | La semaine, du lundi au vendredi (« Week-end » ajoute samedi et dimanche, les flèches changent de semaine). « Planifier » prévoit la tenue affichée pour ce jour ; « Ajoutée » veut dire qu'elle y est déjà |
| **Suggestions** | 3 tenues construites autour des pièces que tu n'as pas portées depuis longtemps. « Utiliser » les place dans les emplacements |
| **« Ajouter à la galerie »** | Enregistre la tenue comme **look**, avec un nom, des occasions et un cœur (section 7). Si elle y est déjà, le bouton devient « Voir dans la galerie » |

Trois raccourcis mènent aussi à cet écran : **« Créer une tenue avec »**, dans le panneau d'un vêtement de la garde-robe (le vêtement est placé et gardé, le reste est tiré au hasard), **« Composer une tenue pour ce jour »**, dans le Planning (le jour choisi est mis en avant dans « Planifier »), et **« Ouvrir dans Tenues »**, dans le panneau d'un look de la galerie (ses pièces sont placées dans les emplacements).

La tenue en cours est gardée en mémoire (`src/lib/composer.svelte.ts`) tant que l'application reste ouverte : tu peux aller voir la garde-robe et revenir sans la perdre.

### Une tenue, trois tables

La migration `src-tauri/migrations/002_tenues.sql` ajoute trois tables, et une colonne à `garment_wears` :

```mermaid
erDiagram
    outfits ||--|{ outfit_items : "se compose de"
    garments ||--o{ outfit_items : "fait partie de"
    outfits ||--o{ outfit_days : "placée sur"
    garments ||--o{ garment_wears : "a été porté"

    outfits {
        INTEGER id PK
        TEXT created_at "date de création"
    }
    outfit_items {
        INTEGER outfit_id FK
        INTEGER garment_id FK
        TEXT slot "ex. top, shoes, accessory"
    }
    outfit_days {
        INTEGER id PK
        TEXT day "ex. 2026-12-16"
        INTEGER outfit_id FK
        INTEGER worn "1 = portée, 0 = prévue"
    }
    garment_wears {
        INTEGER garment_id FK
        TEXT worn_on "ex. 2026-12-15"
        INTEGER from_outfit "1 = noté par une tenue"
    }
```

- `outfits` : une ligne par tenue. Elle est presque vide : une tenue, c'est surtout la liste de ses pièces.
- `outfit_items` : les pièces de chaque tenue, avec leur **emplacement** (`slot`), qui reprend les codes des catégories (`top`, `bottom`…).
- `outfit_days` : le planning. Une ligne = une tenue placée sur un jour, **prévue** (`worn = 0`) ou **portée** (`worn = 1`).

Quelques règles sont écrites **dans la base elle-même**, en plus des vérifications de Rust :

- **Un seul vêtement par emplacement principal**, mais plusieurs accessoires. C'est un **index unique partiel** :

  ```sql
  CREATE UNIQUE INDEX idx_outfit_items_one_per_slot
      ON outfit_items (outfit_id, slot) WHERE slot <> 'accessory';
  ```

  « Unique » : pas deux lignes avec la même tenue et le même emplacement. « Partiel » : la règle ne s'applique qu'aux lignes du `WHERE`, celles qui ne sont pas des accessoires.
- **Une même tenue figure une seule fois par jour** (`UNIQUE (day, outfit_id)`), mais un jour peut avoir plusieurs tenues : une pour le travail, une pour le sport.
- **Supprimer un vêtement le retire de ses tenues** (`ON DELETE CASCADE`, section 4).

### Une même combinaison n'est enregistrée qu'une fois

Quand tu prévois ou portes une tenue, Rust (fonction `find_or_create` dans `src-tauri/src/outfits.rs`) cherche d'abord si **exactement les mêmes vêtements** forment déjà une tenue. Si oui, il la réutilise ; sinon, il la crée. Pour comparer, il range les numéros des vêtements dans l'ordre : « pull, jean, bottines » et « bottines, pull, jean » sont la même tenue.

Pourquoi ? Pour qu'un look porté trois fois soit **une** tenue avec trois jours, et pas trois tenues identiques. La galerie (section 7) affiche ainsi « Porté 3 fois ».

Prévoir puis porter suit la même idée : si la tenue était prévue aujourd'hui, « Portée aujourd'hui » fait passer cette ligne du planning à « portée », au lieu d'en ajouter une deuxième.

### Prévue, portée : les règles du planning

| Action | Où | Règle |
|---|---|---|
| **Prévoir** une tenue | « Planifier », écran Tenues | Aujourd'hui ou plus tard, jamais dans le passé |
| **Noter portée** | « Portée aujourd'hui » (écran Tenues), « Marquer portée » (Planning) | Aujourd'hui ou un jour passé, jamais dans le futur : on ne peut pas avoir déjà porté la tenue de demain |
| **Annuler « portée »** | Planning | La tenue redevient prévue ; les compteurs sont corrigés |
| **Retirer** | Planning | La tenue quitte ce jour. Si elle avait été portée, Penderie demande confirmation, car les compteurs changent |

« Aujourd'hui », c'est la date de ton ordinateur. Rust la demande à SQLite (`date('now', 'localtime')`, dans `src-tauri/src/dates.rs`) : pas besoin d'une bibliothèque de dates en plus. Les jours s'écrivent `AAAA-MM-JJ`, comme partout dans Penderie : deux dates se comparent donc comme deux textes (« 2026-12-15 » vient avant « 2026-12-16 »).

### Les compteurs « porté »

Rappel de la section 4 : le nombre de fois où un vêtement a été porté n'est écrit nulle part ; Rust compte les lignes de la table `garment_wears`. Noter une tenue portée **ajoute le jour** à chacune de ses pièces ; annuler **le retire**. Trois cas demandent de la prudence :

1. **Un vêtement dans deux tenues le même jour** (le même jean le matin et le soir) : il n'est compté qu'une fois, car la table refuse deux fois le même jour pour un vêtement (`UNIQUE (garment_id, worn_on)`), et Rust écrit `INSERT OR IGNORE` : « ajoute, sauf si c'est déjà là ». Si tu annules l'une des deux tenues, le jean garde ce jour : il a quand même été porté avec l'autre.
2. **Un jour noté sans tenue** (l'historique inventé des exemples) : il est marqué `from_outfit = 0`. Annuler une tenue ne retire que les jours marqués `from_outfit = 1`, ceux qu'une tenue a ajoutés : un jour noté autrement n'est jamais effacé par erreur.
3. **Le message dit combien de compteurs ont vraiment changé** : « Tenue notée comme portée aujourd'hui : 4 compteurs mis à jour. » Avec 5 pièces, dont une déjà notée portée ce jour-là, c'est bien 4.

Le tout se fait dans **une transaction** (section 4) : la tenue, sa place dans le planning et les compteurs changent ensemble, ou pas du tout.

### Ce qui se passe quand tu cliques « Portée aujourd'hui »

```mermaid
sequenceDiagram
    actor Toi
    participant UI as Interface (OutfitsScreen.svelte)
    participant Rust as Cœur Rust (commands.rs, outfits.rs)
    participant DB as Base SQLite
    Toi->>UI: clique « Portée aujourd'hui »
    UI->>Rust: invoke("add_to_calendar", { garmentIds, day, worn: true })
    Rust->>DB: quelle est la date du jour ?
    Note over Rust: vérifie : vraie date, pas dans le futur,<br/>vêtements existants, un seul par emplacement
    Rust->>DB: début de la transaction
    Rust->>DB: retrouve la tenue (ou la crée)
    Rust->>DB: la place sur aujourd'hui, « portée »
    Rust->>DB: ajoute le jour à chaque pièce
    Rust->>DB: fin de la transaction : tout est enregistré d'un coup
    Rust-->>UI: la tenue du jour + « 4 compteurs mis à jour »
    UI-->>Toi: affiche le message, puis relit la garde-robe,<br/>les suggestions et la semaine
```

### La saison

Sans météo (elle viendrait d'internet), Penderie se fie à la **saison**. Au départ, c'est celle du mois en cours, par mois entiers, pour l'hémisphère nord : décembre à février = hiver, mars à mai = printemps, juin à août = été, septembre à novembre = automne (fonction `seasonOfDay` dans `src/lib/composer.svelte.ts`). Tu peux en choisir une autre avec les boutons au-dessus des emplacements.

Un vêtement va avec une saison si elle est cochée sur sa fiche. **Un vêtement sans saison va avec toutes** : sans information, on ne l'écarte pas. Un vêtement hors saison reste permis (c'est toi qui décides), mais son emplacement affiche « Hors saison ».

Avec « Créer une tenue avec », si le vêtement ne se porte pas en cette saison, Penderie passe à **la saison de ce vêtement la plus proche** dans l'année, et l'explique : « Saison passée à « Printemps » : « T-shirt blanc » ne se porte pas en hiver. »

### « Surprends-moi » : une tenue au hasard

La fonction `surprise` (dans `src-tauri/src/suggestions.rs`) suit quatre règles :

1. Pour chaque emplacement **non gardé**, elle prend un vêtement **au hasard** parmi ceux de la bonne catégorie qui se portent en cette saison. S'il n'y en a aucun, l'emplacement reste vide : pas de manteau en été si tu n'as que des manteaux d'hiver.
2. Les emplacements **gardés** (cadenas fermé) conservent leur vêtement, même hors saison : c'est ton choix.
3. Les **accessoires** : une chance sur deux d'en avoir un.
4. Si le tirage redonne **exactement la tenue affichée**, elle recommence, jusqu'à 20 fois. Si la même tenue revient quand même, c'est qu'il n'en existe pas d'autre, et Penderie te le dit.

### Le hasard d'un ordinateur

Un ordinateur ne sait pas vraiment tirer au hasard : il **calcule**. Un générateur **pseudo-aléatoire** part d'un nombre, la **graine**, et en tire une suite de nombres qui ont l'air pris au hasard. Celui de Penderie (`src-tauri/src/random.rs`) s'appelle **SplitMix64**. Son cœur tient en quelques lignes : à chaque tirage, il ajoute un grand nombre fixe à son état, puis « mélange » les bits par des multiplications et des décalages. Deux petites fonctions s'en servent : `below(n)`, un nombre entier de 0 à n − 1 (pour choisir un vêtement dans une liste), et `coin_flip()`, pile ou face.

- **Dans l'application**, la graine vient de l'horloge (l'heure, en milliardièmes de seconde) : elle change à chaque clic, donc le tirage aussi.
- **Dans les tests**, la graine est choisie : même graine, même suite de nombres, donc le même « hasard » à chaque lancement. Un test peut ainsi essayer 200 graines et vérifier qu'**aucune** ne glisse un pull d'hiver dans une tenue d'été.

Pourquoi l'écrire nous-mêmes plutôt que prendre une bibliothèque ? Une quinzaine de lignes suffisent pour choisir un pull, et chaque bibliothèque en moins, c'est du code venu d'ailleurs en moins dans l'application. Ce générateur ne conviendrait pas pour des secrets (des mots de passe) ; Penderie n'en a pas.

### Les suggestions : ressortir les pièces délaissées

La fonction `suggest` (même fichier) propose 3 tenues, chacune construite autour d'une pièce **délaissée** :

1. Elle garde les vêtements de la saison et les trie du plus délaissé au moins délaissé : d'abord les **jamais portés**, puis ceux portés **il y a le plus longtemps** ; à égalité, le moins souvent porté passe devant.
2. Elle prend la pièce la plus délaissée (par exemple l'écharpe moutarde, jamais portée) et complète la tenue avec, pour chaque autre emplacement, la pièce la plus délaissée **pas encore proposée** : les suggestions varient ainsi d'une carte à l'autre.
3. Une suggestion contient toujours **un haut et un bas** ; sinon, elle est écartée. Les accessoires n'y figurent que lorsqu'ils sont la pièce mise en avant.
4. Elle recommence avec la pièce délaissée suivante, jusqu'à 3 suggestions.

Chaque carte nomme sa pièce mise en avant, sous le titre « À ressortir » : par exemple « Écharpe moutarde », avec « Jamais porté » en dessous. Après « Portée aujourd'hui », les suggestions sont recalculées : les pièces que tu viens de porter passent en fin de liste. Si une suggestion est déjà la tenue affichée, son bouton indique « Affichée ».

### Le rangement des tenues

Quand un vêtement est supprimé, ses tenues perdent une pièce. La fonction `tidy` (« ranger », dans `outfits.rs`) remet de l'ordre, dans la même transaction que la suppression :

- une tenue qui n'a plus aucune pièce est supprimée ;
- deux tenues devenues **identiques** (le vêtement supprimé était leur seule différence) sont **fusionnées** : leurs jours sont regroupés sur la plus ancienne, et un jour où l'une était portée et l'autre prévue reste « portée ». Si c'étaient des looks de la galerie, les looks sont fusionnés aussi (section 7) ;
- une tenue qui ne figure plus dans aucun jour du planning, **et qui n'est pas un look de la galerie**, est supprimée.

Depuis l'étape 5, une tenue enregistrée dans la galerie est donc gardée, même si elle n'est dans aucun jour : c'est une « idée » que tu n'as pas encore portée.

### L'écran Planning

Le calendrier du mois (du lundi au dimanche) montre, dans chaque case, les pièces de la première tenue du jour : **cadre plein** pour une tenue portée, **pointillés** pour une tenue prévue, et « +1 » s'il y en a une autre. En haut, le bilan du mois, par exemple « 1 tenue portée · 3 prévues ». Clique sur un jour pour voir ses tenues à droite, avec leurs boutons : « Marquer portée » ou « Annuler « portée » » (pour aujourd'hui et les jours passés), « Ouvrir dans Tenues » (pour la reprendre ou la modifier), « Retirer », et « Composer une tenue pour ce jour ».

Les petits calculs de dates de l'interface (le lundi d'une semaine, le mois suivant, le week-end) sont rangés dans `src/lib/days.ts`.

### Les limites à connaître

- **Pas de météo** : c'est voulu, tout reste hors ligne. La saison et ton historique font le travail.
- **Les saisons suivent l'hémisphère nord, par mois entiers** : le 1er mars, c'est déjà le printemps. Tu peux toujours choisir la saison à la main.
- **Un jour compte une fois** : deux tenues le même jour avec le même jean font un seul « porté » pour le jean.
- **Une tenue qui n'est ni dans le planning, ni dans la galerie, n'est pas gardée** : pour garder une tenue sans la prévoir, ajoute-la à la galerie (section 7).

---

## 7. La galerie et l'export d'une image

La **galerie** rassemble tes **looks** : les tenues que tu as choisi de garder, avec un nom, des occasions (Bureau, Soirée…) et un cœur pour tes préférées. Elle est séparée de la garde-robe : la garde-robe montre des vêtements, la galerie montre des tenues, posées « à plat » comme sur une photo prise d'en haut. Les **moodboards** regroupent des looks autour d'un thème (« Automne 2026 »). Et chaque look peut être **exporté en image PNG**, pour le partager.

### L'écran Galerie en un coup d'œil

| Zone | Ce qu'elle fait |
|---|---|
| **Looks / Moodboards** (en haut à droite) | Passe de la liste des looks à celle des moodboards |
| **Les filtres** : Tout, Favoris, Bureau, Soirée, Week-end, Sport, Idées | N'affichent que les looks concernés. Le petit nombre dit combien il y en a |
| **Une carte** | La mise à plat du look, son nom, « Porté 2 fois » (ou « Jamais porté ») et ses occasions. Le **cœur**, à droite du nom, le met en favori ou l'en retire. Un clic sur la carte l'affiche dans le panneau de droite |
| **Le panneau de droite** | Le look choisi, en grand : ses occasions, combien de fois il a été porté, la dernière fois, le prochain jour où il est prévu (s'il y en a un), ses pièces et ses moodboards (un clic sur un nom ouvre ce moodboard). Un look jamais porté y est présenté comme « une idée à essayer » |
| **« Exporter en image »** | Fabrique l'image PNG du look et te demande où l'enregistrer |
| **« Modifier »** | Change le nom, les occasions, le cœur et les moodboards du look |
| **La corbeille** | Retire le look de la galerie, après confirmation |
| **« Ouvrir dans Tenues »** | Remet les pièces du look dans l'écran Tenues : pour le porter, le prévoir, ou en faire une variante |

Pour **ajouter** un look : compose une tenue dans l'écran Tenues, puis clique sur **« Ajouter à la galerie »**. Une fenêtre te demande son nom (« Look du 15 décembre » par défaut), ses occasions, s'il va dans tes favoris et dans quels moodboards (tu peux même en créer un au passage). Si cette tenue est déjà dans la galerie, le bouton devient « Voir dans la galerie ».

Les occasions sont fixes, comme les saisons : ce sont les lignes de la table `occasions`. Un look peut en avoir plusieurs, ou aucune : il reste alors dans « Tout ». **« Idées »**, en revanche, ne se coche pas : ce filtre montre les looks **jamais portés**, ceux que tu as imaginés sans les avoir encore mis. Dès que tu portes un look (« Portée aujourd'hui »), il quitte « Idées » tout seul. Un look seulement **prévu** dans le planning reste une idée, tant que ce jour-là n'est pas noté « portée ».

### Un look, c'est une tenue enregistrée

La migration `src-tauri/migrations/003_galerie.sql` ajoute cinq tables :

```mermaid
erDiagram
    outfits ||--o| looks : "enregistrée comme"
    looks ||--o{ look_occasions : "a pour occasions"
    occasions ||--o{ look_occasions : "concerne"
    moodboards ||--o{ moodboard_looks : "regroupe"
    looks ||--o{ moodboard_looks : "figure dans"

    looks {
        INTEGER id PK
        INTEGER outfit_id FK "UNIQUE : un look par tenue au plus"
        TEXT name "ex. Bureau chic"
        INTEGER is_favorite "1 = cœur"
        INTEGER is_sample "1 = look d'exemple"
        TEXT created_at "date d'ajout à la galerie"
    }
    occasions {
        TEXT code PK "office, evening, weekend, sport"
        TEXT label "Bureau, Soirée..."
        INTEGER sort_order "ordre des filtres"
    }
    look_occasions {
        INTEGER look_id FK
        TEXT occasion FK
    }
    moodboards {
        INTEGER id PK
        TEXT name "ex. Automne 2026"
        INTEGER is_sample "1 = moodboard d'exemple"
        TEXT created_at "date de création"
    }
    moodboard_looks {
        INTEGER moodboard_id FK
        INTEGER look_id FK
        TEXT added_at "date d'ajout"
    }
```

- **Un look ne recopie pas ses vêtements** : il pointe vers une tenue de la section 6 (colonne `outfit_id`). Le mot `UNIQUE` interdit deux looks pour la même tenue. Comme une même combinaison de vêtements n'est enregistrée qu'une fois (section 6), **le même look ne peut pas être deux fois dans la galerie** : si tu ajoutes une tenue qui y est déjà, Penderie te le dit et te propose d'aller la voir.
- **« Porté N fois » n'est rangé nulle part.** C'est le nombre de jours où sa tenue est notée « portée » dans le planning (table `outfit_days`), comme les compteurs des vêtements (section 4). Rust le calcule en lisant les looks, avec une petite requête à l'intérieur de la grande (`SELECT COUNT(*) … WHERE worn = 1`) ; deux autres donnent le dernier jour porté et le prochain jour prévu.
- **Les vêtements d'un look ne changent pas.** Pour une variante (le même look avec d'autres chaussures), ouvre-le dans Tenues, change ce que tu veux et enregistre un nouveau look.
- **Un moodboard ne contient pas de copies** : la table `moodboard_looks` dit seulement quel look est dans quel moodboard. Un look peut être dans plusieurs moodboards. Deux moodboards ne peuvent pas porter le même nom, même avec des majuscules différentes : c'est le rôle de `COLLATE NOCASE` dans l'index unique sur leur nom.

### Ce qui reste, ce qui part

| Tu fais… | Ce qui se passe |
|---|---|
| **Retirer un look** de la galerie | Il quitte la galerie et ses moodboards. Le planning et les compteurs **ne bougent pas** : les jours où tu l'as porté restent comptés. Si sa tenue n'est dans aucun jour du planning, elle est oubliée (`tidy`, section 6) |
| **Supprimer un moodboard** | Seul le regroupement disparaît : ses looks restent dans la galerie |
| **Retirer du planning** la tenue d'un look | Le look reste dans la galerie ; s'il n'a plus aucun jour « porté », il redevient une idée |
| **Supprimer un vêtement** (garde-robe) | Il est retiré de ses looks, comme de ses tenues. Un look qui n'a plus aucune pièce disparaît. Si deux looks deviennent identiques, ils sont **fusionnés** : on garde celui de la tenue la plus ancienne, avec son nom, et il reçoit le cœur, les occasions et les moodboards de l'autre (fonction `merge` de `src-tauri/src/looks.rs`) |

### La mise à plat

Dans la galerie, un look n'est pas une simple rangée de vignettes : ses pièces sont posées sur une planche, comme sur une photo prise d'en haut (en anglais, un *flat lay*). Rien n'est enregistré : la disposition est **calculée** à chaque affichage par la fonction `layoutFlatlay` (`src/lib/flatlay.ts`), en quatre temps :

1. **Une taille pour chaque pièce.** Chaque type de pièce a une surface « naturelle » (une veste = 1, un bas = 0,9, un haut = 0,8, des chaussures = 0,42, un accessoire = 0,32), et la forme de sa photo donne ses proportions : un pantalon est haut et étroit, des baskets sont larges et basses. C'est pour cela que Penderie lit la taille de chaque photo, en pixels.
2. **Deux colonnes.** À gauche, la veste, puis le bas ; à droite, le haut, les accessoires (deux par rangée) et les chaussures, en bas. Sans veste, le haut passe à gauche, au-dessus du bas.
3. **Remplir la planche.** L'ensemble est agrandi (ou réduit) pour tenir dans une planche de 100 × 125 unités (le format 4:5 des cartes), puis centré.
4. **Une petite inclinaison**, entre −3 et +3 degrés, pour un air « posé à la main ». Elle est calculée à partir du numéro du vêtement : un même vêtement est toujours incliné de la même façon, et la galerie ne bouge pas d'un affichage à l'autre.

Cette fonction sert **deux fois** : pour afficher les looks dans la galerie (en HTML, `src/screens/gallery/Flatlay.svelte`) et pour dessiner l'image exportée. L'image que tu envoies est donc exactement ce que tu vois à l'écran.

### Exporter un look en image

« Exporter en image » fabrique un fichier PNG : la mise à plat sur une planche blanche, puis les occasions, le nom du look et la liste de ses pièces. Tu l'envoies ensuite toi-même, avec l'application de ton choix (messagerie, e-mail…) : **Penderie ne communique jamais**, elle se contente d'écrire un fichier sur ton disque.

```mermaid
sequenceDiagram
    actor Toi
    participant UI as Interface (GalleryScreen.svelte, lookImage.ts)
    participant Rust as Cœur Rust (commands.rs, export.rs)
    participant OS as Système (fenêtre « Enregistrer sous »)
    Toi->>UI: clique « Exporter en image »
    loop pour chaque pièce du look
        UI->>Rust: invoke("garment_photo", { garmentId })
        Rust-->>UI: les octets de la photo
    end
    Note over UI: dessine dans un canvas : fond, planche,<br/>pièces (mise à plat), texte, puis en fait un PNG
    UI->>Rust: invoke("export_look_image") avec les octets du PNG
    Note over Rust: vérifie que c'est bien un PNG<br/>(signature, 40 Mo au plus)
    Rust->>OS: ouvre « Enregistrer sous », nom proposé : look-bureau-chic.png
    Toi->>OS: choisis le dossier et le nom
    OS-->>Rust: le chemin choisi (ou « annulé »)
    Note over Rust: ajoute « .png » s'il manque, écrit un fichier<br/>temporaire, puis le renomme d'un coup
    Rust-->>UI: le nom du fichier écrit
    UI-->>Toi: « Image enregistrée : look-bureau-chic.png », bouton « Ouvrir le dossier »
```

Ce qu'il faut retenir :

- **Le dessin est fait par l'interface**, dans un **canvas** (une zone de la page où le code dessine, `src/lib/lookImage.ts`). Le navigateur sait déjà dessiner des images, écrire du texte avec nos polices (Inter, Space Grotesk) et faire des ombres douces ; en Rust, il aurait fallu une bibliothèque de plus, rien que pour écrire du texte. Les couleurs sont celles du thème clair, même si tu utilises le thème sombre : l'image est faite pour être envoyée.
- **Pourquoi les photos arrivent en octets.** À l'écran, les photos s'affichent par l'adresse `asset` (section 3). Pour le navigateur, c'est une autre **origine** que la page. Or un canvas qui contient une image d'une autre origine devient « marqué » : le navigateur refuse alors d'en faire un fichier. C'est une protection : une page ne doit pas pouvoir recopier en douce les images d'un autre site. Rust envoie donc les octets de chaque photo (commande `garment_photo`) ; la page en fait un **blob** (un paquet d'octets gardé en mémoire), dont l'adresse `blob:…` appartient à la page elle-même. La CSP autorisait déjà ces adresses pour les images, et seulement pour elles : elle n'a pas changé.
- **La page ne voit jamais un chemin du disque.** C'est Rust qui ouvre la fenêtre « Enregistrer sous » du système (`src-tauri/src/file_dialog.rs`, avec la bibliothèque **rfd**), qui reçoit ta réponse et qui écrit le fichier. La page envoie l'image, et reçoit seulement le nom du fichier écrit, pour le message.
- **Le nom proposé** est fabriqué à partir du nom du look, comme les noms des photos : « Dîner en ville » donne `look-diner-en-ville.png`. La fenêtre s'ouvre d'abord dans ton dossier **Images**, puis dans le dossier du dernier export (tant que Penderie reste ouverte).
- **Jamais d'image à moitié écrite** : Rust écrit d'abord un fichier temporaire à côté (`….png.penderie-tmp`), puis le renomme d'un coup. Si le disque est plein ou le dossier protégé, le fichier temporaire est effacé et un message clair s'affiche, par exemple « L'image n'a pas pu être enregistrée : le disque est plein. Libère de la place, ou choisis un autre emplacement. »
- **Un nom déjà pris** : c'est la fenêtre du système qui demande s'il faut remplacer le fichier. Si tu tapes un nom sans « .png », Penderie l'ajoute (sinon l'image ne s'ouvrirait pas d'un double-clic), et refuse si ce nouveau nom existe déjà.
- **Rien de caché dans l'image** : le canvas ne produit que des pixels. Pas de date, pas de nom d'ordinateur, pas de position GPS.

### Les moodboards

Dans la vue **Moodboards**, chaque carte montre jusqu'à trois looks en éventail, le nom du moodboard et son nombre de looks. Clique sur une carte pour l'ouvrir : ses looks, du dernier ajouté au premier, et trois boutons : **« Choisir les looks »** (une fenêtre avec tous tes looks, à cocher), renommer (le crayon) et supprimer (la corbeille). « Nouveau moodboard » en crée un, vide. Tu peux aussi ranger un look dans un moodboard depuis la fenêtre du look (« Modifier » ou « Ajouter à la galerie »), et y créer un moodboard au passage.

### Les looks d'exemple

Au premier lancement, Penderie ajoute **4 looks d'exemple**, faits avec les vêtements d'exemple (« Bureau chic », « Balade au marché », « Dîner en ville », « Week-end au chalet »), et un moodboard, « Envies d'hiver ». Deux de ces looks ont déjà été « portés » : ces jours-là sont notés dans le planning et dans l'historique de leurs vêtements, comme si tu l'avais fait toi-même. Les deux autres sont des idées. Comme les vêtements d'exemple, ils sont marqués `is_sample = 1`. « Retirer les exemples » retire les vêtements d'exemple, et les looks d'exemple partent avec eux, avec leurs jours du planning. Le moodboard d'exemple aussi, sauf si tu y as rangé tes propres looks : il est alors gardé, et devient le tien. Si un de tes looks contient un vêtement d'exemple, ce vêtement en est retiré, comme pour toute suppression.

Une garde-robe créée par une version précédente reçoit ces looks au premier lancement de la version 0.5, une seule fois, si leurs vêtements d'exemple sont encore là (test `une_garde_robe_de_l_etape_4_recoit_les_looks_d_exemple`).

### Les limites à connaître

- **Les vêtements d'un look sont fixes** : pour une variante, ouvre-le dans Tenues et enregistre un nouveau look.
- **La mise à plat est automatique** : on ne déplace pas les pièces à la main. C'est un choix de simplicité : rien à enregistrer, un résultat toujours propre, identique à l'écran et dans l'image.
- **L'image d'un look est sa mise à plat** : une photo de toi portant la tenue n'est pas prévue.
- **Le partage passe par un fichier** : Penderie n'envoie rien elle-même (ni e-mail, ni réseau social). C'est voulu.
- **Les occasions sont fixes** (Bureau, Soirée, Week-end, Sport) : en ajouter une demande une migration, comme la catégorie « Robes » de l'exercice 3.

---

## 8. Les statistiques et tes données

L'étape 6 ajoute deux écrans. **Statistiques**, dans le menu, dit ce que tu portes et ce que tu oublies. **Tes données**, qui s'ouvre en cliquant sur « Données stockées sur ce PC » (« sur ce Mac » sur un Mac) en bas du menu, montre où sont tes données et permet de les **exporter**, de les **importer** et de les **sauvegarder**. Comme pour l'image d'un look, tout passe par des **fichiers** : Penderie ne communique jamais.

### L'écran Statistiques en un coup d'œil

| Zone | Ce qu'elle montre |
|---|---|
| **Les trois chiffres** du haut | Le nombre de pièces, celles jamais portées, et celles portées au moins une fois depuis le début du mois |
| **Les plus portées** | Les 5 pièces portées le plus de jours, avec une barre et le dernier jour porté (« hier », « il y a 3 jours ») |
| **Les moins portées** | Les 5 pièces mises le moins souvent, les jamais portées en tête. Une pièce déjà parmi les plus portées n'y est pas répétée (utile quand la garde-robe est petite) |
| **Par catégorie** | Le nombre de pièces de chaque catégorie, et combien de fois elles ont été portées en tout |
| **Par couleur** | Le nombre de pièces de chaque couleur, avec sa pastille, de la plus fréquente à la plus rare. Au-delà de 8 couleurs, un bouton (« Afficher les 3 autres couleurs », par exemple) montre la suite |
| **Pas portées depuis…** | Les pièces que tu n'as pas mises depuis 1 mois, 3 mois, 6 mois ou 1 an (tu choisis), la plus oubliée d'abord. Le bouton **« Créer une tenue »** ouvre l'écran Tenues avec cette pièce déjà placée, cadenas fermé : il ne reste qu'à lui trouver des compagnons |

Un clic sur la photo d'une pièce ouvre sa fiche dans la garde-robe. Une garde-robe vide affiche « Pas encore de statistiques », avec un bouton pour numériser un premier vêtement.

### Comment les chiffres sont calculés

Comme les compteurs « porté N fois » (section 4), **aucun chiffre n'est rangé** : tout est recalculé chaque fois que tu ouvres l'écran, à partir des vêtements et de leurs jours portés (fonction `compute` dans `src-tauri/src/stats.rs`). Les statistiques sont donc toujours justes, même juste après un import.

Le travail est partagé en deux :

1. **La base lit** chaque vêtement avec son nombre de jours portés et son dernier jour porté : la même requête `LEFT JOIN … GROUP BY` que pour la garde-robe (section 4).
2. **Rust classe et regroupe** : il trie pour trouver les plus et les moins portées, compte les pièces de chaque catégorie et de chaque couleur. Chaque classement est une petite fonction, facile à lire et à tester.

« **Pas portées depuis 3 mois** » demande un peu de réflexion :

- Le jour limite est calculé par SQLite : `date('2026-12-16', '-3 months', 'floor')` donne `2026-09-16`. Reculer d'un mois n'est pas si simple (un mois avant le 31 mars, c'est le 28 février, pas un « 31 février ») : SQLite connaît le calendrier, inutile de le réécrire.
- Une pièce portée pour la dernière fois **avant** ce jour est « oubliée ».
- Une pièce **jamais portée** n'est oubliée que si elle a été ajoutée **avant** ce jour : un pull acheté la semaine dernière n'est pas oublié, il est neuf. Ces pièces trop récentes sont seulement comptées, sous la liste.
- La plus oubliée passe en tête : celle dont la dernière « activité » (dernier jour porté, ou jour d'ajout si elle n'a jamais été portée) est la plus ancienne.

Les **barres** sont de simples rectangles HTML, dont la longueur est proportionnelle à la valeur (`src/screens/stats/Bar.svelte`) : la plus grande valeur de la liste fait la barre la plus longue. Le nombre est écrit au bout de chaque barre : on lit la valeur sans deviner, et la couleur n'est jamais la seule information. Pas besoin d'une bibliothèque de graphiques pour ça.

### L'écran « Tes données » en un coup d'œil

| Zone | Ce qu'elle fait |
|---|---|
| **Où sont tes données** | Le chemin du dossier `data/`, sa taille, et « Ouvrir le dossier des données » |
| **Exporter mes données…** | Fabrique un fichier zip avec **toutes** tes données, à l'endroit que tu choisis (fenêtre « Enregistrer sous », qui propose `penderie-donnees-2026-12-16.zip` dans ton dossier Documents) |
| **Importer un fichier zip…** | Remplace tes données par celles d'un zip exporté par Penderie (le tien, ou celui de quelqu'un d'autre), après t'avoir montré ce qu'il contient. La fenêtre « Ouvrir » démarre dans Téléchargements, où arrive d'habitude un fichier reçu |
| **Sauvegarde automatique** | L'interrupteur, et le nombre de sauvegardes automatiques gardées : 3, 5 (au départ), 10 ou 20 |
| **Sauvegarder maintenant** | Fait tout de suite une sauvegarde « manuelle » |
| **La liste des sauvegardes** | De la plus récente à la plus ancienne, avec leur sorte et leur taille. **« Restaurer »** remet les données de cette sauvegarde ; la corbeille l'efface, après confirmation |
| **Aucune connexion internet** | Le bouton « Vérifier le blocage d'internet » (section 3) |

### Le fichier zip : tes données dans un seul fichier

Un export et une sauvegarde sont le même genre de fichier : un **zip** ordinaire, que Windows, macOS et Linux savent ouvrir sans Penderie (double-clic). Décompressé, il redonne un dossier `data/` identique à celui de l'application :

```text
penderie-donnees-2026-12-16.zip
├── penderie-sauvegarde.json   La fiche de l'archive : date, version de Penderie, ce qu'elle contient
├── LISEZMOI.txt               Comment remettre ces données dans Penderie (avec elle, ou à la main)
└── data/
    ├── penderie.db            La base de données : vêtements, tenues, planning, galerie, réglages
    └── photos/                Les photos des vêtements
```

La fiche (`penderie-sauvegarde.json`) est un petit fichier JSON, par exemple :

```json
{
  "format": "penderie-sauvegarde",
  "formatVersion": 1,
  "appVersion": "0.6.0",
  "schemaVersion": 3,
  "createdAt": "2026-12-16 09:18:45",
  "kind": "export",
  "counts": { "garments": 13, "sampleGarments": 13, "looks": 4, "moodboards": 1, "plannedDays": 6, "photos": 13 }
}
```

`schemaVersion` est le numéro de la dernière migration de la base (section 4) ; `kind` dit qui a fait le fichier : `export`, `auto`, `manuelle` ou `avant-import`.

Dans le zip, la base et les textes sont **compressés** ; les photos sont rangées telles quelles, car le PNG et le JPEG sont déjà compressés (les recompresser prendrait du temps pour presque rien). Un zip **fait à la main** est accepté aussi, s'il contient un fichier `penderie.db` et, à côté, son dossier `photos` : sans fiche, Penderie dit simplement qu'elle ne connaît pas sa date.

### Copier la base sans arrêter l'application

Une sauvegarde se fait pendant que tu utilises Penderie. Or copier le fichier `penderie.db` au moment précis où une fiche s'enregistre pourrait donner une copie à moitié à jour. Penderie demande donc la copie à SQLite lui-même :

```sql
VACUUM INTO 'sauvegardes/base-en-cours.db.penderie-tmp';
```

`VACUUM INTO` écrit dans un autre fichier une copie **complète et cohérente** de la base, jamais prise au milieu d'une modification. C'est rapide (la base ne contient que du texte), et c'est le seul moment où la base est occupée. Ensuite, Penderie écrit le zip avec cette copie et les photos, sans bloquer l'application (fonctions `snapshot` puis `write`, dans `src-tauri/src/archive.rs`). Les opérations longues (exporter, sauvegarder, importer) tournent **en arrière-plan** : la fenêtre reste utilisable.

Comme pour l'image d'un look, le zip est d'abord écrit dans un **fichier temporaire** (`….zip.penderie-tmp`), puis renommé d'un coup : jamais de sauvegarde à moitié écrite, même si le disque se remplit en route. Dans ce cas, le fichier temporaire est effacé et un message clair s'affiche (« Le fichier zip n'a pas pu être écrit : le disque est plein. Libère de la place, puis réessaie. »).

### Les sauvegardes

Elles sont rangées dans le dossier `sauvegardes/`, à côté de `data/` (section 4), et leur nom dit leur date et leur sorte, par exemple `penderie-2026-12-16-09h20-auto.zip` :

| Sorte | Fin du nom | Quand | Effacée par Penderie ? |
|---|---|---|---|
| **Automatique** | `-auto` | Au démarrage de Penderie, une fois par jour au plus, si la sauvegarde automatique est activée (elle l'est au départ) | Oui : seules les N dernières sont gardées (5 au départ) |
| **Manuelle** | `-manuelle` | Quand tu cliques sur « Sauvegarder maintenant » | Jamais : c'est toi qui décides |
| **Avant un import** | `-avant-import` | Juste avant qu'un import ou une restauration remplace tes données | Jamais |

**Une par jour, au démarrage.** Quelques secondes après l'ouverture (le temps que la fenêtre s'affiche), Penderie regarde s'il y a déjà une sauvegarde automatique **datée d'aujourd'hui**. Sinon, elle en fait une, puis efface les plus anciennes pour n'en garder que N (fonctions `run_automatic` et `prune` de `src-tauri/src/backups.rs`). Pourquoi « une par jour » plutôt que « si la dernière a plus de 24 heures » ? Si tu ouvres Penderie chaque matin vers 9 h, la sauvegarde de la veille aurait parfois 23 h 58 : elle ne se ferait alors qu'un jour sur deux.

**Pas de tâche planifiée, pas de service** : la sauvegarde est faite par l'application elle-même, pendant qu'elle est ouverte. Rien n'est installé dans le système, et tes données ne changent de toute façon que quand Penderie est ouverte : un jour sans Penderie, c'est un jour sans sauvegarde, mais aussi sans rien de nouveau à sauvegarder.

**La place prise.** Une sauvegarde pèse à peu près autant que tes données, photos comprises : l'écran « Tes données » affiche les deux tailles. Si une sauvegarde automatique échoue (disque plein, par exemple), Penderie s'ouvre quand même normalement, et l'écran « Tes données » le signale.

> **Important :** ces sauvegardes sont sur **le même disque** que tes données. Elles te protègent d'une erreur (un vêtement supprimé par mégarde, un import malheureux, une base abîmée), mais **pas** de la perte ou de la panne de l'ordinateur. Pour ça, exporte tes données de temps en temps sur une clé USB ou un autre disque.

### Importer : remplacer, pas mélanger

L'import **remplace** toutes tes données par celles du zip ; il ne les mélange pas. Mélanger deux garde-robes, avec leurs tenues, leur planning, leurs looks et leurs moodboards, donnerait vite un résultat incohérent : deux « T-shirt blanc », des jours portés en double, des looks faits avec les vêtements de quelqu'un d'autre… Remplacer est simple et prévisible, et rien n'est perdu : Penderie garde une copie de tes anciennes données. **« Restaurer »** une sauvegarde de la liste fait exactement la même chose qu'un import (fichier `src-tauri/src/restore.rs`).

Tout se fait **en deux temps**, pour que tu voies ce que contient le fichier avant que rien ne change :

```mermaid
sequenceDiagram
    actor Toi
    participant UI as Interface (DataScreen.svelte, ImportDialog.svelte)
    participant Rust as Cœur Rust (restore.rs, archive.rs, backups.rs)
    participant Disque as Dossier Penderie
    Toi->>UI: « Importer un fichier zip… »
    UI->>Rust: invoke("choose_import_file")
    Note over Rust: fenêtre « Ouvrir » du système :<br/>tu choisis le fichier
    Rust->>Disque: décompresse dans import-en-cours/
    Note over Rust: vérifie la base (lisible, faite par Penderie,<br/>pas par une version plus récente),<br/>puis met la COPIE à jour si elle est ancienne
    Rust-->>UI: ce que contient le zip, et tes données actuelles
    UI-->>Toi: « Importer ces données ? » (curseur sur « Annuler »)
    Toi->>UI: « Remplacer mes données »
    UI->>Rust: invoke("confirm_import")
    Rust->>Disque: sauvegarde « avant-import » de tes données
    Rust->>Disque: data/ devient data-remplace-…/,<br/>puis import-en-cours/ devient data/
    Rust->>Disque: efface data-remplace-…/ (sa copie est dans la sauvegarde)
    Rust-->>UI: c'est fait
    Note over UI: recharge l'interface :<br/>tous les écrans repartent des nouvelles données
    UI-->>Toi: « Données importées. Tes données d'avant sont gardées… »
```

Ce qu'il faut retenir :

- **1er temps, rien ne change.** Le zip est décompressé dans un dossier à part, `import-en-cours/`, puis vérifié : la base doit commencer par la signature de SQLite, passer le contrôle de SQLite (`PRAGMA quick_check`), avoir les tables de Penderie, et ne pas venir d'une version plus récente de l'application. Si elle vient d'une version **plus ancienne**, c'est la **copie** qui est mise à jour par les migrations (section 4). La fenêtre montre alors, côte à côte, ce que contient le fichier et ce que contiennent tes données actuelles. **« Annuler »** efface `import-en-cours/` : il ne s'est rien passé.
- **2e temps, l'échange.** Penderie fait une sauvegarde « avant-import » de tes données, ferme la base (sous Windows, un fichier ouvert ne peut pas être déplacé), puis échange les dossiers par deux **renommages**. Renommer un dossier est instantané : rien n'est recopié. Si quelque chose échoue en route, tout est remis comme avant.
- **Si la copie de sécurité est impossible** (base abîmée, disque plein), l'ancien dossier n'est pas effacé : il est renommé `data-mis-de-cote-AAAA-MM-JJ-HHhMM` et reste à côté de `data/`, et le message le dit.
- **Ton thème et tes réglages de sauvegarde sont gardés** : ce sont des réglages de ton ordinateur, pas de ta garde-robe (section 4). Tout le reste vient du zip.
- **L'interface est rechargée**, comme une page web qu'on actualise : plutôt que de prévenir chaque écran que tout a changé, on repart de zéro. Le message de fin est gardé le temps du rechargement dans le `sessionStorage` de la fenêtre, une petite mémoire qui s'efface quand Penderie se ferme (`src/lib/reload.ts`).

**Et si le courant coupe pendant un import ?** Au démarrage suivant, Penderie répare avant d'ouvrir quoi que ce soit (fonction `recover_interrupted_import`) : si `data/` manque (coupure entre les deux renommages), elle remet l'ancien dossier, mis de côté juste avant ; puis elle efface `import-en-cours/`. Un test simule ces coupures (`repare_un_import_interrompu`).

### Un zip venu d'ailleurs est lu avec méfiance

Un zip peut avoir été abîmé, modifié, ou fabriqué exprès pour nuire. Avant de lui faire confiance, Penderie prend ses précautions (fonction `extract` de `archive.rs`) :

- **Seuls la base et les photos sont décompressés.** Un programme, un raccourci ou n'importe quel autre fichier glissé dans le zip est ignoré.
- **Les noms sont vérifiés.** Un chemin qui « remonte » d'un dossier (`../../Documents/…`) est refusé : le zip ne peut rien écrire en dehors de `import-en-cours/`. Une photo doit avoir un nom simple, avec une extension d'image (test `ignore_les_chemins_pieges`).
- **Les tailles sont limitées.** Une « bombe zip » annonce quelques kilo-octets et en contient des milliards une fois décompressée, pour remplir le disque. Penderie compte ce qu'elle décompresse et s'arrête bien avant : 1 Go pour la base, 100 Mo par photo, 200 000 fichiers au plus. C'est très large pour une vraie garde-robe (1 000 pièces, c'est une base de quelques Mo).
- **La base est d'abord vérifiée en lecture seule**, avant d'être ouverte normalement.

### Restaurer quand Penderie ne s'ouvre plus

Si la base est abîmée (le disque a eu un problème, le fichier a été modifié par un autre logiciel…), Penderie affiche au démarrage l'écran « Penderie n'a pas pu ouvrir tes données ». Depuis l'étape 6, cet écran propose aussi la **liste des sauvegardes**, avec « Restaurer », et « Importer un fichier zip… » : la réparation se fait en deux clics, sans rien chercher sur le disque. Si les données viennent au contraire d'une version **plus récente** de Penderie, rien n'est proposé : il suffit d'installer la dernière version.

**Sans Penderie, à la main**, c'est possible aussi (c'est écrit dans le `LISEZMOI.txt` de chaque zip) :

1. Ferme Penderie.
2. Ouvre le dossier `Penderie` (sous Windows, tape `%LOCALAPPDATA%\Penderie` dans la barre d'adresse de l'Explorateur ; sur Mac, dans le Finder, menu Aller, « Aller au dossier… », tape `~/Library/Application Support/Penderie`).
3. Renomme le dossier `data` en `data-ancien`, au cas où.
4. Décompresse la sauvegarde (sous Windows : clic droit, « Extraire tout… » ; sur Mac : double-clic) et mets son dossier `data` à la place.
5. Relance Penderie.

### Les limites à connaître

- **Pas de fusion** : importer remplace tout (voir plus haut). Pour réunir deux garde-robes, il faudrait numériser à nouveau les vêtements de l'une dans l'autre.
- **Pas de copie ailleurs que sur ton disque** : Penderie ne copie rien toute seule sur une clé USB ou dans le cloud. L'export, si : à l'endroit que tu choisis.
- **Une sauvegarde automatique par jour au plus.** Ce que tu changes dans la journée n'est dans aucune sauvegarde jusqu'au lendemain : avant une grosse opération (« Retirer les exemples », par exemple), « Sauvegarder maintenant » ne coûte rien.
- **Un zip fait par une version plus récente** de Penderie est refusé : installe d'abord la dernière version.
- **Les statistiques comptent des jours** : une pièce notée deux fois le même jour ne compte qu'une fois.

---

## 9. La structure des dossiers

```text
penderie/
├── README.md                      Présentation courte du projet et commandes utiles
├── CLAUDE.md                      Mémo de reprise pour Claude : règles, décisions, avancement
├── package.json                   Fiche de l'interface : dépendances JavaScript et commandes npm
├── package-lock.json              Versions exactes installées (généré par npm, ne pas modifier à la main)
├── index.html                     Page de départ (presque vide, remplie par Svelte)
├── vite.config.ts                 Réglages de Vite (port 1420, navigateurs visés)
├── svelte.config.js               Réglages de Svelte (TypeScript dans les fichiers .svelte)
├── tsconfig.json                  Réglages de TypeScript (niveau d'exigence des vérifications)
├── .gitignore                     Fichiers que Git doit ignorer (node_modules, dist, livraison…)
├── .gitattributes                 Règles de fins de ligne pour Windows / macOS / Linux
├── .vscode/extensions.json        Extensions recommandées pour VS Code
├── .github/workflows/             LE TRAVAIL CONFIÉ AUX ORDINATEURS DE GITHUB (section 13)
│   ├── verifications.yml          À chaque envoi : compile et teste le projet sous Linux
│   └── zips.yml                   À la demande : fabrique et essaie les zips Mac et Windows
│
├── src/                           L'INTERFACE (ce que tu vois)
│   ├── main.ts                    Premier fichier exécuté : affiche App.svelte dans la page
│   ├── App.svelte                 Le cadre : menu latéral + écran choisi, thème, messages
│   ├── lib/                       Les outils partagés (TypeScript)
│   │   ├── api.ts                 TOUTES les demandes à Rust (invoke) et la forme des réponses
│   │   ├── format.ts              Mise en forme des textes : dates, « porté 3 fois », tailles de fichiers…
│   │   ├── scan.ts                Outils de la numérisation : lire les fichiers déposés, proposer un nom, messages de la webcam
│   │   ├── scanMemory.svelte.ts   Retient la catégorie et les saisons d'une photo à la suivante
│   │   ├── composer.svelte.ts     La tenue en cours : emplacements, cadenas, saison, semaine affichée
│   │   ├── gallery.svelte.ts      Ce que la galerie retient : vue, filtre, moodboard ouvert, look choisi
│   │   ├── flatlay.ts             Le calcul de la mise à plat d'un look (section 7)
│   │   ├── lookImage.ts           Le dessin de l'image PNG d'un look, dans un canvas (section 7)
│   │   ├── days.ts                Petits calculs sur les jours : lundi de la semaine, mois suivant…
│   │   ├── navigation.ts          La liste des écrans : ceux du menu, Numériser et « Tes données »
│   │   ├── reload.ts              Recharger l'interface après un import, en gardant le message à afficher
│   │   ├── theme.ts               Thème clair / sombre
│   │   ├── toasts.svelte.ts       Les petits messages temporaires (« Fiche enregistrée ») et leur durée
│   │   └── icons.ts               Le dessin des icônes (traits SVG)
│   ├── components/                Les morceaux d'interface réutilisables
│   │   ├── Sidebar.svelte         Le menu latéral
│   │   ├── Modal.svelte           Une fenêtre par-dessus l'écran (base des autres fenêtres)
│   │   ├── ConfirmDialog.svelte   La demande de confirmation avant une suppression
│   │   ├── Toasts.svelte          L'affichage des messages temporaires
│   │   └── Icon.svelte            Affiche une icône
│   ├── screens/                   Les écrans
│   │   ├── WardrobeScreen.svelte  L'écran Garde-robe : filtres, recherche, grille, détail
│   │   ├── wardrobe/              Ses morceaux : carte, photo, panneau de détail, formulaire,
│   │   │                          champs de la fiche (GarmentFields, partagés avec Numériser)
│   │   ├── ScanScreen.svelte      L'assistant Numériser : enchaîne les 3 étapes, gère la file de photos
│   │   ├── scan/                  Ses morceaux :
│   │   │   ├── PhotoStep.svelte       Étape 1 : glisser-déposer, choix de fichiers, conseils
│   │   │   ├── WebcamCapture.svelte   La webcam : aperçu, choix de la caméra, retardateur
│   │   │   ├── CutoutStep.svelte      Étape 2 : le vêtement détouré sur un damier
│   │   │   ├── MaskEditor.svelte      La retouche du contour : gomme, pinceau, annuler
│   │   │   └── DetailsStep.svelte     Étape 3 : la fiche pré-remplie
│   │   ├── OutfitsScreen.svelte   L'écran Tenues : composer, Surprends-moi, planifier, portée aujourd'hui
│   │   ├── outfits/               Ses morceaux :
│   │   │   ├── SlotCard.svelte        Un emplacement : photo, nom, « Changer », cadenas
│   │   │   ├── GarmentPicker.svelte   La fenêtre « Choisir un haut… » (de saison ou toutes saisons)
│   │   │   ├── WeekPlanner.svelte     La semaine à planifier, à droite
│   │   │   ├── SuggestionList.svelte  Les suggestions autour des pièces délaissées
│   │   │   ├── OutfitThumbs.svelte    Une tenue en petites vignettes (semaine, planning)
│   │   │   └── PieceImage.svelte      La photo d'une pièce (ou sa couleur si la photo manque)
│   │   ├── PlanningScreen.svelte  L'écran Planning : le calendrier du mois et le détail du jour
│   │   ├── GalleryScreen.svelte   L'écran Galerie : looks, filtres, moodboards, export d'une image
│   │   ├── gallery/               Ses morceaux :
│   │   │   ├── Flatlay.svelte         La mise à plat d'un look (les pièces posées sur la planche)
│   │   │   ├── LookCard.svelte        La carte d'un look : mise à plat, nom, cœur, « Porté 2 fois »
│   │   │   ├── LookDetail.svelte      Le panneau de droite : le look choisi, ses pièces, ses boutons
│   │   │   ├── LookDialog.svelte      La fenêtre « Ajouter à la galerie » / « Modifier le look »
│   │   │   ├── MoodboardCard.svelte   La carte d'un moodboard : ses looks en éventail
│   │   │   ├── MoodboardNameDialog.svelte   Créer ou renommer un moodboard
│   │   │   └── MoodboardLooksDialog.svelte  « Choisir les looks » d'un moodboard
│   │   ├── StatsScreen.svelte     L'écran Statistiques : chiffres, classements, répartitions, pièces oubliées
│   │   ├── stats/Bar.svelte       Une barre de graphique, avec sa valeur écrite au bout
│   │   ├── DataScreen.svelte      L'écran « Tes données » : dossier, export, import, sauvegardes
│   │   ├── data/                  Ses morceaux :
│   │   │   ├── ImportDialog.svelte    La fenêtre « Importer ces données ? » (aussi pour « Restaurer »)
│   │   │   └── BackupList.svelte      La liste des sauvegardes (aussi sur l'écran d'erreur)
│   │   └── StartupError.svelte    L'écran affiché si les données n'ont pas pu être ouvertes,
│   │                              avec les sauvegardes à restaurer si la base est abîmée
│   ├── styles/
│   │   ├── theme.css              Couleurs (clair et sombre), polices, boutons : TOUTES les couleurs sont ici
│   │   └── fonts.css              Déclaration des polices embarquées
│   └── assets/fonts/              Fichiers des polices Inter et Space Grotesk + leur licence (OFL.txt)
│
├── src-tauri/                     LE CŒUR (Rust + Tauri)
│   ├── Cargo.toml                 Fiche du cœur : bibliothèques Rust utilisées
│   ├── Cargo.lock                 Versions exactes des bibliothèques (généré, ne pas modifier)
│   ├── build.rs                   Petit programme lancé avant la compilation
│   ├── tauri.conf.json            Réglages de Tauri : fenêtre, sécurité (CSP), icônes, version, Mac
│   ├── Info.plist                 Ajouts à la fiche d'identité de l'app Mac : texte de la caméra, langue
│   ├── capabilities/default.json  Permissions accordées à l'interface (le strict minimum)
│   ├── icons/                     Icône de l'application (app-icon.svg = la source)
│   ├── migrations/                La structure de la base de données (scripts SQL numérotés)
│   │   ├── 001_garde_robe.sql     Création des tables de la garde-robe (étape 2)
│   │   ├── 002_tenues.sql         Les tenues et le planning (étape 4)
│   │   └── 003_galerie.sql        Les looks, les occasions et les moodboards (étape 5)
│   ├── samples/                   Les images des vêtements d'exemple (PNG), leurs dessins (sources/)
│   │                              et LISEZMOI.md (d'où elles viennent, comment elles sont faites)
│   ├── models/                    Le modèle de détourage, intégré à l'exécutable
│   │   ├── u2netp.onnx            Le modèle (4,6 Mo)
│   │   ├── LICENCE-u2netp-Apache-2.0.txt  Sa licence
│   │   └── LISEZMOI.md            Auteurs, source, empreinte du fichier, pourquoi ce modèle
│   ├── src/
│   │   ├── main.rs                Point d'entrée : lance l'application
│   │   ├── lib.rs                 Assemble l'application et déclare les commandes
│   │   ├── macos_menu.rs          La barre de menus en français (version Mac seulement)
│   │   ├── commands.rs            Les commandes appelées par l'interface (le « passe-plat »)
│   │   ├── state.rs               L'état partagé : dossier des données, connexion à la base, verrou des fichiers
│   │   ├── data_dir.rs            L'emplacement du dossier des données et de ses voisins (sauvegardes…)
│   │   ├── db.rs                  Ouverture de la base et migrations (+ tests)
│   │   ├── garments.rs            Les fiches : lire, chercher, modifier, supprimer (+ tests)
│   │   ├── samples.rs             Les vêtements, looks et moodboard d'exemple (+ tests)
│   │   ├── outfits.rs             Les tenues et le planning : prévue, portée, compteurs, rangement (+ tests)
│   │   ├── looks.rs               Les looks de la galerie : enregistrer, modifier, retirer, fusionner (+ tests)
│   │   ├── moodboards.rs          Les moodboards : créer, renommer, choisir leurs looks (+ tests)
│   │   ├── export.rs              L'export d'une image : photos en octets, vérification, écriture (+ tests)
│   │   ├── stats.rs               Les statistiques : plus et moins portées, répartitions, pièces oubliées (+ tests)
│   │   ├── archive.rs             Le fichier zip des sauvegardes et des exports : écrire, lire avec méfiance (+ tests)
│   │   ├── backups.rs             Les sauvegardes : automatique, manuelle, liste, élagage ; l'export des données (+ tests)
│   │   ├── restore.rs             Importer ou restaurer : préparer, vérifier, échanger les dossiers, réparer (+ tests)
│   │   ├── file_dialog.rs         Les fenêtres « Enregistrer sous » et « Ouvrir » du système
│   │   ├── suggestions.rs         « Surprends-moi » et les suggestions (+ tests)
│   │   ├── random.rs              Le générateur de hasard de « Surprends-moi » (+ tests)
│   │   ├── dates.rs               Les jours « AAAA-MM-JJ » : aujourd'hui, vérifier une date (+ tests)
│   │   ├── reference_data.rs      Catégories, saisons et occasions
│   │   ├── colors.rs              La palette de 20 couleurs nommées (+ tests)
│   │   ├── scan/                  La numérisation (section 5)
│   │   │   ├── mod.rs             Les brouillons en mémoire, le recadrage, l'enregistrement (+ tests)
│   │   │   ├── photo.rs           Lire une photo : formats, garde-fous, remise à l'endroit (+ tests)
│   │   │   ├── cutout.rs          Le détourage : le modèle, puis le nettoyage du masque (+ tests)
│   │   │   └── color.rs           La couleur dominante et les couleurs proches (+ tests)
│   │   ├── settings.rs            Les réglages : le thème, la sauvegarde automatique (+ tests)
│   │   ├── text.rs                Comparer des textes sans accents ni majuscules, fabriquer
│   │   │                          des noms de fichiers (+ tests)
│   │   ├── error.rs               Les messages d'erreur, en français
│   │   └── network_guard.rs       Garde-fou : empêche la fenêtre d'aller sur internet (+ tests)
│   └── target/                    (créé à la compilation, ignoré par Git, peut peser plusieurs Go)
│
├── docs/
│   ├── COMPRENDRE_LE_PROJET.md    Ce document
│   ├── CAHIER_DES_CHARGES.md      La demande initiale, complète (ce que l'application doit faire)
│   ├── INSTALLER_LES_OUTILS_WINDOWS.md  Préparer ton PC pour développer
│   └── GITHUB_PAS_A_PAS.md        GitHub au quotidien : cloner, fabriquer les zips, les donner
│
├── outils/                        LES OUTILS DU DÉVELOPPEUR (ils ne sont pas livrés)
│   ├── verifier-environnement-windows.cmd  Double-clic : lance la vérification ci-dessous
│   ├── verifier-environnement-windows.ps1  Vérifie que ton PC a les bons outils (lecture seule)
│   ├── fabriquer-zip-windows.cmd  Double-clic : lance la fabrication ci-dessous
│   ├── fabriquer-zip-windows.ps1  Compile Penderie et fabrique le zip Windows dans livraison\
│   ├── fabriquer-zip-macos.sh     Compile Penderie.app et fabrique le zip Mac (sur un Mac de GitHub)
│   ├── essayer-zip-macos.sh       Essaie le zip Mac : installe, ouvre, ferme, désinstalle (GitHub)
│   ├── essayer-zip-windows.ps1    La même chose pour le zip Windows (GitHub)
│   └── generer-licences.mjs       Refait les listes de licences (après un changement de bibliothèques)
│
├── packaging/                     CE QUI EST LIVRÉ AVEC LE PROGRAMME (section 12)
│   ├── LISEZMOI.md                Le mode d'emploi joint au zip, écrit pour quelqu'un qui débute
│   ├── windows/                   Les scripts du zip Windows
│   │   ├── Installer Penderie.cmd     Double-clic : lance setup.ps1
│   │   ├── Desinstaller Penderie.cmd  Double-clic : lance uninstall.ps1
│   │   ├── setup.ps1                  L'installation : copie, raccourcis, Paramètres > Applications
│   │   └── uninstall.ps1              La désinstallation : retire ce que setup.ps1 a créé, garde les données
│   ├── macos/                     Les scripts du zip Mac
│   │   ├── Installer Penderie.command     Double-clic : copie Penderie dans Applications
│   │   └── Desinstaller Penderie.command  Double-clic : retire Penderie, garde les données
│   └── licences/                  Les licences des bibliothèques utilisées (section 10)
│       ├── about.toml                 Les réglages de cargo-about (licences acceptées)
│       ├── bibliotheques-rust-windows.txt  (et -macos, -linux) les bibliothèques Rust de chaque système
│       ├── bibliotheques-javascript.txt    Les bibliothèques JavaScript embarquées dans l'interface
│       ├── microsoft-webview2-sdk.txt      La licence du chargeur WebView2 de Microsoft (Windows)
│       └── empreinte-des-dependances.txt   Permet de savoir si les listes sont à jour
│
├── livraison/                     (créé par les scripts fabriquer-zip, ignoré par Git) : le zip à donner
├── node_modules/                  (créé par npm install, ignoré par Git)
└── dist/                          (créé par Vite, ignoré par Git)
```

Les dossiers entre parenthèses sont **produits automatiquement** : on peut les supprimer sans risque, ils seront recréés.

Tes **données** (la base et les photos) et leurs sauvegardes ne sont **pas** dans le dossier du projet : elles sont dans le dossier d'application de ton compte (sections 4 et 8). Le code et les données sont bien séparés.

---

## 10. La compilation

### Du code source à l'exécutable

Le **code source**, c'est la recette : du texte lisible par un humain. Le processeur, lui, ne comprend que des instructions très simples, écrites en binaire (des 0 et des 1). Le **compilateur** est le traducteur qui transforme la recette en ces instructions. Le résultat est un **exécutable** (sous Windows, un fichier `.exe`).

Dans Penderie, il y a deux traductions :

```mermaid
flowchart LR
    TS["src/ : Svelte + TypeScript + CSS"] -- "Vite" --> DIST["dist/ : JavaScript + CSS + polices"]
    RS["src-tauri/src/ : Rust"] -- "Cargo + rustc" --> EXE["penderie.exe"]
    DIST -- "embarqué dans" --> EXE
```

1. **Vite** traduit les fichiers `.svelte` et TypeScript en JavaScript et CSS ordinaires, et les range dans `dist/`. (On parle plutôt de « transpilation » : on traduit d'un langage vers un autre langage de même niveau.)
2. **Cargo** (avec le compilateur `rustc`) traduit le Rust en instructions pour le processeur, et range le contenu de `dist/` **à l'intérieur** de l'exécutable.

### Pourquoi compiler une fois par système ?

Un exécutable Windows ne fonctionne pas sur Mac, et inversement, pour trois raisons :

- **Le processeur** : la plupart des PC ont un processeur Intel ou AMD (architecture `x86_64`) ; les Mac récents ont une puce Apple (architecture `ARM64`). Ils ne parlent pas le même « langage machine ».
- **Le format du fichier** : `.exe` sous Windows, application `.app` sous macOS, format ELF sous Linux.
- **Les bibliothèques du système** : créer une fenêtre ne se demande pas de la même façon à Windows et à macOS.

C'est comme une prise électrique : le même appareil, mais une prise différente selon le pays. Pour le Mac, Penderie est un programme **universel** : deux versions (Intel et puce Apple) collées dans un seul fichier, et le Mac choisit la bonne au lancement.

Comme tu n'as pas de Mac, la version Mac est fabriquée par **GitHub Actions** : un Mac prêté par GitHub, qui compile le projet à la demande (fin de cette section, et section 13).

### Les commandes à connaître

| Commande | Où la taper | Ce qu'elle fait |
|---|---|---|
| `npm install` | dossier du projet | Télécharge les outils de l'interface dans `node_modules/` (une fois, puis quand `package.json` change) |
| `npm run tauri dev` | dossier du projet | Lance l'application en mode développement |
| `npm run check` | dossier du projet | Vérifie le TypeScript et les fichiers Svelte, sans lancer l'application |
| `cargo test` | dossier `src-tauri` | Lance les tests automatiques du cœur Rust |
| `cargo clippy` | dossier `src-tauri` | Relit le code Rust et signale les maladresses, comme un correcteur de style |
| `cargo fmt` | dossier `src-tauri` | Remet en forme le code Rust (retraits, espaces) selon les règles communes |
| `outils\fabriquer-zip-windows.cmd` | double-clic dans l'Explorateur | Fabrique la version finale et le zip Windows (voir plus bas) |
| `node outils/generer-licences.mjs` | dossier du projet | Refait les listes de licences, après l'ajout ou la mise à jour d'une bibliothèque (voir plus bas) |

### Les tests automatiques

Un **test** est un petit programme qui vérifie qu'un autre morceau de programme fait bien ce qu'on attend. Exemple réel, dans `src-tauri/src/network_guard.rs` :

```rust
#[test]
fn refuse_internet() {
    assert!(!check("https://example.com/"));          // un site web : refusé
    assert!(!check("https://fonts.googleapis.com/css")); // Google Fonts : refusé
}
```

`assert!` veut dire « je certifie que… ». Si ce n'est pas vrai, le test échoue et `cargo test` le signale en rouge.

Un autre exemple (un peu raccourci), dans `src-tauri/src/outfits.rs` : on vérifie que noter une tenue « portée » met à jour le compteur de chacune de ses pièces, et qu'un deuxième clic le même jour ne compte rien de plus.

```rust
#[test]
fn porter_une_tenue_met_a_jour_les_compteurs() {
    let connection = db::open_in_memory().unwrap();   // une base temporaire, en mémoire
    let ids = [
        garment(&connection, "Blazer", "outerwear"),
        garment(&connection, "Pull", "top"),
        garment(&connection, "Jean", "bottom"),
        garment(&connection, "Bottines", "shoes"),
    ];
    let change = add_to_calendar(&connection, photos(), &ids, TODAY, true, TODAY).unwrap();
    assert_eq!(change.counters_changed, 4);            // assert_eq! : « je certifie que les deux sont égaux »
    for id in ids {
        assert_eq!(worn(&connection, id), (1, Some(TODAY.to_string())));  // porté 1 fois, aujourd'hui
    }

    // Deuxième clic le même jour : rien ne change, rien n'est compté deux fois.
    let again = add_to_calendar(&connection, photos(), &ids, TODAY, true, TODAY).unwrap();
    assert!(again.unchanged);
    assert_eq!(worn(&connection, ids[0]).0, 1);
}
```

`TODAY` est une date fixe (« 2026-12-14 ») choisie par le test : il donne le même résultat quel que soit le jour où tu le lances.

Les tests de la base travaillent sur une **base temporaire, en mémoire** (`open_in_memory`), qui disparaît à la fin du test : ils ne touchent jamais à tes vraies données.

Il y a **115 tests** depuis l'étape 8 (114 aux étapes 6 et 7, 93 à l'étape 5, 71 à l'étape 4, 48 à l'étape 3, 23 à l'étape 2). Leurs noms sont des phrases en français, pour être lisibles dans le résultat :

```text
test archive::tests::accepte_un_zip_fait_a_la_main ... ok
test archive::tests::ecrit_puis_relit_une_archive ... ok
test archive::tests::ignore_les_chemins_pieges ... ok
test archive::tests::reconnait_les_noms_de_photos ... ok
test archive::tests::refuse_les_zips_inutilisables ... ok
test backups::tests::departage_deux_sauvegardes_de_la_meme_minute ... ok
test backups::tests::garde_les_n_dernieres_sauvegardes_automatiques ... ok
test backups::tests::nomme_et_reconnait_les_sauvegardes ... ok
test backups::tests::sauvegarde_automatique_au_demarrage ... ok
test backups::tests::une_sauvegarde_automatique_par_jour ... ok
test colors::tests::la_palette_est_valide ... ok
test colors::tests::reconnait_les_codes_couleur ... ok
test dates::tests::la_date_du_jour_est_au_bon_format ... ok
test dates::tests::reconnait_les_vraies_dates ... ok
test db::tests::refuse_une_base_venue_du_futur ... ok
test db::tests::rouvrir_la_base_ne_rejoue_pas_les_migrations ... ok
test db::tests::une_ancienne_base_est_mise_a_jour_sans_perte ... ok
test db::tests::une_base_de_l_etape_4_recoit_la_galerie ... ok
test db::tests::une_base_neuve_recoit_toutes_les_migrations ... ok
test db::tests::une_tenue_n_a_qu_un_vetement_par_emplacement ... ok
test export::tests::ajoute_l_extension_png ... ok
test export::tests::ecrit_l_image_en_entier ... ok
test export::tests::envoie_seulement_les_photos_du_dossier ... ok
test export::tests::propose_un_nom_de_fichier ... ok
test export::tests::reconnait_une_image_png ... ok
test garments::tests::compte_les_jours_portes ... ok
test garments::tests::creer_puis_relire_une_fiche ... ok
test garments::tests::la_recherche_ignore_accents_et_majuscules ... ok
test garments::tests::modifier_une_fiche ... ok
test garments::tests::ne_supprime_jamais_hors_du_dossier_photos ... ok
test garments::tests::refuse_une_fiche_incomplete ... ok
test garments::tests::supprimer_efface_aussi_historique_et_photo ... ok
test looks::tests::deux_looks_devenus_identiques_fusionnent ... ok
test looks::tests::enregistrer_un_look_une_seule_fois ... ok
test looks::tests::lit_la_taille_des_photos ... ok
test looks::tests::modifier_un_look ... ok
test looks::tests::porte_n_fois_d_apres_le_planning ... ok
test looks::tests::refuse_les_looks_invalides ... ok
test looks::tests::retirer_un_look_garde_le_planning ... ok
test looks::tests::supprimer_un_vetement_le_retire_du_look ... ok
test looks::tests::un_look_garde_sa_tenue_hors_du_planning ... ok
test looks::tests::un_look_rejoint_la_tenue_gardee ... ok
test macos_menu::tests::le_menu_se_branche_sur_tauri ... ok
test moodboards::tests::choisir_les_looks_d_un_moodboard ... ok
test moodboards::tests::creer_renommer_et_supprimer ... ok
test network_guard::tests::accepte_les_adresses_de_l_application ... ok
test network_guard::tests::refuse_internet ... ok
test network_guard::tests::serveur_de_dev_seulement_sur_le_port_1420 ... ok
test outfits::tests::annuler_garde_les_pieces_d_une_autre_tenue_du_jour ... ok
test outfits::tests::annuler_garde_un_jour_note_sans_tenue ... ok
test outfits::tests::le_planning_d_une_periode ... ok
test outfits::tests::marquer_puis_annuler_portee ... ok
test outfits::tests::porter_une_tenue_met_a_jour_les_compteurs ... ok
test outfits::tests::prevue_puis_portee_reutilise_la_meme_entree ... ok
test outfits::tests::refuse_les_tenues_et_les_dates_impossibles ... ok
test outfits::tests::retirer_du_planning_oublie_la_tenue ... ok
test outfits::tests::supprimer_un_vetement_range_les_tenues ... ok
test outfits::tests::une_combinaison_n_est_enregistree_qu_une_fois ... ok
test random::tests::les_tirages_couvrent_toutes_les_valeurs ... ok
test random::tests::meme_graine_meme_suite ... ok
test restore::tests::annuler_ne_change_rien ... ok
test restore::tests::importer_remplace_les_donnees_et_garde_une_copie ... ok
test restore::tests::refuse_les_bases_inutilisables ... ok
test restore::tests::repare_un_import_interrompu ... ok
test restore::tests::restaure_quand_la_base_est_abimee ... ok
test restore::tests::une_ancienne_sauvegarde_est_mise_a_jour ... ok
test restore::tests::une_version_trop_ancienne_de_l_application_ne_propose_pas_de_restaurer ... ok
test samples::tests::charge_les_exemples_une_seule_fois ... ok
test samples::tests::les_compteurs_des_exemples_sont_justes ... ok
test samples::tests::les_images_d_exemple_sont_remplacees_une_fois ... ok
test samples::tests::les_looks_d_exemple ... ok
test samples::tests::premier_lancement_une_seule_fois ... ok
test samples::tests::retirer_les_exemples_ne_touche_pas_aux_vrais_vetements ... ok
test samples::tests::retirer_les_exemples_retire_leurs_looks ... ok
test samples::tests::une_garde_robe_de_l_etape_4_recoit_les_looks_d_exemple ... ok
test scan::color::tests::convertit_en_lab_et_retour ... ok
test scan::color::tests::fonctionne_meme_sans_masque_utile ... ok
test scan::color::tests::ignore_le_fond_et_les_petits_details ... ok
test scan::color::tests::les_ombres_ne_changent_pas_la_couleur ... ok
test scan::color::tests::retrouve_chaque_couleur_de_la_palette ... ok
test scan::cutout::tests::detoure_un_objet_sombre_sur_fond_clair ... ok
test scan::cutout::tests::efface_les_petites_taches_mais_garde_les_paires ... ok
test scan::cutout::tests::la_courbe_en_s_tranche_net ... ok
test scan::cutout::tests::retire_la_teinte_du_fond_sur_le_contour ... ok
test scan::photo::tests::explique_les_formats_refuses ... ok
test scan::photo::tests::garde_la_transparence_d_une_image_deja_detouree ... ok
test scan::photo::tests::garde_une_petite_photo_telle_quelle ... ok
test scan::photo::tests::ignore_une_transparence_inutile ... ok
test scan::photo::tests::lit_un_png_et_le_reduit ... ok
test scan::photo::tests::refuse_une_photo_abimee_ou_trop_petite ... ok
test scan::photo::tests::remet_la_photo_a_l_endroit ... ok
test scan::tests::analyse_une_photo_de_bout_en_bout ... ok
test scan::tests::enregistre_la_photo_et_la_fiche ... ok
test scan::tests::envoie_photo_et_masque_ensemble ... ok
test scan::tests::garde_au_plus_trois_brouillons ... ok
test scan::tests::recadre_autour_du_vetement ... ok
test scan::tests::reduit_les_grandes_images ... ok
test scan::tests::refuse_un_detourage_vide ... ok
test scan::tests::verifie_la_taille_du_masque_retouche ... ok
test settings::tests::enregistre_et_relit_le_theme ... ok
test settings::tests::refuse_les_reglages_inconnus ... ok
test settings::tests::reglages_des_sauvegardes ... ok
test stats::tests::les_plus_et_les_moins_portees ... ok
test stats::tests::pas_portees_depuis_x_mois ... ok
test stats::tests::repartition_par_categorie_et_par_couleur ... ok
test suggestions::tests::les_suggestions_partent_des_pieces_delaissees ... ok
test suggestions::tests::pas_de_suggestion_sans_haut_ni_bas ... ok
test suggestions::tests::surprends_moi_change_la_tenue_quand_c_est_possible ... ok
test suggestions::tests::surprends_moi_garde_ce_qui_est_verrouille ... ok
test suggestions::tests::surprends_moi_respecte_la_saison ... ok
test suggestions::tests::un_vetement_sans_saison_va_avec_toutes ... ok
test suggestions::tests::verifie_le_nom_de_la_saison ... ok
test text::tests::fabrique_des_noms_de_fichiers_sages ... ok
test text::tests::laisse_le_reste_intact ... ok
test text::tests::retire_accents_et_majuscules ... ok

test result: ok. 115 passed; 0 failed
```

(Dans ton Terminal, l'ordre peut changer d'une fois à l'autre : les tests tournent en même temps.)

Un test un peu spécial, `detoure_un_objet_sombre_sur_fond_clair` (dans `src-tauri/src/scan/cutout.rs`), fait tourner le **vrai modèle** de détourage sur une image fabriquée par le test lui-même : un disque bleu marine sur un fond beige. Il vérifie que le centre est gardé et que les coins sont retirés. Les tests de la numérisation n'utilisent aucune photo du disque : chaque test dessine ses propres images.

Les tests de « Surprends-moi » (dans `src-tauri/src/suggestions.rs`) choisissent leur **graine** (section 6) : le « hasard » y est le même à chaque lancement, donc le résultat aussi. `surprends_moi_respecte_la_saison` essaie ainsi 200 graines, et vérifie qu'aucune ne glisse dans une tenue d'été un vêtement qui ne se porte pas l'été (le manteau, le pull, les bottines…).

Les tests de l'export (dans `src-tauri/src/export.rs`) écrivent de vrais fichiers, dans un dossier temporaire qu'ils effacent ensuite. `ecrit_l_image_en_entier` vérifie qu'aucun fichier temporaire ne traîne après l'écriture, et qu'un dossier disparu donne un message clair. `envoie_seulement_les_photos_du_dossier` vérifie qu'une fiche trafiquée (« ../penderie.db » à la place du nom d'une photo) ne permet pas de lire un autre fichier que les photos.

Les tests des sauvegardes et de l'import (dans `archive.rs`, `backups.rs` et `restore.rs`, section 8) fabriquent eux aussi de vrais dossiers `data/`, de vraies sauvegardes et de vrais zips, dans un dossier temporaire. `ignore_les_chemins_pieges` construit un zip piégé (des fichiers nommés `../evil.png`, `/etc/evil.png`, `CON.png`, `script.exe`…) et vérifie que seule la vraie photo est décompressée, et que rien n'est écrit hors du dossier d'import. `une_sauvegarde_automatique_par_jour` vérifie la règle « une par jour » avec des dates fixes, et `garde_les_n_dernieres_sauvegardes_automatiques` que seules les automatiques sont effacées. `importer_remplace_les_donnees_et_garde_une_copie` suit un import de bout en bout : rien ne change avant la confirmation, puis les vêtements du zip sont en place, le thème de l'ordinateur est gardé, et la sauvegarde « avant-import » existe. `repare_un_import_interrompu` simule une coupure de courant entre les deux renommages. Les tests des statistiques (`stats.rs`) créent une petite garde-robe aux jours portés choisis, et comparent chaque classement à la réponse attendue.

Le menu du Mac (`macos_menu.rs`, section 3) n'est branché que sur Mac, mais il est compilé partout : `le_menu_se_branche_sur_tauri` vérifie, sous Windows et Linux aussi, que sa fonction a bien la forme attendue par Tauri. Une faute dans ce fichier se voit donc tout de suite, sans attendre le Mac de GitHub.

### Bon à savoir

- **La première compilation est longue** (une dizaine de minutes depuis l'étape 3) : Cargo compile environ 300 bibliothèques (301 mesurées par GitHub pour la version Windows), dont **tract**, le moteur du détourage, qui est grosse. Les suivantes ne recompilent que ce qui a changé (une demi-minute environ).
- Le dossier `src-tauri/target/` peut peser **plusieurs Go**. Pour le vider : `cargo clean` dans `src-tauri` (il sera recréé à la prochaine compilation).
- **Debug ou release ?** En mode développement, Rust compile vite mais produit un programme plus lent (« debug »). La version finale est compilée avec toutes les optimisations (« release ») : plus long à fabriquer, plus rapide à l'usage.

### Un mode développement assez rapide pour détourer

Sans optimisation, le détourage serait pénible à tester : sur une photo de 12 millions de pixels, il fallait 3 secondes pour l'analyse et plus de 4 secondes pour enregistrer l'image. Deux réglages de `src-tauri/Cargo.toml` règlent ça :

```toml
[profile.dev]
opt-level = 1              # notre code : un peu optimisé, la compilation reste rapide

[profile.dev.package."*"]
opt-level = 3              # les bibliothèques (images, tract…) : optimisées au maximum
debug = false              # sans informations de débogage : exécutable de 150 Mo au lieu de près de 1 Go
```

Les bibliothèques ne sont compilées qu'une fois : les optimiser ne ralentit que la toute première compilation. Résultat, sur la même photo : environ 1,5 seconde pour l'analyse et 0,4 seconde pour l'enregistrement en mode développement, et environ 1 seconde au total dans la version finale.

### La version finale et le zip Windows (étape 7)

Pour donner Penderie à quelqu'un, il faut la **version finale** : compilée en mode *release* (optimisée), avec l'interface rangée à l'intérieur de l'exécutable. Sur ton PC, un **double-clic sur `outils\fabriquer-zip-windows.cmd`** s'occupe de tout. Ce petit fichier lance le script `outils\fabriquer-zip-windows.ps1`, qui :

1. **vérifie** les outils (Node.js, npm, Cargo), le numéro de version (le même dans `tauri.conf.json`, `package.json` et `Cargo.toml`), l'encodage des scripts livrés (section 12) et les listes de licences (voir plus bas) ;
2. **installe** les bibliothèques JavaScript si le dossier `node_modules` manque (`npm ci`, qui reprend exactement les versions de `package-lock.json`) ;
3. **compile** avec `tauri build --no-bundle` : Vite prépare l'interface (`npm run build`), puis Cargo compile le Rust en mode release. `--no-bundle` veut dire « pas d'installateur, seulement le programme » : `src-tauri\target\release\penderie.exe`. Le script vérifie ensuite que la version inscrite dans le programme est la bonne ;
4. **rassemble** les fichiers à livrer dans `livraison\Penderie-0.9.0-windows-x64\` ;
5. **fabrique** `livraison\Penderie-0.9.0-windows-x64.zip`, puis affiche sa taille et son **empreinte SHA-256**.

La première fois, la compilation release prend **10 minutes ou plus** : c'est une compilation à part, qui ne réutilise pas celle du mode développement. Les fois suivantes, seul ce qui a changé est recompilé. Le dossier `livraison\` est ignoré par Git (`.gitignore`) : on le refabrique quand on veut.

Le zip contient 13 fichiers :

| Dans le zip | D'où il vient | À quoi il sert |
|---|---|---|
| `Penderie.exe` | `src-tauri\target\release\penderie.exe` | Le programme |
| `Installer Penderie.cmd` | `packaging\windows\` | Double-clic : installe Penderie (section 12) |
| `Desinstaller Penderie.cmd` | `packaging\windows\` | Double-clic : désinstalle Penderie |
| `setup.ps1` et `uninstall.ps1` | `packaging\windows\` | Les scripts qui font le travail, commentés ligne par ligne |
| `LISEZMOI.md` | `packaging\` | Le mode d'emploi, pour une personne qui ne connaît pas l'informatique |
| `licences\bibliotheques-rust.txt` | `packaging\licences\bibliotheques-rust-windows.txt` | Les licences des bibliothèques Rust compilées dans le programme |
| `licences\bibliotheques-javascript.txt` | `packaging\licences\` | Celles des bibliothèques JavaScript de l'interface |
| `licences\microsoft-webview2-sdk.txt` | `packaging\licences\` | Celle du chargeur WebView2 de Microsoft (voir plus bas) |
| `licences\police-inter-OFL.txt`, `licences\police-space-grotesk-OFL.txt` | `src\assets\fonts\` | Celles des polices |
| `licences\modele-u2netp-Apache-2.0.txt`, `licences\modele-u2netp-LISEZMOI.md` | `src-tauri\models\` | Celle du modèle de détourage, avec ses auteurs |

Quelques choix :

- **Les fichiers sont à la racine du zip**, sans dossier autour : « Extraire tout » crée déjà un dossier du nom du zip. Un dossier de plus obligerait à le chercher.
- **Les noms de fichiers n'ont pas d'accents** (« Desinstaller ») : certains outils de décompression abîment les accents des noms.
- **Le zip est fabriqué avec la bibliothèque de compression de .NET**, fournie avec Windows, et chaque chemin y est écrit avec `/`, comme le veut le format zip. La commande toute faite `Compress-Archive` de Windows PowerShell 5.1 écrit des `\` : sur un Mac, `licences\bibliotheques-rust.txt` deviendrait un fichier au nom bizarre au lieu d'un fichier rangé dans un dossier.
- **L'empreinte SHA-256** est un long nombre (64 caractères) calculé à partir de chaque octet du zip. Si tu la notes, tu pourras vérifier plus tard qu'un zip est bien celui que tu as fabriqué : le moindre octet changé donne une empreinte complètement différente. Elle change à chaque fabrication, même sans modification du code, car le zip contient aussi la date de chaque fichier.

### Ce que contient `Penderie.exe`

Le programme pèse **une cinquantaine de Mo** (le zip, compressé, 17 Mo). C'est beaucoup pour une application, mais tout est dedans : l'interface, le moteur de base de données SQLite, les décodeurs d'images, le moteur de détourage tract et son modèle (4,6 Mo), et le **chargeur de WebView2**, un petit morceau de code fourni par Microsoft qui trouve le WebView2 de Windows et l'ouvre. Il n'y a **aucun fichier à livrer à côté** du `.exe`, et rien n'est téléchargé au lancement.

En revanche, le WebView2 lui-même (le moteur d'affichage, qui pèse plus de 100 Mo) n'est **pas** dans le zip : il est déjà installé sur Windows 10 et 11, et Microsoft le met à jour tout seul, comme le navigateur Edge. Le script d'installation vérifie qu'il est là.

Tauri inscrit aussi dans le programme des **informations** que Windows affiche : clic droit sur `Penderie.exe`, **Propriétés**, onglet **Détails** : description (« Penderie »), version (0.9.0), nom du produit, copyright. Le script d'installation y lit la version, pour savoir si c'est une mise à jour (section 12).

Le programme n'est **ni compressé, ni brouillé, ni signé** : il est livré tel que le compilateur le produit. La section 11 explique pourquoi.

> **Sous Windows, la compilation utilise aussi `ml64.exe`.** La bibliothèque de calcul de tract contient des morceaux écrits en *assembleur* (le langage du processeur, à peine plus lisible que du binaire), pour que le détourage aille vite. Pour les traduire, Cargo appelle `ml64.exe`, l'assembleur de Microsoft, fourni avec les outils C++ (déjà installés pour le mode développement). Si la compilation s'arrête sur « Could not find ml64.exe », c'est que ces outils sont incomplets : voir `docs/INSTALLER_LES_OUTILS_WINDOWS.md`.

### Les licences jointes au zip

Penderie utilise près de 300 bibliothèques écrites par d'autres. Leurs **licences** (section 15, glossaire) permettent de les utiliser et de les redistribuer gratuitement, à une condition : **joindre leur texte** au programme qu'on distribue. C'est le rôle du dossier `licences` du zip.

Écrire cette liste à la main serait impossible sans oubli. Deux outils la fabriquent :

- **cargo-about** lit `Cargo.lock` et rassemble la licence de chaque bibliothèque Rust **vraiment compilée** pour le système visé : la liste de Windows n'est pas celle du Mac (la fenêtre, par exemple, ne se demande pas avec les mêmes bibliothèques). Le fichier `packaging/licences/about.toml` dit quelles licences sont acceptées (MIT, Apache 2.0, BSD…) : une bibliothèque sous une autre licence arrêterait la génération, le temps de vérifier qu'on a le droit de la livrer.
- Pour le JavaScript, le script fait **une compilation de l'interface en mémoire** (avec Vite) et note les bibliothèques qui finissent vraiment dans le programme : seulement **2** (`svelte` et `@tauri-apps/api`) sur plus de 100 installées dans `node_modules`. Les autres sont des outils qui servent à fabriquer, pas à faire tourner.

Les deux sont lancés par **`node outils/generer-licences.mjs`** (une minute environ, à lancer dans le dossier du projet). Il faut avoir installé cargo-about une fois : `cargo install cargo-about --locked --features cli`. On le relance après avoir ajouté ou mis à jour une bibliothèque (une nouvelle ligne dans `Cargo.toml` ou `package.json`, un `cargo update`…).

Pour ne pas l'oublier, le script range une **empreinte** de la liste des bibliothèques et de leurs versions dans `packaging/licences/empreinte-des-dependances.txt`. `node outils/generer-licences.mjs --check` recalcule cette empreinte, sans rien écrire, et dit si les listes sont « à jour ». Le script de fabrication du zip fait cette vérification et t'avertit (en jaune) si ce n'est pas le cas ; il fabrique quand même le zip.

La licence du **chargeur WebView2** (`microsoft-webview2-sdk.txt`) est à part : ce morceau de code de Microsoft est compilé dans `Penderie.exe` sous Windows, et sa licence (de type BSD) demande, elle aussi, que son texte accompagne le programme.

### Vérifier sans Windows : la compilation croisée

Le projet a été préparé sur un ordinateur Linux, sans Windows. Pour vérifier quand même la version Windows avant tes essais, Rust sait faire une **compilation croisée** : fabriquer, sous Linux, un `.exe` pour Windows. Ce `.exe` d'essai a permis de vérifier que tout compile, que les informations de Propriétés > Détails sont bien inscrites, et de fabriquer un vrai zip pour tester les scripts (section 12). Il n'est pas livré : la version que tu donneras est celle que tu compiles sur ton PC, avec les outils de Microsoft.

Depuis l'étape 8, un Windows de GitHub fabrique aussi le zip Windows, avec le même script, et l'essaie pour de vrai (section 13). C'est un bonus : ton PC reste la référence.

### La version Mac : un programme universel (étape 8)

Sans Mac, impossible de compiler la version Mac chez toi : Apple ne fournit ses outils (le « SDK » de macOS, le compilateur, les outils de signature) que sur Mac. C'est donc un **Mac prêté par GitHub** qui la fabrique, quand tu le demandes (section 13). Il lance le script `outils/fabriquer-zip-macos.sh`, le cousin de `fabriquer-zip-windows.ps1` :

1. **vérifie** les outils, le numéro de version, les deux scripts livrés (fins de ligne Unix, droit d'exécution, section 12) et les listes de licences ;
2. **prépare** les bibliothèques JavaScript (`npm ci`) et les deux **cibles** de Rust : `aarch64-apple-darwin` (puce Apple) et `x86_64-apple-darwin` (Intel) ;
3. **compile** avec `tauri build --target universal-apple-darwin --bundles app` : le Rust est compilé **deux fois**, une par processeur, puis l'outil `lipo` d'Apple colle les deux programmes en un seul, « universel ». Tauri range le tout dans `Penderie.app` et le **signe ad hoc** (section 11) ;
4. **vérifie** le programme : les deux processeurs sont là (`lipo -archs`), chacun demande macOS 11 au minimum (`otool`), la signature est intacte (`codesign --verify`), et le `Info.plist` contient la bonne version, l'identifiant, le texte de la caméra et la langue française ;
5. **rassemble** les fichiers à livrer dans `livraison/Penderie-0.9.0-macos/` ;
6. **fabrique** `livraison/Penderie-0.9.0-macos.zip`, le rouvre ailleurs pour vérifier que les droits et la signature ont survécu, puis affiche sa taille et son empreinte SHA-256.

Sur Mac, une application n'est pas un fichier mais un **dossier** qui se présente comme un fichier (un « paquet », *bundle*) : le Finder affiche `Penderie.app` comme une seule icône. Dedans :

| Dans `Penderie.app` | Ce que c'est |
|---|---|
| `Contents/Info.plist` | La fiche d'identité : nom, version, identifiant, version minimale de macOS, texte de la caméra (section 3) |
| `Contents/MacOS/penderie` | Le programme universel (les deux versions collées) |
| `Contents/Resources/icon.icns` | L'icône, à toutes les tailles |
| `Contents/_CodeSignature/CodeResources` | La signature ad hoc : l'empreinte de chaque fichier du paquet. Le moindre fichier modifié la casse |

Le zip Mac contient :

| Dans le zip | D'où il vient | À quoi il sert |
|---|---|---|
| `Penderie.app` | compilé par `tauri build` | Le programme |
| `Installer Penderie.command` | `packaging/macos/` | Double-clic : installe Penderie (section 12) |
| `Desinstaller Penderie.command` | `packaging/macos/` | Double-clic : désinstalle Penderie |
| `LISEZMOI.md` | `packaging/` | Le même mode d'emploi que sous Windows ; la partie Mac vient en premier |
| `licences/…` | comme sous Windows | Les mêmes licences, avec la liste des bibliothèques Rust **du Mac** (et sans celle de WebView2, qui n'existe pas sur Mac) |

Quelques choix :

- **Le zip est fabriqué par `ditto`**, l'outil de copie d'Apple, qui **garde les droits d'exécution** : un fichier zip peut noter, pour chaque fichier, s'il a le droit d'être lancé comme un programme. Sans ce droit, ni `Penderie.app` ni les scripts ne s'ouvriraient. C'est aussi pourquoi il ne faut **jamais ouvrir puis recompresser le zip Mac sous Windows** : Windows ne connaît pas ce droit et le perdrait.
- **Les fichiers sont à la racine du zip**, comme sous Windows : en l'ouvrant, le Mac crée un dossier du nom du zip.
- **macOS 11 au minimum** : c'est la première version qui fonctionne sur les Mac à puce Apple, et son moteur Safari (une fois macOS 11 à jour) connaît tout ce que l'interface utilise (section 3). Les Mac Intel de plus de 10 ans, qui ne peuvent pas aller au-delà de macOS 10.15, ne sont pas pris en charge.
- **Le programme pèse le double** de celui de Windows : il contient deux programmes complets, un par processeur. `Penderie.app` fait environ 124 Mo ; le zip, compressé, environ 37 Mo. Sur le Mac de GitHub, la compilation prend un quart d'heure (9 minutes pour la première version, 6 pour la seconde).

Après la fabrication, GitHub **essaie le zip** sur trois Mac différents (puce Apple sous macOS 15, Intel sous macOS 15, puce Apple sous le macOS le plus récent), avec `outils/essayer-zip-macos.sh` : il ouvre le zip, pose la « marque internet » comme l'aurait fait Safari, lance Installer Penderie, vérifie que Penderie est dans Applications sans marque internet, l'ouvre, attend que la base de données et la sauvegarde automatique soient créées, prend une **capture d'écran**, la ferme, lance Desinstaller Penderie, et vérifie que tout est parti sauf les données. Ces Mac n'ont ni caméra ni personne pour cliquer : la webcam et le passage par « Ouvrir quand même » restent à essayer sur le vrai Mac.

---

## 11. La sécurité

Les quatre verrous anti-internet sont décrits dans la section 3. Cette section rassemble ce que chaque étape ajoute pour protéger tes données, puis ce qui se passe quand on **donne** l'application à quelqu'un (étape 7) : la **signature de code**, **SmartScreen**, la **marque internet**, les **faux positifs des antivirus**, et pourquoi l'installation ne demande **jamais** les droits administrateur. Puis la même chose sur Mac (étape 8) : **Gatekeeper**, l'équivalent de SmartScreen, la **signature ad hoc**, et ce que font (et ne font pas) les ordinateurs de **GitHub**.

### Ce que l'étape 2 ajoute

- **Les photos** : l'interface ne peut afficher que les images du dossier `data/photos/` (adresse `asset`, section 3), rien d'autre sur le disque.
- **Rust vérifie tout** ce que l'interface envoie avant d'écrire dans la base, et n'utilise que des requêtes paramétrées : pas d'injection SQL possible (section 4).
- **Suppression prudente** : Rust n'efface un fichier photo que si son nom est un simple nom de fichier (sans `/`, `\` ni `..`), donc uniquement dans `data/photos/`. Un test le vérifie : `ne_supprime_jamais_hors_du_dossier_photos`.
- **Un problème au démarrage** (base abîmée, disque plein, données créées par une version plus récente) ne ferme pas l'application sans explication : elle affiche l'écran « Penderie n'a pas pu ouvrir tes données », avec le message, le chemin du dossier, et **sans modifier** tes fichiers.

### Ce que l'étape 3 ajoute

- **La caméra, et rien d'autre** : quand la WebView demande une autorisation, le code Rust (`on_permission_request` dans `src-tauri/src/lib.rs`) n'accepte que la caméra. Micro, localisation, notifications, lecture du presse-papiers, capture de l'écran… sont refusés. La caméra ne s'allume que pendant que la fenêtre « Webcam » est ouverte.
- **Le réseau reste fermé** : la CSP n'a pas changé d'une lettre. Le modèle de détourage est **dans** l'exécutable : rien n'est téléchargé, ni à l'installation, ni au lancement.
- **Les photos sont lues avec méfiance** : format vérifié d'après le contenu du fichier (pas d'après son nom), 50 Mo et 20 000 pixels de côté au plus. Une image piégée qui se « décompresserait » en plusieurs gigaoctets est refusée avant d'être décodée.
- **Rien n'est écrit avant « Enregistrer »**, et un fichier existant n'est jamais écrasé. Le nom du fichier est fabriqué par Penderie à partir du nom du vêtement (lettres, chiffres et tirets seulement) : le nom d'origine, qui pourrait contenir n'importe quoi, n'est jamais utilisé.
- **Les métadonnées ne sont pas recopiées** : une photo de téléphone contient souvent des informations cachées (les données EXIF : modèle du téléphone, date, parfois la **position GPS** de la prise de vue). Penderie fabrique un nouveau PNG avec les seuls pixels : ces informations ne finissent ni dans `data/photos/`, ni dans un futur export.
- **Glisser-déposer** : la page reçoit le **contenu** des fichiers déposés, jamais leur chemin sur le disque.

### Ce que l'étape 4 ajoute

- **Toujours aucun réseau** : pas de météo, elle viendrait d'internet. Les suggestions se contentent de la saison et de ton historique. La CSP n'a pas changé.
- **Rust revérifie chaque tenue** avant de l'écrire : vêtements existants, un seul par emplacement, 4 accessoires au plus, vraie date au format `AAAA-MM-JJ`, pas de tenue « portée » dans le futur ni « prévue » dans le passé, saison connue. La base elle-même refuse un deuxième haut dans une tenue (test `une_tenue_n_a_qu_un_vetement_par_emplacement`).
- **Annuler n'efface que ce que la tenue a ajouté** : un jour « porté » noté autrement reste en place (colonne `from_outfit`, test `annuler_garde_un_jour_note_sans_tenue`).
- **Une confirmation avant de toucher aux compteurs** : retirer du planning une tenue portée demande ton accord.
- **Le générateur de hasard ne sert qu'à choisir des vêtements** : il n'est pas fait pour des secrets, et Penderie n'en a pas.

### Ce que l'étape 5 ajoute

- **Aucune permission en plus pour la page** : la fenêtre « Enregistrer sous » est ouverte par Rust (bibliothèque **rfd**), pas par l'interface. `capabilities/default.json` n'accorde toujours que `core:default` : la page n'a ni module « fichiers », ni module « boîtes de dialogue ». Elle n'apprend jamais un chemin du disque : elle reçoit seulement le nom du fichier écrit, pour le message.
- **Penderie n'écrit qu'à l'endroit que tu as choisi**, et rien d'autre : pas de copie cachée, pas de dossier « exports » créé dans ton dos.
- **Rust vérifie l'image avant de l'écrire** : elle doit commencer par la **signature** d'un PNG (les 8 octets par lesquels commence tout fichier PNG) et peser 40 Mo au plus. Un message envoyé par une page détournée ne pourrait donc pas écrire n'importe quel fichier.
- **Seules les photos du dossier `data/photos/`** peuvent être envoyées à la page pour dessiner une image (test `envoie_seulement_les_photos_du_dossier`).
- **La CSP n'a pas changé** : les adresses `blob:` y étaient déjà permises, pour les images seulement.
- **Pas de partage direct** : pas de bouton « Envoyer par e-mail » ni « Publier », qui demanderaient le réseau. Tu partages le fichier toi-même, avec l'application de ton choix.
- **Rien de caché dans l'image** : seulement des pixels, sans date, sans nom d'ordinateur, sans position. Le fichier ne contient que les blocs ordinaires d'un PNG (vérifié sur une image exportée).
- **« Ouvrir le dossier »**, après un export, demande au gestionnaire de fichiers du système (l'Explorateur sous Windows, le Finder sous macOS) d'ouvrir le dossier de l'image : le même mécanisme que « Ouvrir le dossier des données », depuis l'étape 2.

### Ce que l'étape 6 ajoute

- **Toujours aucun réseau** : la CSP et les permissions n'ont pas changé. La bibliothèque **zip** ajoutée ne sait que lire et écrire des fichiers zip (ses options par défaut sont désactivées, section 3). Les fenêtres « Enregistrer sous » et « Ouvrir » sont ouvertes par Rust : la page ne reçoit jamais un chemin du disque.
- **Un zip venu d'ailleurs est lu avec méfiance** (section 8) : seuls la base et les photos sont décompressés, sous des noms vérifiés ; un chemin qui remonte d'un dossier (`..`) est refusé ; les tailles sont limitées contre les « bombes zip » ; la base est vérifiée en lecture seule avant d'être utilisée. Un programme glissé dans le zip n'est jamais écrit sur le disque, et encore moins lancé.
- **Rien n'est remplacé sans ton accord** : l'import montre d'abord ce que contient le fichier ; tes données ne bougent qu'après « Remplacer mes données », et une sauvegarde « avant-import » est faite juste avant.
- **Jamais de dossier perdu** : l'échange des dossiers se fait par renommages, remis en arrière en cas d'échec ; après une coupure de courant, Penderie répare au démarrage (section 8).
- **Penderie n'efface que ses propres fichiers** : seules les sauvegardes automatiques sont élaguées, et seulement les fichiers dont le nom suit le modèle `penderie-AAAA-MM-JJ-HHhMM-auto.zip`. Un fichier que tu aurais rangé toi-même dans `sauvegardes/` n'est ni listé, ni effacé. Supprimer une sauvegarde de la liste demande confirmation, et Rust refuse tout nom qui ne désigne pas une sauvegarde de ce dossier.
- **Les sauvegardes restent sur ton ordinateur** : pas de copie dans le cloud. C'est voulu (cahier des charges), mais cela veut dire qu'elles disparaîtraient avec l'ordinateur : l'export sur une clé USB est là pour ça.

### Ce que l'étape 7 ajoute

- **L'installation ne demande jamais les droits administrateur**, n'installe ni service ni tâche planifiée, et ne fait pas démarrer Penderie avec Windows (voir plus bas).
- **Les scripts n'utilisent pas internet** : rien n'est téléchargé, ni pendant l'installation, ni après. Si WebView2 manque, le script le dit, sans aller le chercher.
- **Les scripts sont lisibles** : du texte en clair, commenté ligne par ligne, sans commande cachée ni « encodée ».
- **La désinstallation ne retire que ce que l'installation a créé.** Un raccourci n'est supprimé que s'il ouvre bien la Penderie installée : un autre raccourci du Bureau ne risque rien. Tes données et tes sauvegardes sont gardées.
- **Le programme est livré tel que le compilateur le produit** : ni compressé, ni brouillé.
- **Ses informations sont remplies** (nom, description, version, éditeur, copyright) : c'est la carte d'identité que lisent Windows et les antivirus.
- **Une version plus ancienne ne remplace pas une plus récente sans ton accord** : elle pourrait refuser d'ouvrir des données enregistrées par la plus récente (section 4). Le script le signale et demande confirmation, « non » par défaut.

### Ce que l'étape 8 ajoute

- **Sur Mac aussi, jamais de mot de passe** : les scripts n'utilisent pas `sudo` (la commande qui donne les droits administrateur sur Mac) et refusent même de tourner si on les lance avec. Ils n'installent ni « agent » ni « démon » (les services de macOS), et Penderie ne s'ouvre pas toute seule au démarrage du Mac.
- **La marque internet n'est retirée que des fichiers du zip**, nommés un par un, jamais du dossier Téléchargements entier (section 12).
- **La désinstallation ne retire que ce qui est à Penderie** : un `Penderie.app` n'est effacé que s'il porte l'identifiant `fr.penderie.garderobe`, et un fichier temporaire que si son chemin contient cet identifiant. Tes données et tes sauvegardes sont gardées.
- **La caméra** : macOS demande ton accord la première fois, avec le texte de `Info.plist` (section 3). Penderie, de son côté, n'accepte toujours que la caméra (section 3, étape 3). La désinstallation fait oublier cet accord au Mac.
- **La CSP et les permissions n'ont pas changé** : la version Mac a exactement les mêmes verrous anti-internet.
- **Les ordinateurs de GitHub ne reçoivent que le droit de lire le projet** (`permissions: contents: read` dans les workflows) : ils ne peuvent rien modifier dans le dépôt, et aucun mot de passe ni « secret » ne leur est confié.

### Ce que l'étape 9 ajoute

- **Une porte de moins dans la CSP** : la relecture finale a vérifié que plus rien n'utilise les adresses `data:` pour les images (ni le code de l'interface, ni ce que Vite fabrique, ni les écrans de numérisation, qui dessinent dans un canvas). Elles ont donc été retirées de la règle `img-src` (section 3). C'est la règle de toute la sécurité de Penderie : on n'autorise que ce qui sert.

### La signature de code

Quand tu télécharges le programme d'un grand éditeur, il est **signé** : une marque numérique attachée au fichier prouve qui l'a fabriqué, et qu'il n'a pas été modifié depuis (une seule lettre changée, et la signature ne correspond plus). Pour signer, il faut un **certificat**, délivré par une entreprise spécialisée après vérification de l'identité, et payé chaque année (souvent plusieurs centaines d'euros).

Penderie n'est **pas signée** : pour un projet personnel, le coût n'en vaut pas la peine, et le cahier des charges l'exclut. Windows ne sait donc pas qui l'a fabriquée, et le dit (« Éditeur inconnu »). Le texte « Penderie (projet personnel) » inscrit dans le programme n'y change rien : n'importe qui peut écrire n'importe quoi dans ces informations ; seule une signature le prouverait.

Même signé, un programme tout nouveau peut déclencher des alertes au début : Windows tient aussi compte de sa **réputation**, c'est-à-dire du nombre de personnes qui l'ont déjà lancé sans problème.

### SmartScreen et le Contrôle intelligent des applications

**SmartScreen** est la protection de Windows qui se méfie des fichiers téléchargés. Quand tu ouvres un programme qui porte la marque internet (voir plus bas), Windows demande à Microsoft si ce fichier est connu ; il envoie pour cela son **empreinte** (section 10), pas le fichier. Un programme inconnu et non signé, comme Penderie, déclenche la fenêtre bleue **« Windows a protégé votre ordinateur »**. Le bouton pour continuer est caché exprès : il faut cliquer sur **« Informations complémentaires »**, puis sur **« Exécuter quand même »**. Windows peut aussi demander « Voulez-vous exécuter ce fichier ? » : on répond **« Exécuter »**.

Pour Penderie, l'alerte apparaît au double-clic sur « Installer Penderie », qui vient du zip téléchargé. Une fois l'installation faite, elle ne revient plus : le script a retiré la marque internet du programme installé.

C'est une alerte **utile** : elle arrête beaucoup de programmes piégés envoyés par courriel. La bonne règle, écrite dans le LISEZMOI : ne cliquer sur « Exécuter quand même » que pour un fichier reçu d'une personne de confiance, quand on s'attendait à le recevoir.

Le **Contrôle intelligent des applications** (*Smart App Control*) est une protection plus stricte de Windows 11, activée sur certains ordinateurs neufs. Elle bloque les programmes qu'elle ne connaît pas et qui ne sont pas signés, **sans bouton pour passer outre**. Si elle bloque Penderie, la seule solution est de la désactiver (Sécurité Windows, « Contrôle des applications et du navigateur ») ; selon la version de Windows 11, elle ne peut parfois plus être réactivée ensuite. C'est une décision à prendre en connaissance de cause : le LISEZMOI l'explique sans la conseiller.

### La marque internet

Quand tu télécharges un fichier, Windows lui colle une **étiquette invisible** qui dit « ce fichier vient d'internet » : un petit fichier caché, attaché au fichier, nommé `Zone.Identifier` (on parle de *Mark of the Web*, la « marque du web »). macOS fait pareil, avec l'étiquette `com.apple.quarantine` (voir « Gatekeeper », plus bas). C'est cette marque qui déclenche SmartScreen. Quand on décompresse un zip marqué avec « Extraire tout », Windows recopie la marque sur **chaque** fichier extrait.

Pour la voir : clic droit sur un fichier téléchargé, **Propriétés**. En bas de l'onglet Général, une case **« Débloquer »** apparaît, avec la phrase « Ce fichier provient d'un autre ordinateur et peut être bloqué pour protéger cet ordinateur ».

Le script d'installation la retire avec la commande **`Unblock-File`** (l'équivalent de cocher « Débloquer »), sur les fichiers du zip puis sur ceux qu'il a installés : ouvrir Penderie ne déclenche donc plus d'alerte. Il ne la retire que des fichiers de Penderie, jamais ailleurs.

Les scripts PowerShell portent eux aussi la marque, et Windows refuse normalement de lancer un script marqué. Les fichiers `.cmd` lancent donc nos scripts avec l'option `-ExecutionPolicy Bypass` : voir « La politique d'exécution », plus bas.

### Les faux positifs des antivirus

Un antivirus ne connaît pas tous les programmes du monde. Pour repérer un virus nouveau, il cherche aussi des **comportements suspects** : un programme qui se cache, qui télécharge du code, qui s'installe pour démarrer tout seul… Un programme honnête qui fait l'une de ces choses risque d'être pris pour un virus : c'est un **faux positif**.

Ce que Penderie évite, pour ne pas ressembler à un virus :

| Ce que font souvent les logiciels malveillants | Ce que fait Penderie |
|---|---|
| Compresser le programme (avec UPX par exemple) pour cacher son contenu | Programme livré tel que le compilateur le produit |
| Brouiller le code (*obfuscation*) pour qu'on ne puisse pas le lire | Code lisible ; scripts commentés ligne par ligne |
| Cacher des commandes PowerShell en base64 (`-EncodedCommand`) | Scripts en texte clair, lancés avec `-File` |
| Télécharger la suite au lancement | Rien n'est téléchargé, jamais |
| Demander les droits administrateur | Jamais |
| S'installer pour démarrer avec Windows (service, tâche planifiée, clé « Run » du registre) | Rien de tout cela : Penderie ne démarre que quand tu l'ouvres |
| Pas d'icône, pas de nom, pas de version | Icône, nom, version, éditeur et copyright inscrits dans le programme |

Ça ne garantit rien : un antivirus peut quand même se méfier d'un programme récent, non signé, que peu de gens ont lancé. Si cela arrive, le LISEZMOI explique comment récupérer le fichier (Sécurité Windows, « Historique de protection »). On peut aussi signaler la fausse alerte à l'éditeur de l'antivirus : Microsoft propose un formulaire pour cela sur son site.

Attention : certaines commandes de nos scripts (`Unblock-File`, `-ExecutionPolicy Bypass`) sont aussi utilisées par des logiciels malveillants. C'est une raison de plus pour que les scripts soient courts, en clair et commentés : toi, une autre personne ou un antivirus pouvez vérifier ce qu'ils font.

### La politique d'exécution de PowerShell

Par défaut, Windows refuse de lancer les scripts PowerShell (`.ps1`) : c'est la **politique d'exécution**. Sur ton PC de développement, tu l'as assouplie pour ton compte (`RemoteSigned`, voir `docs/INSTALLER_LES_OUTILS_WINDOWS.md`). La personne qui reçoit Penderie, elle, ne l'a pas fait, et ne doit pas avoir à le faire.

Les fichiers `.cmd` du zip lancent donc PowerShell avec l'option **`-ExecutionPolicy Bypass`** : « pour ce lancement seulement, ne bloque pas ce script ». Le réglage de Windows n'est **pas** modifié : le prochain script téléchargé sera bloqué comme avant.

Ce n'est pas une faille : Microsoft explique lui-même que la politique d'exécution **n'est pas une protection** contre les programmes malveillants (n'importe quel programme peut lancer PowerShell avec cette option), mais un garde-fou contre les lancements **par erreur**. Ici, le lancement est voulu : tu as double-cliqué sur « Installer Penderie », après l'alerte SmartScreen. L'autre solution, te demander de changer le réglage de Windows (`Set-ExecutionPolicy`), modifierait ton système durablement : c'est pire.

Sur un ordinateur d'entreprise ou d'école, l'administrateur peut interdire les scripts pour de bon ; aucune option ne passe outre. Le LISEZMOI conseille alors d'installer Penderie sur un ordinateur personnel.

### Pourquoi l'installation ne demande jamais les droits administrateur

Sous Windows, certaines actions demandent les **droits administrateur** : écrire dans `C:\Program Files`, changer les réglages de tous les comptes, installer un service. Windows les accorde par la fenêtre « Voulez-vous autoriser cette application à apporter des modifications à votre appareil ? » : c'est le **Contrôle de compte d'utilisateur** (*UAC*).

L'installation de Penderie n'en a pas besoin, parce qu'elle n'écrit que dans des endroits qui **appartiennent à ton compte** :

| Ce qui est créé | Où | Pourquoi c'est permis sans droits administrateur |
|---|---|---|
| Le programme | `%LOCALAPPDATA%\Programs\Penderie` | Un dossier de ton compte, prévu par Windows pour les applications installées pour un seul utilisateur |
| Le raccourci du menu Démarrer | ton menu Démarrer (`%APPDATA%\Microsoft\Windows\Start Menu\Programs`) | Chaque compte a son propre menu Démarrer |
| Le raccourci du Bureau | ton Bureau | Chaque compte a son propre Bureau |
| La ligne de Paramètres > Applications | dans le registre, `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe` | `HKEY_CURRENT_USER` (« HKCU ») est la partie du registre propre à ton compte |

Pourquoi c'est mieux :

- **Un script lancé en administrateur peut tout faire** sur l'ordinateur : il faudrait lui faire une confiance aveugle. Sans ces droits, même un script mal écrit ne pourrait abîmer que ton compte, pas Windows.
- **L'installation marche aussi sur un compte « standard »**, sans droits administrateur (plus prudent au quotidien).
- **Les antivirus s'en méfient moins.**
- Une conséquence à connaître : Penderie est installée **pour ton compte seulement**. Une autre personne qui utilise le même PC avec son propre compte l'installe de son côté, et a ses propres données.

Si « Installer Penderie » est quand même lancé en administrateur (clic droit, « Exécuter en tant qu'administrateur »), le script le signale et demande s'il doit continuer. Il prévient d'un piège : si Windows a demandé le mot de passe d'**un autre compte**, `%LOCALAPPDATA%` est celui de cet autre compte, et Penderie serait installée chez lui. Il ne propose pas non plus d'ouvrir Penderie à la fin : ouverte en administrateur, elle refuserait les fichiers glissés depuis l'Explorateur (Windows interdit à une fenêtre ordinaire de déposer quelque chose dans une fenêtre administrateur).

**Sur Mac**, c'est encore plus simple : une session **administratrice** (le cas de la plupart des Mac personnels) a le droit d'écrire dans le dossier Applications sans taper de mot de passe, et le Finder fait d'ailleurs pareil quand on y glisse une application. Une session **standard** n'a pas ce droit : le script installe alors Penderie dans le dossier Applications de **son dossier personnel** (`~/Applications`), que le Launchpad et Spotlight connaissent aussi. Dans les deux cas, aucun mot de passe.

### Gatekeeper : la protection du Mac

**Gatekeeper** (« le gardien de la porte ») est l'équivalent Mac de SmartScreen. Quand tu ouvres un fichier qui porte la marque internet (`com.apple.quarantine`), il vérifie deux choses :

1. **La signature** : qui a fabriqué ce programme ? Pour être reconnu, il faut un certificat **Developer ID**, fourni par Apple avec l'abonnement de développeur (99 dollars par an, environ 100 euros).
2. **La notarisation** : le programme a-t-il été envoyé à Apple, qui l'a analysé et n'y a pas trouvé de logiciel malveillant ? Elle demande aussi l'abonnement.

Penderie n'a ni l'un ni l'autre (le cahier des charges exclut tout certificat payant). Au premier double-clic sur « Installer Penderie », le Mac refuse donc de l'ouvrir. Sur les macOS récents (15 « Sequoia » et après), le message dit « Apple n'a pas pu confirmer que « Installer Penderie.command » ne contenait pas de logiciel malveillant », et le seul moyen de passer outre est d'aller dans **Réglages Système > Confidentialité et sécurité** et de cliquer sur **« Ouvrir quand même »** (l'ancienne astuce du clic droit > Ouvrir ne marche plus). Le bouton n'apparaît qu'après un refus, et pendant une heure environ. Comme pour SmartScreen, c'est une alerte utile : la règle du LISEZMOI est de ne le faire que pour un zip reçu d'une personne de confiance.

Une fois cette porte passée, le script d'installation **retire la marque internet** des fichiers du zip avec la commande `xattr -dr com.apple.quarantine` (`xattr` gère les étiquettes cachées des fichiers ; `-d` : retirer, `-r` : dans tout un dossier), puis copie Penderie dans Applications. Sans marque, Gatekeeper ne vérifie plus rien : Penderie s'ouvre ensuite d'un simple clic, comme n'importe quelle application.

**La signature ad hoc.** Sur les Mac à puce Apple, macOS refuse de lancer un programme qui n'a **aucune** signature : même sans certificat, il en faut une. La signature **ad hoc** (« faite pour l'occasion ») est une signature sans certificat : elle ne dit pas *qui* a fabriqué le programme, mais elle contient l'empreinte de chaque fichier de `Penderie.app`. macOS vérifie ainsi que rien n'a été modifié depuis la fabrication. Tauri la pose tout seul (réglage `signingIdentity: "-"`, section 3) et le script de fabrication la vérifie. Elle ne remplace pas un certificat : pour Gatekeeper, Penderie reste « non identifiée ».

**Pourquoi pas de « runtime renforcé » ?** C'est une option de signature qui interdit au programme certaines choses tant qu'il ne les déclare pas (la caméra, par exemple). Apple l'exige pour la notarisation, et seulement pour elle. Sans notarisation, elle n'apporterait qu'une liste de plus à tenir à jour, avec le risque d'une caméra bloquée en cas d'oubli : elle est désactivée (`hardenedRuntime: false`).

**Les autres protections que tu croiseras** (expliquées dans le LISEZMOI, partie « Si quelque chose ne marche pas ») :

- macOS protège certains dossiers, dont **Téléchargements** : la première fois, il demande si « Terminal » peut y accéder. Il faut accepter, sinon le script ne peut pas lire le zip extrait (« Operation not permitted »).
- Depuis macOS 13, les applications installées sont protégées contre les modifications par d'autres programmes (« Terminal a été empêché de modifier des apps »). Le script ne modifie jamais l'intérieur d'une application : il la remplace en entier, par un simple changement de nom. Si macOS refuse quand même, il suffit de mettre l'ancienne Penderie à la corbeille avant de relancer l'installation.

---

## 12. Les scripts

Un **script** est un fichier texte qui contient une suite de commandes, exécutées l'une après l'autre. Penderie en a quatre sortes : le script qui **vérifie** ton PC de développement (étape 1), les scripts d'**installation** et de **désinstallation** livrés dans les zips (Windows à l'étape 7, Mac à l'étape 8), les scripts qui **fabriquent** les zips (section 10), et ceux qui les **essaient** sur les ordinateurs de GitHub (section 13). Les scripts des zips sont expliqués ici ligne par ligne pour les lanceurs `.cmd`, et bloc par bloc pour les autres, dont chaque ligne est déjà commentée dans le fichier lui-même : ouvre-les à côté de ce texte.

### Le script de vérification (`outils/verifier-environnement-windows.ps1`)

Pour le lancer : double-clic sur `outils\verifier-environnement-windows.cmd`, juste à côté. Il est écrit en **PowerShell**, le langage de script de Windows. Il **lit** seulement : il ne modifie rien, ne demande pas les droits administrateur et n'utilise pas internet. Chaque ligne y est commentée ; voici les notions qu'il utilise :

| Notion | Exemple dans le script | Explication |
|---|---|---|
| Commentaire | `# Vérifie que…` | Tout ce qui suit `#` est ignoré : c'est une note pour l'humain |
| Variable | `$node = …` | Une boîte nommée qui garde une valeur. En PowerShell, son nom commence par `$` |
| Fonction | `function Show-Result { … }` | Un bloc de commandes réutilisable, qu'on appelle par son nom |
| Condition | `if ($nodeOk) { … } else { … }` | « Si… alors… sinon… » |
| Boucle | `foreach ($key in $webview2Keys) { … }` | Répète les mêmes commandes pour chaque élément d'une liste |
| Tuyau | `… \| Select-Object -First 1` | Le résultat de la commande de gauche est envoyé à celle de droite |
| Registre | `Get-ItemProperty -Path "HKLM:\…"` | La base de réglages de Windows, où les logiciels notent leur version |

### Du zip à Penderie installée

```mermaid
flowchart TD
    Z["Penderie-0.9.0-windows-x64.zip<br/>reçu, avec la marque internet"] -- "clic droit, Extraire tout" --> D["Dossier extrait<br/>par exemple dans Téléchargements"]
    D -- "double-clic" --> CMD["Installer Penderie.cmd"]
    CMD -- "lance PowerShell" --> SETUP["setup.ps1"]
    SETUP --> P["%LOCALAPPDATA%\Programs\Penderie<br/>Penderie.exe, uninstall.ps1, LISEZMOI, licences"]
    SETUP --> R["Raccourcis Penderie<br/>Bureau et menu Démarrer"]
    SETUP --> K["Ligne Penderie de<br/>Paramètres, Applications"]
    R -- "double-clic" --> APP["Penderie.exe"]
    APP --> DATA[("%LOCALAPPDATA%\Penderie<br/>data et sauvegardes")]
```

En texte : on extrait le zip, on double-clique sur « Installer Penderie » ; ce lanceur démarre `setup.ps1`, qui copie le programme dans ton compte, crée les raccourcis et ajoute Penderie à Paramètres > Applications. Ensuite, on ouvre Penderie par ses raccourcis, et c'est elle qui crée le dossier de tes données. Le dossier extrait du zip ne sert plus.

Après l'installation, voici **ce qui est où**, et ce qu'en fait la désinstallation :

| Quoi | Où | Créé par | La désinstallation… |
|---|---|---|---|
| Le programme (`Penderie.exe`, `uninstall.ps1`, `LISEZMOI.md`, `licences\`) | `%LOCALAPPDATA%\Programs\Penderie` | `setup.ps1` | le supprime |
| Les raccourcis « Penderie » | ton menu Démarrer et ton Bureau | `setup.ps1` | les supprime (ceux qui ouvrent Penderie, même renommés) |
| La ligne de Paramètres > Applications | registre, `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe` | `setup.ps1` | la supprime |
| Le cache d'affichage | `%LOCALAPPDATA%\fr.penderie.garderobe` | WebView2, à la première ouverture de Penderie | le supprime (il ne contient aucun vêtement) |
| **Tes données et tes sauvegardes** | `%LOCALAPPDATA%\Penderie` (`data\`, `sauvegardes\`…) | Penderie, à sa première ouverture | **les garde** |

Tout le dossier `%LOCALAPPDATA%\Penderie` est gardé, y compris un éventuel `data-mis-de-cote-…` laissé par un import (section 8). *(Choix de l'étape 7.)* Si tu réinstalles Penderie, tu retrouves tout. Pour effacer tes données aussi, supprime ce dossier toi-même : la désinstallation affiche son chemin.

### Les lanceurs `.cmd`, ligne par ligne

Un double-clic sur un fichier `.ps1` ne le lance pas : Windows l'ouvre dans le Bloc-notes, par sécurité. Le menu « Exécuter avec PowerShell » existe, mais il est rangé sous « Afficher d'autres options » dans Windows 11, et il se heurte à la politique d'exécution (section 11). D'où les deux **lanceurs** : des fichiers de commandes `.cmd`, le plus ancien type de script de Windows, qu'un double-clic exécute. Leur seul travail : lancer le script PowerShell avec les bonnes options. *(Demandé à l'étape 7 : tu ne dois jamais avoir à ouvrir PowerShell toi-même.)*

Voici l'essentiel d'« Installer Penderie.cmd », sans ses lignes de commentaire (`rem`) et avec des messages raccourcis :

```bat
@echo off
setlocal
title Installer Penderie
if not exist "%~dp0setup.ps1" goto missing
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup.ps1"
if errorlevel 1 if not errorlevel 2 goto failed
exit /b %errorlevel%

:missing
echo   Le fichier setup.ps1 manque dans ce dossier.
echo   Il faut d'abord extraire tout le zip : clic droit sur le zip, puis Extraire tout.
pause
exit /b 1

:failed
echo   PowerShell n'a pas pu lancer setup.ps1 : lis le message ci-dessus.
pause
exit /b 1
```

| Ligne | Ce qu'elle fait |
|---|---|
| `@echo off` | N'affiche pas chaque commande avant de l'exécuter (le `@` cache aussi celle-ci) : la fenêtre ne montre que les messages |
| `rem …` | Une ligne de commentaire (*remark*), ignorée |
| `setlocal` | Les variables créées par ce fichier disparaîtront à la fin |
| `title Installer Penderie` | Le titre de la fenêtre noire |
| `%~dp0` | Le dossier où se trouve ce fichier `.cmd`, avec un `\` à la fin. Le script est cherché **à côté**, quel que soit le dossier d'où l'on lance |
| `if not exist "%~dp0setup.ps1" goto missing` | Si `setup.ps1` n'est pas à côté (le zip n'a pas été extrait), saute à l'étiquette `:missing`, qui explique quoi faire |
| `"%SystemRoot%\…\powershell.exe"` | Le Windows PowerShell fourni avec Windows, désigné par son **chemin complet** : un autre fichier nommé `powershell.exe` posé dans le dossier ne pourrait pas prendre sa place |
| `-NoProfile` | Sans les réglages personnels de PowerShell (un « profil » pourrait changer le comportement du script) |
| `-ExecutionPolicy Bypass` | Autorise ce script pour ce lancement seulement (section 11) |
| `-File "%~dp0setup.ps1"` | Le script à exécuter. Les guillemets protègent les espaces du chemin |
| `if errorlevel 1 if not errorlevel 2 goto failed` | `errorlevel` est le **code de sortie** du programme précédent. `if errorlevel 1` veut dire « 1 ou plus » : la ligne se lit donc « si le code vaut exactement 1 ». C'est le code de PowerShell quand il n'a pas pu lancer le script ; `setup.ps1`, lui, répond 0 (réussi ou annulé) ou 2 (problème déjà expliqué) |
| `exit /b %errorlevel%` | Termine en gardant le code du script |
| `:missing`, `:failed` | Des **étiquettes** : les endroits où sautent les `goto` |
| `echo …` | Affiche un message (`echo.` : une ligne vide) |
| `pause` | « Appuyez sur une touche pour continuer… » : laisse le temps de lire avant que la fenêtre se ferme |
| `exit /b 1` | Termine avec le code 1 (« échec ») |

« Desinstaller Penderie.cmd » est presque le même fichier, avec `uninstall.ps1`. Quelques précautions d'écriture :

- **Pas d'accents dans les messages `echo`** : `cmd.exe` lit le fichier avec un ancien jeu de caractères, et afficherait « Ã© » à la place de « é ». Les accents restent permis dans les commentaires `rem`, qui ne sont jamais affichés.
- **Des `goto` plutôt que des blocs entre parenthèses** : dans un bloc `( … )`, une parenthèse venue d'un chemin (un dossier « Penderie (1) », par exemple) pourrait fermer le bloc trop tôt. Les sauts vers des étiquettes n'ont pas ce piège.
- **L'encodage et les fins de ligne** sont imposés : voir « L'encodage des scripts », plus bas.

### `setup.ps1`, bloc par bloc

Ouvre `packaging/windows/setup.ps1` à côté de ce texte : chaque ligne y est précédée d'un commentaire qui l'explique. Voici son plan, puis ses moments importants.

```text
En-tête            ce que fait le script, et ce qu'il ne fait jamais
param(...)         trois options pour les essais : -NoPause, -NoLaunch, -Yes
Réglages           toute erreur arrête le script
Petites fonctions  afficher, poser une question, trouver un dossier, créer un raccourci…
try {
  1. Vérifications : Windows, fichiers du zip, versions, WebView2, Penderie fermée
  2. Retrait de la marque internet
  3. Copie du programme
  4. Raccourcis (menu Démarrer, Bureau)
  5. Ajout à Paramètres > Applications
  Fin : résumé, puis « Ouvrir Penderie maintenant ? »
} catch {
  message d'erreur en rouge, causes fréquentes
}
```

**Les réglages du début**

```powershell
param(
    [switch]$NoPause,
    [switch]$NoLaunch,
    [switch]$Yes
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2.0
```

- `param(...)` déclare les **options** que le script accepte. Un `[switch]` est un interrupteur : présent (`-NoPause`), il vaut vrai ; absent, faux. Le double-clic ne passe aucune option : elles servent aux essais (voir « Comment ces scripts ont été vérifiés »). `-NoPause` : ne pas attendre la touche Entrée à la fin ; `-NoLaunch` : ne pas proposer d'ouvrir Penderie ; `-Yes` : répondre « oui » à toutes les questions sans les poser, pour l'essai automatique sur un Windows de GitHub (section 13).
- `$ErrorActionPreference = 'Stop'` : par défaut, PowerShell affiche une erreur puis **continue** avec la commande suivante. Pour une installation, continuer à moitié serait dangereux : avec `Stop`, la moindre erreur saute directement au bloc `catch` de la fin.
- `Set-StrictMode -Version 2.0` : PowerShell signale une variable jamais remplie (une faute de frappe dans son nom), au lieu de faire comme si elle était vide.

**Les petites fonctions**

| Fonction | Ce qu'elle fait |
|---|---|
| `Write-Step`, `Write-Info`, `Write-Done`, `Write-Caution` | Affichent un titre (en bleu), une information, ce qui est fait (`[OK]`, en vert), un avertissement (`[!]`, en jaune) |
| `Read-YesNo` | Pose une question oui / non. Entrée donne la réponse par défaut, écrite en majuscule : `(O/n)` veut dire « oui par défaut ». Avec l'option `-Yes`, répond « oui » sans rien demander |
| `Exit-Setup` | Attend la touche Entrée (le temps de lire), puis termine avec un code de sortie |
| `Assert-SupportedWindows` | S'arrête si ce n'est pas Windows 10 ou 11 en 64 bits |
| `Test-Elevated` | Dit si le script tourne en administrateur |
| `Get-KnownFolder` | Demande à Windows où est un dossier « connu » (Bureau, menu Démarrer…), même déplacé, par exemple vers OneDrive |
| `Get-ExeVersion` | Lit la version inscrite dans un programme (Propriétés > Détails) |
| `Test-OlderVersion` | Compare deux versions : `0.6.0` est plus ancienne que `0.7.0` |
| `Get-WebView2Version` | Cherche WebView2 dans le registre |
| `Wait-PenderieClosed` | Attend que Penderie soit fermée : on ne peut pas remplacer un programme ouvert |
| `Remove-FolderWithRetry` | Supprime un dossier, en réessayant jusqu'à 10 fois : juste après la fermeture de Penderie, Windows ou l'antivirus peuvent garder un fichier ouvert un instant |
| `New-PenderieShortcut` | Crée un raccourci |
| `Set-RegistryValue`, `Register-Uninstaller` | Écrivent dans le registre la ligne de Paramètres > Applications |

**1. Vérifications**

```powershell
$sourceDir = $PSScriptRoot
$sourceExe = Join-Path $sourceDir 'Penderie.exe'
if (-not (Test-Path -LiteralPath $sourceExe)) {
    throw ("Penderie.exe est introuvable dans le dossier de ce script : …")
}
```

`$PSScriptRoot` est le dossier du script lui-même : le dossier extrait du zip. `Join-Path` colle deux morceaux de chemin avec le bon séparateur. `Test-Path` dit si un fichier existe, et `-not` inverse la réponse. `throw` déclenche une erreur avec un message : le script saute au `catch`, qui l'affiche. Si `Penderie.exe` manque, c'est presque toujours que le zip n'a pas été extrait (ou que l'antivirus l'a mis de côté) : le message le dit.

```powershell
$localAppData = Get-KnownFolder 'LocalApplicationData'
$installDir = Join-Path $localAppData 'Programs\Penderie'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe'
```

Les emplacements utilisés ensuite (voir le tableau « Ce qui est où »). `HKCU:` est le registre de ton compte, que PowerShell parcourt comme un disque.

Viennent ensuite, dans l'ordre : le zip a-t-il été extrait **dans un sous-dossier** du dossier d'installation (refusé : remplacer l'ancienne version effacerait le script en pleine installation ; extrait dans le dossier lui-même, les fichiers sont déjà à leur place, et il n'y a rien à copier) ; quelle version est installée et laquelle arrive (« Mise à jour de Penderie : 0.8.0 -> 0.9.0 ») ; une version **plus ancienne** demande confirmation, « non » par défaut ; WebView2 est-il là (sinon, un avertissement) ; le script tourne-t-il en administrateur (section 11) ; Penderie est-elle ouverte (alors : « Ferme sa fenêtre », puis Entrée).

**2. La marque internet**

```powershell
Get-ChildItem -LiteralPath $sourceDir -Recurse -File | Unblock-File -ErrorAction SilentlyContinue
```

Une seule ligne, en deux temps reliés par le **tuyau** `|` : `Get-ChildItem` liste les fichiers du dossier extrait (`-Recurse` : sous-dossiers compris), et `Unblock-File` retire la marque internet de chacun (section 11). `-ErrorAction SilentlyContinue` : un échec ici n'est pas grave (Windows redemanderait seulement une confirmation), il ne doit pas arrêter l'installation.

**3. La copie du programme**

```powershell
Remove-FolderWithRetry $installDir
New-Item -ItemType Directory -Path $installDir -Force | Out-Null
Copy-Item -LiteralPath $sourceExe -Destination $installDir
```

L'ancienne version est supprimée **en entier** avant la copie : un fichier qui n'existe plus dans la nouvelle version ne traîne pas. Ce dossier ne contient que le programme : tes données sont ailleurs. `| Out-Null` jette le compte rendu de `New-Item`, qui encombrerait l'écran. Après `Penderie.exe`, le script copie de la même façon `uninstall.ps1` (pour le bouton « Désinstaller » de Paramètres > Applications), le LISEZMOI et le dossier `licences`. Les fichiers copiés sont ensuite débloqués eux aussi, par précaution.

**4. Les raccourcis**

```powershell
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($ShortcutPath)
$shortcut.TargetPath = $ExePath
$shortcut.IconLocation = "$ExePath,0"
$shortcut.Description = 'Penderie : ta garde-robe, sur ton ordinateur'
$shortcut.Save()
```

PowerShell ne sait pas fabriquer un raccourci tout seul. Il emprunte un **objet COM** : un composant de Windows, utilisable par n'importe quel programme, ici `WScript.Shell`. `CreateShortcut` prépare le raccourci en mémoire ; on règle sa cible, son icône (la première, numéro 0, contenue dans `Penderie.exe`) et le texte qui s'affiche quand la souris passe dessus ; `Save()` écrit le fichier `Penderie.lnk`.

Le raccourci du menu Démarrer est **obligatoire** : s'il échoue, l'installation s'arrête. Celui du Bureau est un **plus** : il est créé dans un `try { … } catch { … }` à lui, qui transforme une erreur en simple avertissement. (Le Bureau peut être protégé par l'« Accès contrôlé aux dossiers » de Windows, une protection contre les rançongiciels.)

**5. Paramètres > Applications**

```powershell
$command = '"{0}" -NoProfile -ExecutionPolicy Bypass -File "{1}"' -f $powershell, $uninstallScript
Set-RegistryValue $Key 'DisplayName' 'Penderie' 'String'
Set-RegistryValue $Key 'UninstallString' $command 'String'
```

Windows remplit sa liste d'applications à partir de clés du registre, une par application. Le script en crée une dans `HKCU`, la partie de ton compte : `DisplayName` (le nom affiché), `DisplayVersion`, `Publisher`, `DisplayIcon`, `InstallLocation` (le dossier du programme), `InstallDate`, `EstimatedSize` (la taille, en Ko), `NoModify` et `NoRepair` (pas de bouton « Modifier » ni « Réparer ») et surtout `UninstallString`, la commande lancée par le bouton **Désinstaller** : la même que dans « Desinstaller Penderie.cmd », vers le `uninstall.ps1` copié avec le programme. L'opérateur `-f` remplit les cases `{0}` et `{1}` d'un texte modèle.

**La fin, et le bloc `catch`**

Le script affiche un résumé (où est le programme, où sont tes données), propose « Ouvrir Penderie maintenant ? (O/n) » (sauf s'il tourne en administrateur : voir section 11) et termine avec le code 0. `Start-Process` ouvre Penderie **à part** : fermer la fenêtre noire ne la ferme pas.

```powershell
} catch {
    Write-Host "L'installation n'a pas pu se terminer." -ForegroundColor Red
    foreach ($line in ($_.Exception.Message -split "`n")) { Write-Host "  $line" -ForegroundColor Red }
    # … rappel : tes données ne sont pas touchées ; causes fréquentes
    Exit-Setup 2
}
```

Si une erreur survient n'importe où dans le `try`, le script saute ici. `$_` est l'erreur attrapée, et `$_.Exception.Message` son message, découpé en lignes (`` `n `` est le retour à la ligne en PowerShell). Le script rappelle que tes données ne sont pas touchées, donne les causes fréquentes, et termine avec le code **2** (« problème expliqué ») : le lanceur `.cmd` sait alors qu'il n'a rien à ajouter.

Relancer l'installation, avec le même zip ou celui d'une nouvelle version, est sans risque : c'est d'ailleurs la façon de **mettre à jour** Penderie.

### `uninstall.ps1`, bloc par bloc

Le script de désinstallation reprend les mêmes réglages et les mêmes petites fonctions, avec deux options d'essai : `-NoPause`, et `-Yes`, qui ne demande pas de confirmation. Son déroulé (les points 3 à 6 s'appellent « 1. Raccourcis » à « 4. Cache d'affichage » dans le script et à l'écran) :

1. Il **affiche ce qui va être retiré** et ce qui sera **gardé** (tes données et tes sauvegardes, avec leur chemin), puis demande **« Désinstaller Penderie ? (o/N) »**. La réponse par défaut est **non** : un appui trop rapide sur Entrée n'efface rien.
2. Il se place dans ton dossier personnel (`Set-Location`) : Windows refuse de supprimer un dossier dans lequel un programme « se trouve », et le script peut avoir été lancé depuis le dossier du programme. Puis il attend que Penderie soit fermée.
3. **Raccourcis** : il passe en revue les `.lnk` du menu Démarrer et du Bureau, lit la cible de chacun, et ne supprime que ceux qui ouvrent **la Penderie installée**, même si tu les as renommés. Un raccourci vers autre chose n'est jamais touché :

    ```powershell
    $target = Get-ShortcutTarget $file.FullName
    if ($target -and ($target -ieq $ExePath)) {
        Remove-Item -LiteralPath $file.FullName -Force
    }
    ```

    `-ieq` compare deux textes **sans tenir compte des majuscules** : sous Windows, `C:\Users` et `c:\users` désignent le même dossier.
4. **Programme** : le dossier `%LOCALAPPDATA%\Programs\Penderie` est supprimé, `uninstall.ps1` compris. Ce n'est pas un problème : PowerShell a lu le script en entier avant de commencer, il continue sans lui.
5. **Paramètres > Applications** : la clé du registre est supprimée, et la ligne disparaît de la liste. Elle passe **après** le programme : si la suppression du programme échoue, la ligne reste là, pour relancer la désinstallation.
6. **Cache d'affichage** : le dossier `%LOCALAPPDATA%\fr.penderie.garderobe` de WebView2 est supprimé. S'il résiste (un fichier encore ouvert), ce n'est qu'un avertissement, avec le chemin à supprimer plus tard : il ne contient aucun vêtement.
7. **Fin** : « Penderie est désinstallée. », le rappel du dossier de tes données (gardé), et un conseil pour l'icône épinglée à la barre des tâches, qu'un script ne peut pas retirer proprement. Si rien n'était installé, le script le dit, au lieu de prétendre avoir désinstallé quelque chose.

Relancer la désinstallation après un échec est sans risque : chaque étape vérifie d'abord s'il reste quelque chose à faire.

### Les notions des scripts d'installation

| Notion | Exemple | Explication |
|---|---|---|
| Option d'un script | `param([switch]$NoPause)` | Ce que le script accepte quand on le lance ; un `[switch]` est vrai s'il est présent |
| Erreur et rattrapage | `try { … } catch { … }` | Si une commande du `try` échoue, on saute au `catch`, qui explique |
| Déclencher une erreur | `throw 'Penderie.exe est introuvable…'` | Arrête le déroulé normal avec un message, que le `catch` affiche |
| Code de sortie | `exit 2` | Le nombre que le script renvoie en se terminant : 0 = tout va bien, autre chose = un problème. Le `.cmd` le lit dans `errorlevel` |
| Dossier du script | `$PSScriptRoot` | Le dossier où se trouve le script en cours d'exécution |
| Chemin exact | `Test-Path -LiteralPath $path` | Prend le chemin tel quel. Sans `-LiteralPath`, PowerShell traiterait `[` et `]` comme des jokers : un dossier « Photos [2024] » serait mal compris |
| Liste garantie | `@(Get-Process …)` | Fait toujours une liste, même avec 0 ou 1 résultat, pour pouvoir compter (`.Count`) |
| Comparer sans majuscules | `$a -ieq $b` | Égalité qui ignore majuscules et minuscules |
| Objet COM | `New-Object -ComObject WScript.Shell` | Un composant de Windows utilisable par un script, ici pour les raccourcis |
| Registre de ton compte | `HKCU:\Software\…` | La partie du registre propre à ton compte : modifiable sans droits administrateur |
| Remplir un modèle | `'"{0}" -File "{1}"' -f $a, $b` | Remplace `{0}` et `{1}` par les valeurs données |
| Jeter un résultat | `… \| Out-Null` | Le compte rendu de la commande n'est pas affiché |
| Arrêt sur erreur | `$ErrorActionPreference = 'Stop'` | Toute erreur arrête le script, au lieu de le laisser continuer à moitié |
| Mode strict | `Set-StrictMode -Version 2.0` | Une variable jamais remplie (faute de frappe) est signalée |

### L'encodage des scripts

Un fichier texte n'est qu'une suite d'octets : l'**encodage** dit comment les lire. Les lettres sans accent s'écrivent pareil partout, mais pas « é ». Windows PowerShell 5.1 et `cmd.exe` sont anciens, et chacun a ses exigences :

| Fichiers | Encodage | Fins de ligne | Pourquoi |
|---|---|---|---|
| `.ps1` | UTF-8 **avec** BOM | Windows (CRLF) | Sans le BOM, une petite marque invisible au début du fichier, Windows PowerShell 5.1 le lit avec l'ancien jeu de caractères de Windows : « é » devient « Ã© », dans les messages comme dans les chemins |
| `.cmd` | UTF-8 **sans** BOM, et pas d'accents dans les messages | Windows (CRLF) | `cmd.exe` prendrait le BOM pour le début de la première commande ; avec des fins de ligne Unix, un `goto` peut ne pas trouver son étiquette |

Les fins de ligne sont réglées par Git (fichier `.gitattributes`, section 13). L'encodage, lui, dépend de ton éditeur : dans VS Code, il est écrit en bas à droite de la fenêtre (« UTF-8 with BOM » ou « UTF-8 ») ; un clic dessus permet de le changer (« Save with Encoding »). Le script de fabrication du zip vérifie l'encodage des quatre scripts livrés, et refuse de continuer s'il est mauvais (exercice 9).

### Comment ces scripts ont été vérifiés

Les scripts ont été écrits sur un ordinateur Linux, sans Windows. Pour les essayer quand même :

1. **Une relecture automatique** a analysé chaque script, comme le fait PowerShell avant de l'exécuter, pour trouver les fautes de syntaxe et les tournures de PowerShell 7 que Windows PowerShell 5.1 ne comprendrait pas.
2. **Des simulations** : PowerShell existe aussi pour Linux. Les parties propres à Windows (registre, raccourcis, dossiers connus, liste des programmes ouverts, questions au clavier) ont été remplacées par des **doublures**, qui imitent Windows et notent ce qui se passe. Les scripts ont ensuite été lancés dans 13 situations : première installation ; mise à jour (un fichier de l'ancienne version doit disparaître) ; version plus ancienne que celle installée ; zip pas extrait ; Penderie ouverte pendant la mise à jour (deux variantes) ; raccourci du Bureau refusé ; lancement en administrateur sans WebView2, avec « oui » puis « non » ; désinstallation complète (un raccourci renommé doit partir, un raccourci vers un autre programme doit rester) ; désinstallation annulée ; désinstallation alors que rien n'est installé ; lancement hors de Windows. À chaque fois, les données et les sauvegardes devaient rester intactes.
3. **La fabrication du zip** a été simulée de la même façon, avec le `.exe` de la compilation croisée (section 10) : contenu exact du zip, chemins avec `/`, encodages, refus d'un script sans BOM, avertissement si les licences ne sont pas à jour.

Ces essais ne remplacent pas **un vrai Windows** : c'est le test de l'étape 7 sur ton PC (installation, SmartScreen, raccourcis, Paramètres > Applications, mise à jour, désinstallation). Depuis l'étape 8, un Windows de GitHub refait aussi ce parcours à chaque fabrication des zips (`outils/essayer-zip-windows.ps1`, section 13) ; pour cela, `setup.ps1` a reçu une option d'essai de plus, `-Yes` (répondre « oui » sans poser les questions), car l'ordinateur de GitHub tourne en administrateur et personne n'y répondrait à « Continuer quand même ? ».

### Sur Mac : du zip à Penderie installée

```mermaid
flowchart TD
    Z["Penderie-0.9.0-macos.zip<br/>reçu, avec la marque internet"] -- "double-clic" --> D["Dossier extrait<br/>par exemple dans Téléchargements"]
    D -- "double-clic, puis Ouvrir quand même" --> CMD["Installer Penderie.command<br/>dans le Terminal"]
    CMD --> P["Applications<br/>Penderie.app"]
    P -- "Launchpad, Spotlight ou Finder" --> APP["Penderie"]
    APP --> DATA[("~/Library/Application Support/Penderie<br/>data et sauvegardes")]
    APP --> TMP["Fichiers temporaires de macOS<br/>cache, état de la fenêtre"]
```

En texte : on ouvre le zip (double-clic), puis on double-clique sur « Installer Penderie » ; la première fois, il faut passer par « Ouvrir quand même » (section 11). Le Terminal exécute le script, qui copie `Penderie.app` dans le dossier Applications. Ensuite, on ouvre Penderie comme toute application, et c'est elle qui crée le dossier de tes données.

Sur Mac, il n'y a ni raccourcis ni « Paramètres > Applications » à remplir : **une application installée, c'est un dossier `.app` dans Applications**. Le Launchpad et Spotlight la trouvent tout seuls. D'où un script d'installation bien plus court que `setup.ps1`.

| Quoi | Où | Créé par | La désinstallation… |
|---|---|---|---|
| Le programme | `/Applications/Penderie.app` (ou `~/Applications/Penderie.app` pour une session standard) | Installer Penderie | le supprime |
| Les fichiers temporaires (cache, stockage de la page, état de la fenêtre, préférences) | `~/Library/Caches`, `~/Library/WebKit`, `~/Library/HTTPStorages`, `~/Library/Saved Application State`, `~/Library/Application Support`, `~/Library/Preferences`, au nom de `fr.penderie.garderobe` | macOS et WebKit, quand Penderie est ouverte | les supprime (ils ne contiennent aucun vêtement) |
| L'autorisation d'utiliser la caméra | réglages de macOS (Confidentialité et sécurité > Caméra) | ta réponse à la première ouverture de la webcam | la fait oublier (`tccutil reset`) |
| **Tes données et tes sauvegardes** | `~/Library/Application Support/Penderie` | Penderie, à sa première ouverture | **les garde** |

`~` est l'abréviation de ton dossier personnel (par exemple `/Users/marie`), et `Library` est le dossier « Bibliothèque », caché par le Finder. Glisser Penderie à la corbeille, comme on le fait d'habitude sur Mac, retire le programme et laisse les fichiers temporaires : c'est sans conséquence, ils sont petits.

### `Installer Penderie.command`, bloc par bloc

Un fichier **`.command`** est un script que le Finder ouvre avec l'application **Terminal** : un double-clic suffit, comme pour un `.cmd` sous Windows. Il est écrit en **bash**, le langage des commandes du Terminal, dans la version fournie avec macOS (la 3.2, de 2006 : Apple ne livre pas les versions suivantes, à cause de leur licence). Le script se garde donc des tournures plus récentes. Son déroulé :

1. **Les options et les réglages.** `--yes` (répondre oui à tout) et `--no-launch` (ne pas proposer d'ouvrir Penderie) ne servent qu'aux essais automatiques. `set -u` arrête le script si une variable n'a jamais été remplie (une faute de frappe), au lieu de la remplacer par du vide en silence : avec une commande qui efface, un chemin vide pourrait être grave.
2. **Les petites fonctions** : afficher une étape, un succès en vert (`[OK]`), un avertissement en jaune (`[!]`), arrêter avec une explication en rouge et le code 2 (`fail`), poser une question oui / non (`ask_yes_no`, avec la réponse par défaut en majuscule), lire une information du `Info.plist` d'une application (`defaults read`), comparer deux versions (`0.9.0` est plus ancienne que `0.10.0` : on compare nombre par nombre, pas lettre par lettre), savoir si Penderie est ouverte (`pgrep`).
3. **Vérifications** : pas lancé avec `sudo` (le compte « root » a le numéro 0) ; macOS 11 ou plus récent (`sw_vers -productVersion`) ; `Penderie.app` à côté du script, avec le bon identifiant ; son programme a le **droit d'exécution** (`[ -x … ]`). Ce dernier point repère le cas d'un zip recompressé sous Windows (section 10), avec un message qui le dit.
4. **La marque internet** : `xattr -dr com.apple.quarantine` sur chacun des fichiers du zip, nommés un par un :

    ```bash
    for item in "$APP_NAME" "Installer Penderie.command" "Desinstaller Penderie.command" \
        "LISEZMOI.md" "licences"; do
        if [ -e "$SOURCE_DIR/$item" ]; then
            xattr -dr com.apple.quarantine "$SOURCE_DIR/$item" 2>/dev/null
        fi
    done
    ```

    Pourquoi pas tout le dossier d'un coup ? Si le zip avait été ouvert directement dans Téléchargements, sans dossier autour, « le dossier du script » serait Téléchargements lui-même : on retirerait la marque de **tous** tes téléchargements. `2>/dev/null` jette les messages d'erreur sans importance (« ce fichier n'a pas d'étiquette »).
5. **Où installer** : là où Penderie est déjà (pour la remplacer), sinon dans `/Applications` si ta session a le droit d'y écrire (`[ -w … ]`), sinon dans `~/Applications`. Si une Penderie est déjà là : identifiant vérifié (un autre programme nommé « Penderie.app » n'est jamais touché), version comparée (une version **plus récente** installée : question, « non » par défaut, comme sous Windows), et attente que Penderie soit fermée.
6. **La copie, en trois temps**, pour qu'une panne au milieu ne laisse jamais le Mac sans Penderie :

    ```text
    1. ditto Penderie.app  →  .Penderie-installation-<date>.app   (copie complète, sous un nom caché)
    2. Penderie.app        →  .Penderie-ancienne-<date>.app       (l'ancienne version, mise de côté)
    3. .Penderie-installation-<date>.app  →  Penderie.app         (la nouvelle prend sa place)
    ```

    Si la copie échoue, l'ancienne version n'a pas bougé ; si l'échange échoue, l'ancienne est remise en place. Ensuite seulement, l'ancienne est effacée. `ditto` est l'outil de copie d'Apple, conseillé pour les applications : il garde tout (droits, signature). Un nom qui commence par un point est **caché** dans le Finder ; la date et le numéro du script (`$$`) dans le nom évitent toute confusion avec les restes d'une installation interrompue, que le script efface au début (la désinstallation aussi).
7. **Le Launchpad** : `lsregister -f` présente tout de suite Penderie au Launchpad (appelé « Apps » depuis macOS 26) et à Spotlight (sinon, macOS la trouve tout seul un peu plus tard).
8. **Fin** : où est Penderie (« dans le Launchpad », ou « dans Apps » à partir de macOS 26 : le script compare le premier nombre de la version de macOS à 26), où sont tes données (« Installer, mettre à jour ou désinstaller Penderie n'y touche jamais »), puis « Ouvrir Penderie maintenant ? [O/n] » (`open`, comme un double-clic dans le Finder) et « Appuie sur Entrée, puis ferme cette fenêtre. ». Codes de sortie : 0 = réussi ou annulé, 2 = problème expliqué.

### `Desinstaller Penderie.command`, bloc par bloc

1. **Ce qui va se passer** : les `Penderie.app` trouvés (seulement s'ils portent l'identifiant de Penderie), les fichiers temporaires, et ce qui sera **gardé** (tes données, avec leur chemin). Puis « Désinstaller Penderie ? [o/N] » : **non** par défaut.
2. **Fermeture** : attend que Penderie soit fermée.
3. **Les fichiers temporaires** : l'autorisation de la caméra est oubliée (`tccutil reset Camera fr.penderie.garderobe`, avant de retirer le programme, que macOS doit encore connaître), puis chaque dossier temporaire est effacé par la fonction `remove_temporary`, qui refuse tout chemin ne contenant pas l'identifiant de Penderie : même avec une faute de frappe, elle ne peut rien effacer d'autre. Les préférences passent par `defaults delete`, qui prévient macOS (il les garde aussi en mémoire).
4. **Le programme** : chaque `Penderie.app` à nous est retiré du Launchpad et de Spotlight (`lsregister -u`) puis effacé, avec les restes cachés d'une installation interrompue. Si macOS refuse (Penderie installée par une autre session, ou protégée), le script le dit et explique comment la mettre à la corbeille avec le Finder ; le code de sortie est alors 2.
5. **Fin** : le rappel que tes données sont gardées, comment les effacer toi-même, et un conseil pour l'icône gardée dans le Dock, qu'un script ne peut pas retirer proprement. Si rien n'était installé, le script le dit.

### Les notions de bash

| Notion | Exemple | Explication |
|---|---|---|
| Première ligne | `#!/bin/bash` | Dit au Mac quel programme doit lire ce script (on l'appelle le *shebang*) |
| Variable | `APP_NAME="Penderie.app"`, puis `"$APP_NAME"` | Pas d'espace autour du `=`. On lit la valeur avec `$`, **toujours entre guillemets** : sans eux, un chemin avec des espaces (« Application Support ») serait coupé en morceaux |
| Résultat d'une commande | `"$(id -u)"` | Remplacé par ce que la commande affiche |
| Condition | `if [ -d "$SOURCE_APP" ]; then … fi` | `[ … ]` est un test : `-d` dossier existant, `-e` fichier ou dossier existant, `-x` exécutable, `-w` modifiable, `-z` texte vide, `=` égalité de textes, `-lt` « plus petit que » pour des nombres |
| Aiguillage | `case "$answer" in [oOyY]*) … ;; esac` | Compare un texte à plusieurs modèles (`*` = n'importe quelle suite de caractères) |
| Boucle | `for app in "$SYSTEM_APP" "$USER_APP"; do … done` | Répète pour chaque élément |
| Fonction | `step() { printf … "$1"; }` | `$1`, `$2` : ce qu'on lui donne, dans l'ordre |
| Code de retour | `return 0`, `exit 2` | 0 = « oui » ou « réussi » ; autre chose = « non » ou « échec ». C'est ce que `if` teste |
| Et / ou | `[ -d "$X" ] && ! mv …` | `&&` : la suite seulement si ce qui précède a réussi ; `\|\|` : seulement s'il a échoué ; `!` inverse |
| Jeter les messages | `2>/dev/null` | Les messages d'erreur partent dans `/dev/null`, la « poubelle » du système |
| Lire au clavier | `read -r answer` | Attend une ligne tapée (Entrée) et la range dans `answer` |
| Fin de ligne | Unix (LF), `.gitattributes` | Un script bash avec des fins de ligne Windows ne s'exécute pas (le caractère invisible de plus est pris pour un morceau de commande) |
| Droit d'exécution | `chmod +x`, noté `100755` par Git | Sans lui, le Mac refuse d'ouvrir le script (« tu ne disposes pas des autorisations appropriées ») |

### Comment les scripts Mac ont été vérifiés

1. **Une relecture automatique** par **ShellCheck**, un outil qui repère les erreurs classiques de bash (guillemets oubliés, tests mal écrits…) : aucune remarque. GitHub la refait à chaque envoi (section 13).
2. **Des simulations** sous Linux, avec **bash 3.2**, la version des Mac : les commandes propres à macOS (`sw_vers`, `defaults`, `ditto`, `xattr`, `pgrep`, `open`, `tccutil`) ont été remplacées par des doublures, et les scripts lancés sous un compte ordinaire dans 35 situations : installation neuve (dans Applications, et dans `~/Applications` pour une session standard), réinstallation, mise à jour, version plus récente déjà installée (refus, Entrée seule, réponse incomprise, oui), autre programme du même nom, zip incomplet ou recompressé, macOS 10.15, Penderie ouverte, ancienne version impossible à effacer, Penderie installée par une session administratrice, copie qui échoue, lancement avec `sudo`, restes d'une installation interrompue ; puis désinstallation complète, aux deux endroits, annulée, sans rien d'installé, avec un autre programme du même nom, impossible… Au total 170 vérifications, dont, à chaque fois, que les données restent intactes.
3. **Un vrai essai sur des Mac** : à chaque fabrication, GitHub installe, ouvre, ferme et désinstalle Penderie sur trois Mac (section 10).

Restent à essayer sur le vrai Mac : « Ouvrir quand même », la question de macOS pour le dossier Téléchargements, la webcam, le glisser-déposer d'une photo, et les deux exports (l'image d'un look, le zip des données).

---

## 13. Git et GitHub

### Git : la machine à remonter le temps du projet

**Git** enregistre des **photos** successives du projet. Chaque photo s'appelle un **commit** et porte un message qui dit ce qui a changé. On peut revoir n'importe quelle photo, comparer deux photos, ou revenir en arrière.

| Mot | Ce que c'est |
|---|---|
| **Dépôt** (*repository*, « repo ») | Le projet + tout son historique (rangé dans un dossier caché `.git`) |
| **Commit** | Une photo du projet à un instant, avec un message |
| **Branche** | Une ligne d'historique. La principale s'appelle `main` |
| **Dépôt distant** (*remote*) | Une copie du dépôt sur un serveur, ici sur GitHub. Son nom court est `origin` |
| **Push** | Envoyer ses commits vers le dépôt distant |
| **Pull** | Récupérer les commits du dépôt distant |
| **Clone** | Télécharger un dépôt distant complet sur son ordinateur |
| **Étiquette** (*tag*) | Un nom posé sur un commit, par exemple `v0.9.0` : « cette photo-là, c'est la version 0.9.0 » |
| **Release** | Une page de GitHub consacrée à une version (une étiquette), avec un texte et des fichiers à télécharger, par exemple les zips |

Notre règle : **un commit par étape**, avec un message clair qui commence par « Étape N : ».

```mermaid
gitGraph
    commit id: "Étape 1 : préparation"
    commit id: "Étape 1 : décisions validées"
    commit id: "Étape 2 : base de données"
    commit id: "Étape 3 : numérisation"
    commit id: "Étape 4 : tenues et planning"
    commit id: "Étape 5 : galerie et export"
    commit id: "Étape 6 : statistiques et sauvegardes"
    commit id: "Étape 7 : packaging Windows"
    commit id: "Étape 8 : version Mac"
    commit id: "Étape 9 : relecture finale"
```

### Commandes utiles (dans le dossier du projet)

| Commande | Ce qu'elle montre ou fait |
|---|---|
| `git status` | Les fichiers modifiés depuis le dernier commit |
| `git log --oneline` | La liste des commits, un par ligne |
| `git show --stat HEAD` | Le dernier commit et les fichiers qu'il a touchés |
| `git diff` | Les modifications pas encore enregistrées, ligne par ligne |
| `git restore src/styles/theme.css` | Annule tes modifications non enregistrées sur ce fichier |
| `git pull` | Récupère les derniers commits de GitHub |
| `git add -A` puis `git commit -m "…"` | Enregistre toutes tes modifications dans un commit, avec son message |
| `git push` | Envoie tes commits sur GitHub |

### Les fins de ligne (`.gitattributes`)

Chaque système termine les lignes d'un fichier texte à sa façon : Windows par deux caractères invisibles, **CRLF** (« retour chariot » puis « saut de ligne », un souvenir des machines à écrire), macOS et Linux par un seul, **LF**. Git sait convertir quand il enregistre et quand il récupère les fichiers. Le fichier `.gitattributes` lui dit quoi faire :

```text
* text=auto              par défaut, Git choisit tout seul
*.ps1 text eol=crlf      scripts PowerShell : fins de ligne Windows
*.cmd text eol=crlf      fichiers de commandes : fins de ligne Windows (sinon, un goto peut se perdre)
*.sh text eol=lf         scripts macOS et Linux : fins de ligne Unix (sinon, ils ne s'exécutent pas)
*.command text eol=lf
*.png binary             fichiers binaires (images, polices, modèle) : jamais convertis
```

Git garde aussi le **droit d'exécution** des fichiers (noté `100755` au lieu de `100644`) : les deux scripts Mac et ceux du dossier `outils/` l'ont. Windows ne connaît pas ce droit, mais Git le conserve quand même dans l'historique : un clone sur ton PC puis un envoi ne le perdent pas.

Le dossier `livraison/`, où les scripts rangent les zips fabriqués, est dans `.gitignore` : un zip se refabrique à volonté, il n'a rien à faire dans l'historique (et il pèserait lourd).

### GitHub

**GitHub** est un site qui héberge des dépôts Git et offre des services autour : partage du code, suivi des versions (releases), et **GitHub Actions**, des ordinateurs qui travaillent pour le projet (voir ci-dessous).

Le dépôt de Penderie est **`Truconoru/penderie`** (`https://github.com/Truconoru/penderie`). Il a été créé **public** :

- tout le monde peut lire le code et son historique, et télécharger les zips fabriqués par GitHub Actions (avec un compte GitHub) ; personne d'autre que toi ne peut le modifier ;
- les ordinateurs de GitHub Actions sont **gratuits, sans limite** pour un dépôt public.

Un dépôt **privé** n'est visible que par toi et les personnes que tu invites. GitHub Actions y est gratuit dans une limite mensuelle : avec un compte gratuit, 12 dollars de calcul par mois, et les minutes de Mac coûtent cher (environ 6 centimes la minute, contre moins d'1 centime sous Linux), soit environ 190 minutes de Mac par mois. Une fabrication des zips en utilise une vingtaine, plus un quart d'heure de Windows, qui coûte aussi un peu : environ 8 fabrications par mois (voir `docs/GITHUB_PAS_A_PAS.md`). Sans moyen de paiement enregistré, GitHub arrête simplement les fabrications une fois la limite atteinte : **rien n'est jamais facturé**. On peut passer d'un mode à l'autre à tout moment (Settings, tout en bas, « Change repository visibility »).

Le code de Penderie ne contient aucune donnée personnelle (ni vêtements, ni photos, ni mot de passe) : tes données restent sur ton ordinateur, dans un autre dossier (section 4).

### GitHub Actions : des ordinateurs prêtés

Tu n'as pas de Mac, et Apple ne fournit ses outils de compilation que sur Mac. **GitHub Actions** résout le problème : à la demande, GitHub prête un ordinateur (Linux, Windows ou Mac), y récupère le projet, exécute une liste de commandes écrite à l'avance, puis efface l'ordinateur. C'est ce qu'on appelle l'**intégration continue** (*CI*, pour *Continuous Integration*) : chaque envoi est vérifié automatiquement, par une machine neuve, sans dépendre de ce qui traîne sur ton PC.

| Mot | Ce que c'est | Chez Penderie |
|---|---|---|
| **Workflow** | Un fichier qui décrit le travail à faire et quand le faire (format YAML, section 2) | `.github/workflows/verifications.yml` et `zips.yml` |
| **Déclencheur** (`on:`) | Ce qui lance le workflow | Un envoi (`push`), le bouton « Run workflow » (`workflow_dispatch`), une étiquette de version |
| **Job** | Un morceau du travail, sur **un** ordinateur | « Zip Mac », « Essai du zip Mac », « Zip Windows » |
| **Runner** | L'ordinateur prêté | `ubuntu-24.04`, `macos-15` (puce Apple), `macos-15-intel`, `macos-26`, `windows-2025` |
| **Step** (étape) | Une commande ou une action toute faite | « Fabriquer le zip (outils/fabriquer-zip-macos.sh) » |
| **Action** | Une étape toute faite, publiée par GitHub | `actions/checkout` (récupérer le projet), `actions/upload-artifact` (garder un fichier) |
| **Run** | Une exécution du workflow, avec ses messages | Une ligne de l'onglet « Actions », avec une coche verte ou une croix rouge |
| **Artifact** | Un fichier gardé à la fin d'un run, à télécharger | Les zips et les captures d'écran (gardés 90 jours) |
| **Cache** | Des fichiers gardés d'un run à l'autre pour aller plus vite | Les bibliothèques Rust déjà téléchargées ou compilées |

Les deux workflows de Penderie :

```mermaid
flowchart TD
    PUSH["Tu envoies tes commits<br/>(git push)"] --> V["Vérifications<br/>(Linux, 1 à 3 minutes,<br/>une dizaine la première fois)"]
    V --> V1["npm ci, check, build"]
    V --> V2["cargo fmt, clippy, test"]
    V --> V3["Info.plist, licences, ShellCheck"]
    BTN["Bouton Run workflow<br/>ou étiquette v0.9.0"] --> M["Zip Mac<br/>(Mac à puce Apple)"]
    BTN --> W["Zip Windows<br/>(bonus)"]
    M --> MZ[("Penderie-0.9.0-macos.zip")]
    M --> E1["Essai sur ce Mac"]
    MZ --> E2["Essai sur un Mac Intel"]
    MZ --> E3["Essai sur le macOS le plus récent"]
    W --> WZ[("Penderie-0.9.0-windows-x64.zip")]
    W --> E4["Essai sur ce Windows"]
```

- **« Vérifications »** tourne à **chaque envoi**, sur Linux : les mêmes vérifications qu'à la fin de chaque étape (types de l'interface, compilation, présentation du code, analyse clippy, les tests, licences à jour, relecture des scripts Mac), plus, en tout premier, la lecture de `src-tauri/Info.plist` (une seconde, exercice 10). Une croix rouge veut dire qu'une vérification a échoué : clique dessus pour lire le message.
- **« Fabriquer les zips »** tourne **à la demande**, parce qu'il est long (une vingtaine de minutes) : il fabrique le zip Mac avec `outils/fabriquer-zip-macos.sh` (section 10), l'essaie sur trois Mac avec `outils/essayer-zip-macos.sh`, et, en bonus, fait la même chose pour Windows avec les scripts du PC.

Quelques précautions prises dans ces fichiers, pour la sécurité et pour qu'ils restent fiables dans le temps :

- **`permissions: contents: read`** : les ordinateurs prêtés ne peuvent que lire le projet. Aucun « secret » (mot de passe, clé) ne leur est confié : il n'y en a pas besoin.
- **Des versions fixées** : la version de Rust (`RUST_VERSION: "1.97.0"`), les systèmes (`macos-15` plutôt que « le plus récent »), les actions de GitHub (`@v7`…). Sans cela, une nouvelle version sortie entre deux runs pourrait faire échouer une fabrication qui marchait la veille.
- **Le zip est gardé tel quel** (`archive: false`) : sinon, GitHub le remettrait dans un autre zip, qui perdrait les droits d'exécution (section 10).
- **Un délai maximal** (`timeout-minutes`) : un run bloqué est arrêté au lieu de tourner pendant des heures.

Le pas à pas (lancer la fabrication, récupérer le zip, le donner) est dans **`docs/GITHUB_PAS_A_PAS.md`**.

---

## 14. « Comment je modifie X ? »

Avant chaque exercice : lance l'application avec `npm run tauri dev` et garde-la ouverte. Pour annuler un exercice : `git restore <nom du fichier>`.

### Exercice 1 : changer la couleur d'accent (interface, CSS)

- **But :** voir qu'une seule ligne change la couleur partout.
- **Fichier :** `src/styles/theme.css`
- **À faire :** remplace `--color-accent: #2f5d50;` par `--color-accent: #8a3b5c;` (un prune), puis enregistre.
- **Ce que tu dois voir :** le carré du logo en haut du menu, le filtre sélectionné (« Tout ») et le contour de la carte sélectionnée deviennent prune **sans relancer** l'application (rechargement à chaud).
- **Bonus :** le thème sombre a ses propres couleurs, dans le bloc `:root[data-theme="dark"]` plus bas dans le même fichier. Change aussi `--color-accent` à cet endroit, puis passe en thème sombre avec le bouton soleil / lune.
- **Ce que tu apprends :** les **variables CSS** centralisent les couleurs ; c'est ce qui a rendu le thème sombre facile à faire.

### Exercice 2 : ajouter une couleur à la palette (cœur, Rust)

- **But :** modifier le cœur Rust et voir la recompilation.
- **Fichier :** `src-tauri/src/colors.rs`
- **À faire :** dans la liste `PALETTE`, juste avant la ligne `];` qui la termine, ajoute cette ligne, puis enregistre :

```rust
    NamedColor { name: "Lavande", hex: "#B9A7D6" },
```

- **Ce que tu dois voir :** dans le Terminal, Cargo recompile (quelques secondes), puis l'application redémarre. Choisis un vêtement et clique sur « Modifier la fiche » : une 21e pastille, lavande, apparaît au bout de la palette (laisse la souris dessus pour voir son nom). Choisis-la et enregistre : la pastille de la carte devient lavande.
- **Pour aller plus loin :** remplace le code par `"#B9A7G6"` (G n'est pas un chiffre hexadécimal, voir « Code couleur » dans le glossaire). Après la recompilation, choisis cette pastille et enregistre : Rust refuse la fiche avec le message « Le code de la couleur est invalide. ». Ferme ensuite l'application et lance `cargo test` dans le dossier `src-tauri` : deux tests échouent. `la_palette_est_valide` le dit clairement : « code invalide pour Lavande ». `retrouve_chaque_couleur_de_la_palette`, qui fabrique une photo unie de chaque pastille pour vérifier que la détection des couleurs la reconnaît, s'arrête aussi : il ne sait pas lire « G6 ». Les tests attrapent ce genre d'erreur avant qu'elle n'arrive dans l'application.
- **Ce que tu apprends :** l'interface et le cœur sont deux programmes différents ; le cœur doit être **recompilé** à chaque modification. La palette n'est définie qu'à un seul endroit, côté Rust : l'interface la demande avec la commande `color_palette`.

### Exercice 3 : ajouter une catégorie « Robes » (base de données, SQL)

- **But :** faire évoluer la base de données **sans rien perdre**, avec une migration (section 4).
- **Fichiers :** un nouveau fichier `src-tauri/migrations/004_robes.sql`, et `src-tauri/src/db.rs`.
- **À faire :** crée le fichier `src-tauri/migrations/004_robes.sql` avec ce contenu (les migrations n° 1 à n° 3 existent déjà : la tienne sera la n° 4) :

```sql
-- Migration 4 : ajoute la catégorie « Robes ».
INSERT INTO categories (code, label, label_plural, sort_order)
VALUES ('dress', 'Robe', 'Robes', 6);
```

Puis, dans `src-tauri/src/db.rs`, ajoute ce fichier à la liste `MIGRATIONS`, qui devient :

```rust
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_garde_robe.sql"),
    include_str!("../migrations/002_tenues.sql"),
    include_str!("../migrations/003_galerie.sql"),
    include_str!("../migrations/004_robes.sql"),
];
```

- **Ce que tu dois voir :** après la recompilation, un filtre **« Robes »** apparaît au-dessus de la grille, et la catégorie « Robe » est proposée dans « Modifier la fiche ». Tes vêtements sont toujours là : la base a été **complétée**, pas recréée.
- **Ce que tu apprends :** les catégories sont des **données** (des lignes de la table `categories`), pas du code : l'interface affiche ce que la base contient. Et une migration fait évoluer une base existante.
- **Remarque :** si tu lances `cargo test`, deux tests échouent : `une_base_neuve_recoit_toutes_les_migrations`, qui vérifie qu'il y a 5 catégories, et `repartition_par_categorie_et_par_couleur` (dans `stats.rs`), qui attend la liste exacte des catégories des statistiques, vides comprises. Ici, le changement est voulu : il faudrait donc mettre ces tests à jour (6 catégories au lieu de 5, et `("Robes", 0, 0)` au bout de la liste attendue).
- **Et dans l'écran Tenues ?** Une robe y est rangée avec les accessoires : Penderie ne connaît que 4 emplacements principaux (`MAIN_SLOTS`, dans `src/lib/composer.svelte.ts` et `src-tauri/src/outfits.rs`). Lui donner sa vraie place (une robe remplace le haut et le bas) demanderait de modifier ces deux fichiers : un bon exercice pour plus tard.

**Pour annuler** (application fermée) : supprime le fichier `004_robes.sql`, tape `git restore src-tauri/src/db.rs`, puis supprime le dossier `data` **de développement** : `%LOCALAPPDATA%\Penderie-dev\data` sous Windows, `~/Library/Application Support/Penderie-dev/data` sous macOS. Il ne contient que des données d'essai, et sera recréé avec les exemples au lancement suivant. Pourquoi ce dernier geste ? Ta base d'essai a déjà reçu la migration n° 4. Sans lui, Penderie y verrait une base « plus récente » qu'elle et refuserait d'y toucher : c'est la protection décrite à la section 4.

### Exercice 4 : ajouter la taille à la fiche (toute la chaîne)

- **But :** suivre le trajet complet d'une information : base de données → Rust → pont → TypeScript → écran.
- **Durée :** compte une heure. Fais d'abord les exercices 2 et 3, et annule l'exercice 3 avant de commencer.

**1. La base.** Crée `src-tauri/migrations/004_taille.sql` et ajoute-le à la fin de la liste `MIGRATIONS` de `db.rs`, comme à l'exercice 3 :

```sql
-- Migration 4 : la taille du vêtement (facultative), par exemple « M » ou « 42 ».
ALTER TABLE garments ADD COLUMN size TEXT;
```

**2. Rust, la forme de la fiche** (`src-tauri/src/garments.rs`). Sous la ligne `pub brand: Option<String>,`, qui apparaît deux fois (dans `Garment` et dans `GarmentInput`), ajoute :

```rust
    pub size: Option<String>,
```

Et dans `CleanInput`, sous `brand: Option<String>,`, ajoute `size: Option<String>,`.

**3. Rust, la lecture.** Dans `SELECT_GARMENTS`, ajoute la colonne : `g.brand,` devient `g.brand, g.size,`. Dans la fonction `read_row`, sous `brand: row.get("brand")?,`, ajoute :

```rust
        size: row.get("size")?,
```

**4. Rust, la vérification.** À la fin de la fonction `validate`, dans `Ok(CleanInput { … })`, sous `brand: brand.map(str::to_string),`, ajoute (on retire les espaces, et une taille vide devient « rien ») :

```rust
        size: input.size.as_deref().map(str::trim).filter(|size| !size.is_empty()).map(str::to_string),
```

**5. Rust, l'écriture.** Les `?N` d'une requête sont remplis, dans l'ordre, par les valeurs de `params![…]` : `?1` reçoit la 1re, `?2` la 2e, etc.

- Dans la fonction `insert` : ajoute `, size` à la fin de la liste des colonnes (après `is_sample`), `, ?8` à la fin de `VALUES (…)`, et `clean.size` à la fin de `params![…]` (après `is_sample`, avec une virgule).
- Dans la fonction `update` : remplace `updated_at = datetime(…)` par `size = ?7, updated_at = datetime(…)`, et ajoute `clean.size` à la fin de `params![…]` (après `id`).

**6. Suivre le compilateur.** Lance l'application : Rust signale (en rouge) chaque endroit où une `GarmentInput` est fabriquée sans taille, avec le message `` missing field `size` ``. Il y en a un dans `samples.rs`, et plusieurs dans les tests (`garments.rs`, `outfits.rs`, `samples.rs`, `scan/mod.rs`, `looks.rs`, `moodboards.rs`, `export.rs`, `stats.rs`, `archive.rs`, `restore.rs`), que `cargo test` signalera. À chacun, ajoute `size: None,` sous la ligne `brand: …` (`None` = « pas de taille »). Dans `suggestions.rs`, les tests fabriquent directement des fiches `Garment` : ajoute-leur aussi `size: None,`.

**7. TypeScript** (`src/lib/api.ts`). Sous `brand: string | null;`, qui apparaît deux fois (dans `Garment` et dans `GarmentInput`), ajoute `size: string | null;`. Lance `npm run check` : il signale les deux écrans qui fabriquent une fiche, « Modifier la fiche » (`src/screens/wardrobe/GarmentForm.svelte`) et la dernière étape de « Numériser » (`src/screens/scan/DetailsStep.svelte`) : ils n'envoient pas encore la taille.

**8. Les champs** (`src/screens/wardrobe/GarmentFields.svelte`). Les champs d'une fiche sont dans ce composant, que les deux écrans affichent. Trois ajouts, chacun juste sous son équivalent pour la marque (`brand`) : dans la liste des `$props()`, dans la description de leurs types, puis après le bloc `<div class="field">` du champ « Marque » :

```svelte
size = $bindable(),
```

```svelte
size: string;
```

```svelte
<div class="field">
  <label for="{uid}-size">Taille <span class="optional">(facultatif)</span></label>
  <input id="{uid}-size" class="input" bind:value={size} maxlength="10" autocomplete="off" />
</div>
```

Relance `npm run check` : il signale maintenant aussi que les deux écrans ne donnent pas la taille au composant.

**9. Les deux écrans.** Dans `GarmentForm.svelte`, trois ajouts, chacun juste sous son équivalent pour la marque :

```svelte
let size = $state(initial.size ?? "");
```

```svelte
size: size.trim() || null,
```

```svelte
bind:size
```

Dans `DetailsStep.svelte`, les mêmes, sauf le premier, qui devient `let size = $state("");` : un vêtement qu'on numérise n'a pas encore de taille. `bind:size` « lie » la variable de l'écran à celle du composant : ce que tu tapes dans le champ arrive dans `size`. Relance `npm run check` : il ne trouve plus rien.

**10. Le panneau de détail** (`src/screens/wardrobe/GarmentDetail.svelte`). Dans `<dl class="facts">`, après le bloc `<div>` des saisons, ajoute :

```svelte
{#if garment.size}
  <div>
    <dt>Taille</dt>
    <dd>{garment.size}</dd>
  </div>
{/if}
```

- **Ce que tu dois voir :** dans « Modifier la fiche », un champ « Taille » sous « Marque ». Tape « M » et enregistre : la ligne « Taille : M » apparaît dans le panneau de droite, sous les saisons. Ferme et relance l'application : la taille est toujours là, elle est bien dans la base. Le même champ apparaît à la dernière étape de « Numériser ».
- **Ce que tu apprends :** une information traverse quatre couches (base, Rust, pont, interface). Le compilateur Rust et `npm run check` signalent beaucoup d'oublis, mais pas tous : une colonne oubliée dans une requête SQL ne se voit qu'à l'usage. C'est pour cela qu'on écrit des tests.
- **Pour aller plus loin :** dans `validate`, refuse une taille de plus de 10 caractères, sur le modèle de la marque.

**Pour annuler** (application fermée) : supprime `004_taille.sql`, puis tape :

```bash
git restore src-tauri/src/db.rs src-tauri/src/garments.rs src-tauri/src/samples.rs src-tauri/src/outfits.rs src-tauri/src/suggestions.rs src-tauri/src/scan/mod.rs src-tauri/src/looks.rs src-tauri/src/moodboards.rs src-tauri/src/export.rs src-tauri/src/stats.rs src-tauri/src/archive.rs src-tauri/src/restore.rs src/lib/api.ts src/screens/wardrobe/GarmentFields.svelte src/screens/wardrobe/GarmentForm.svelte src/screens/scan/DetailsStep.svelte src/screens/wardrobe/GarmentDetail.svelte
```

Supprime enfin le dossier `data` de développement, comme à l'exercice 3.

### Exercice 5 : changer la taille des photos enregistrées (cœur, une constante)

- **But :** comprendre le compromis entre la qualité d'une image et la place qu'elle prend, et suivre le trajet d'une photo (section 5).
- **Fichier :** `src-tauri/src/scan/mod.rs`
- **À faire :** remplace `const SAVED_SIZE: u32 = 1024;` par `const SAVED_SIZE: u32 = 200;`, puis enregistre. Cargo recompile et l'application redémarre.
- **Ce que tu dois voir :** numérise un vêtement. Dans la garde-robe, sa grande photo, dans le panneau de droite, est floue, alors que la petite carte de la grille reste à peu près correcte. Clique sur « Ouvrir le dossier des données » (en bas du menu), puis ouvre `photos` : le nouveau fichier pèse quelques dizaines de Ko, au lieu de quelques centaines pour les autres.
- **Pour aller plus loin :** essaie `2000`. Les photos enregistrées ne dépassent pourtant pas 1 280 pixels : la photo a déjà été réduite **dès sa lecture**, par la constante `WORKING_SIZE` de `src-tauri/src/scan/photo.rs`. Pour garder plus de détails, il faudrait augmenter les deux. Le détourage ne serait pas plus lent (le modèle regarde toujours 320 × 320 pixels), mais la retouche et l'enregistrement, si, et la mémoire utilisée grandirait.
- **Bonus :** si tu as fait l'exercice 2, photographie un vêtement mauve clair : « Lavande » peut maintenant faire partie des couleurs proposées. La détection compare la photo à **toute** la palette, nouvelles couleurs comprises.
- **Ce que tu apprends :** une constante bien nommée, définie à un seul endroit, règle tout un comportement. Et un réglage dépend parfois d'un autre, placé ailleurs : c'est en suivant le trajet des données qu'on le découvre.

**Pour annuler** : `git restore src-tauri/src/scan/mod.rs`. Les photos déjà enregistrées en petit le restent : supprime ces vêtements d'essai dans l'application, ou le dossier `data` de développement, comme à l'exercice 3.

### Exercice 6 : changer la chance d'avoir un accessoire (cœur, le hasard)

- **But :** lire un petit algorithme et changer son comportement (section 6).
- **Fichier :** `src-tauri/src/suggestions.rs`, fonction `surprise`.
- **À faire :** repère cette ligne :

```rust
            if candidates.is_empty() || (slot == ACCESSORY_SLOT && !random.coin_flip()) {
```

Elle se lit : « s'il n'y a aucun vêtement possible, **ou** si c'est l'emplacement des accessoires **et** que le pile ou face a dit non, on passe à l'emplacement suivant ». Remplace `!random.coin_flip()` par `random.below(4) != 0`. `below(4)` tire un nombre de 0 à 3 : il est différent de 0 trois fois sur quatre. L'accessoire est donc sauté trois fois sur quatre, et n'arrive plus qu'**une fois sur quatre**.

- **Ce que tu dois voir :** après la recompilation, dans l'écran Tenues (saison Hiver, avec les exemples), clique une dizaine de fois sur « Surprends-moi » : un accessoire apparaît bien plus rarement qu'avant.
- **Pour aller plus loin :** pour avoir un accessoire **à chaque fois**, remplace toute la parenthèse `(slot == ACCESSORY_SLOT && …)` par `false`. Puis lance `cargo test` : tout passe encore, car les tests vérifient les règles (la saison, les cadenas), pas la fréquence des accessoires. Autre réglage facile : `SUGGESTION_COUNT`, en haut du même fichier, fixe le nombre de suggestions (3).
- **Ce que tu apprends :** un « hasard » d'ordinateur, c'est un calcul qu'on peut doser. Et une règle bien isolée (une ligne, une fonction) se change sans casser le reste.

**Pour annuler** : `git restore src-tauri/src/suggestions.rs`.

### Exercice 7 : changer le fond de l'image exportée (interface, une constante)

- **But :** voir comment l'image d'un look est dessinée, et la personnaliser.
- **Fichier :** `src/lib/lookImage.ts`.
- **À faire :** en haut du fichier, la constante `COLORS` donne les couleurs de l'image :

```ts
const COLORS = {
  background: "#F4F2EE",
  board: "#FFFFFF",
  border: "#DDD8CF",
  text: "#1C1B19",
  muted: "#6B675F",
  accent: "#2F5D50",
};
```

`background` est le fond de l'image, `board` la planche sur laquelle les pièces sont posées, `border` le contour de la planche. `accent` colore les occasions, `text` le nom du look et `muted` la liste des pièces. Remplace `"#F4F2EE"` par `"#E8B04B"` (le jaune du bouton « Numériser »), enregistre, puis exporte un look depuis la Galerie.

- **Ce que tu dois voir :** l'image enregistrée a maintenant un cadre jaune autour de la planche blanche. La galerie, à l'écran, n'a pas changé : ces couleurs ne servent qu'à l'image.
- **Ce que tu apprends :** l'image est **dessinée par du code**, élément par élément, dans un canvas (section 7). Des constantes bien nommées permettent de changer son apparence sans toucher au dessin lui-même.
- **Pour aller plus loin :** `WIDTH` (1200) est la largeur de l'image, en pixels. Passe-la à 2400 : l'image est deux fois plus grande, mais le texte paraît deux fois plus petit, car la taille des polices est écrite en pixels (`LABEL_FONT`, `TITLE_FONT`, `TEXT_FONT`). Pour garder les proportions, il faudrait les doubler aussi.

**Pour annuler** : `git restore src/lib/lookImage.ts`.

### Exercice 8 : changer le nombre de sauvegardes gardées (cœur, un réglage)

- **But :** voir comment un réglage traverse l'application (l'interface propose, Rust vérifie, la base garde), et ce que fait un test quand on change une règle (section 8).
- **Fichier :** `src-tauri/src/settings.rs`.
- **À faire :** en haut du fichier, trois endroits décrivent ce réglage :

```rust
const ALLOWED: &[(&str, &[&str])] = &[
    // …
    ("backup_keep", &["3", "5", "10", "20"]),
];

pub const BACKUP_KEEP_CHOICES: &[u32] = &[3, 5, 10, 20];

pub const BACKUP_KEEP_DEFAULT: u32 = 5;
```

`BACKUP_KEEP_CHOICES` est la liste des boutons affichés dans « Tes données ». `ALLOWED` est la liste des valeurs que Rust accepte d'enregistrer (écrites en texte, comme tout ce qui est rangé dans la table `settings`). `BACKUP_KEEP_DEFAULT` est le nombre gardé tant que tu n'as rien choisi. Commence par ajouter 7 aux boutons seulement : dans `BACKUP_KEEP_CHOICES`, remplace `&[3, 5, 10, 20]` par `&[3, 5, 7, 10, 20]`, puis enregistre.

- **Ce que tu dois voir :** après la recompilation, l'écran « Tes données » affiche un bouton « 7 ». Clique dessus : un message sur fond rouge dit « Valeur refusée pour le réglage « backup_keep ». » L'interface propose 7, mais Rust, qui garde la porte de la base, ne l'accepte pas. Ajoute maintenant `"7"` dans `ALLOWED` (`&["3", "5", "7", "10", "20"]`), enregistre, et clique à nouveau : c'est accepté.
- **Puis lance les tests** (`cargo test`, dans `src-tauri`) : `refuse_les_reglages_inconnus` **échoue**. Il vérifiait justement que 7 était refusé (`assert!(set(&connection, "backup_keep", "7").is_err());`). Ce n'est pas une catastrophe : le test te rappelle une règle que tu viens de changer volontairement. Remplace `"7"` par `"8"` dans ce test, relance : tout passe.
- **Pour aller plus loin :** remplace `BACKUP_KEEP_DEFAULT: u32 = 5` par `7`. Sur des données où tu n'as jamais choisi de nombre, c'est maintenant « 7 » qui est sélectionné. Le test `reglages_des_sauvegardes` passe toujours : il compare avec le nom de la constante, pas avec le chiffre 5.
- **Ce que tu apprends :** une même règle est écrite à plusieurs endroits (les boutons, la vérification, les tests), qui doivent rester d'accord. C'est Rust qui a le dernier mot : une interface qui se tromperait ne pourrait rien enregistrer d'interdit.

**Pour annuler** : `git restore src-tauri/src/settings.rs`. Si tu avais choisi 7 dans l'application, Penderie revient d'elle-même à 5 : une valeur qui n'est plus dans la liste est ignorée (fonction `backup_keep`).

### Exercice 9 : changer le texte du raccourci (script d'installation, encodage)

- **But :** modifier un script livré dans le zip, refabriquer le zip et vérifier le résultat comme le ferait la personne qui le reçoit ; voir pourquoi l'encodage d'un fichier compte (section 12).
- **Fichier :** `packaging/windows/setup.ps1`.
- **Avant de commencer :** pas besoin de `npm run tauri dev` pour cet exercice. Ferme Penderie si elle est ouverte : l'installation attend qu'elle soit fermée.
- **À faire :** dans VS Code, ouvre le fichier et cherche (`Ctrl+F`) la ligne :

```powershell
$shortcut.Description = 'Penderie : ta garde-robe, sur ton ordinateur'
```

Remplace le texte entre apostrophes, par exemple par `'Penderie : mes vêtements et mes tenues'`. Si ton texte contient lui-même une apostrophe (« l'armoire »), double-la (`'l''armoire'`) : sinon PowerShell croirait que le texte s'arrête là. Avant d'enregistrer, regarde en bas à droite de VS Code : il doit être écrit **UTF-8 with BOM**. Enregistre.

Double-clique ensuite sur `outils\fabriquer-zip-windows.cmd`, dans le dossier du projet (quelques minutes : le Rust n'a presque rien à recompiler). Ouvre le dossier `livraison\Penderie-0.9.0-windows-x64` : c'est le contenu du zip avant compression, inutile d'extraire quoi que ce soit. Double-clique sur **Installer Penderie**.

- **Ce que tu dois voir :** passe la souris sur l'icône « Penderie » du Bureau : une info-bulle affiche ton nouveau texte. Il apparaît aussi dans clic droit sur l'icône, **Propriétés**, case « Commentaire ».
- **Pour aller plus loin :** dans VS Code, clique sur « UTF-8 with BOM » en bas à droite, choisis « Save with Encoding » (« Enregistrer avec l'encodage »), puis **UTF-8** (sans BOM). Relance la fabrication du zip : elle s'arrête tout de suite, en rouge, avec « packaging\windows\setup.ps1 doit être enregistré en « UTF-8 avec BOM » ». Sans ce garde-fou, le zip partirait avec un script dont tous les accents s'afficheraient mal chez la personne qui le reçoit (« Vérifications » deviendrait « VÃ©rifications »). Remets « UTF-8 with BOM », enregistre, relance : tout repart.
- **Ce que tu apprends :** un script livré est un simple fichier texte, qu'on modifie comme le reste du code, mais dont on ne voit l'effet qu'**après** l'installation : il faut refabriquer le zip et installer pour vérifier. Et un fichier texte n'est pas qu'une suite de lettres : son encodage compte, surtout pour les outils anciens comme Windows PowerShell 5.1.

**Pour annuler** : `git restore packaging/windows/setup.ps1`, puis refabrique le zip et réinstalle (ou garde ton texte : il ne change rien d'autre).

### Exercice 10 : changer la phrase de la caméra sur Mac (Info.plist, GitHub Actions)

- **But :** faire tout le trajet d'une modification de la version Mac, sans Mac : modifier un fichier, l'enregistrer dans un commit, l'envoyer sur GitHub, faire fabriquer le zip par un Mac prêté, puis lire le résultat dans ses messages (section 13).
- **Fichier :** `src-tauri/Info.plist` (section 3, « Sur Mac : ce qui change »).
- **Avant de commencer :** le projet doit venir de GitHub (`docs/GITHUB_PAS_A_PAS.md`, partie 2 : cloner, et dire à Git qui tu es).
- **À faire :** dans VS Code, ouvre `src-tauri/Info.plist`. Sous la ligne `<key>NSCameraUsageDescription</key>`, change le texte entre `<string>` et `</string>` (garde ces deux balises), par exemple :

```xml
<string>Penderie a besoin de la caméra pour photographier tes vêtements. Rien ne quitte ce Mac.</string>
```

Enregistre. Dans le Terminal, dans le dossier du projet, enregistre la modification dans un commit, puis envoie-la :

```powershell
git add -A
```

```powershell
git commit -m "Mac : nouvelle phrase pour la caméra"
```

```powershell
git push
```

Sur GitHub, lance ensuite « Fabriquer les zips » (`docs/GITHUB_PAS_A_PAS.md`, partie 3).

- **Ce que tu dois voir :** dans l'onglet **Actions**, le run « Vérifications » de ton commit passe au vert ; son étape « Fiche du programme Mac (src-tauri/Info.plist) » affiche déjà ta phrase. Un quart d'heure plus tard, dans le run « Fabriquer les zips », ouvre le job « Zip Mac », puis l'étape « Fabriquer le zip (outils/fabriquer-zip-macos.sh) » : la ligne « Texte de la demande d'accès à la caméra » affiche ta phrase, lue cette fois dans le `Penderie.app` compilé. C'est elle que le Mac montrera, la première fois que la personne cliquera sur « Utiliser la webcam ».
- **Pour aller plus loin :** remplace ta phrase par `Penderie & la caméra`, puis envoie (`git add -A`, `git commit -m "Essai"`, `git push`). En moins d'une minute, « Vérifications » passe au **rouge**, avec « src-tauri/Info.plist est illisible : not well-formed (invalid token) » : en XML, `&` est un caractère spécial (il annonce un code comme `&amp;`), et le fichier n'est plus valide. Sans cette vérification, l'erreur n'apparaîtrait qu'au bout d'un quart d'heure, sur le Mac de « Fabriquer les zips ». Écris `&amp;` à la place de `&` (c'est ainsi que XML écrit ce caractère ; le Mac affichera bien « & »), puis envoie de nouveau : tout repasse au vert.
- **Ce que tu apprends :** sans Mac, on modifie la version Mac comme le reste du code ; c'est GitHub Actions qui la compile et la vérifie, et ses messages remplacent l'écran qu'on n'a pas. Les vérifications rapides passent d'abord, à chaque envoi, pour qu'une faute de frappe se voie en une minute plutôt qu'en quinze.

**Pour annuler** : remets l'ancienne phrase (`git revert --no-edit HEAD` crée un commit qui annule le dernier ; s'il y en a plusieurs, remets simplement le texte à la main), puis enregistre et envoie comme ci-dessus.

---

## 15. Glossaire

| Terme | Définition simple |
|---|---|
| **Algorithme** | Une suite d'étapes précises pour résoudre un problème : tirer une tenue au hasard, trier les vêtements du plus délaissé au moins délaissé… |
| **Application de bureau** | Un programme qui s'ouvre dans sa propre fenêtre sur l'ordinateur (par opposition à un site web) |
| **Archive (zip)** | Un seul fichier qui en contient plusieurs, souvent compressés. Les exports et les sauvegardes de Penderie sont des archives zip, que tous les systèmes savent ouvrir (section 8), tout comme la version de Penderie à donner (section 12) |
| **Arrière-plan (tâche en)** | Un travail que Rust fait à côté, pendant que la fenêtre reste utilisable : exporter, sauvegarder, importer. On parle aussi de *thread* (fil d'exécution) |
| **Artifact** | Un fichier gardé par GitHub Actions à la fin d'un run, à télécharger pendant 90 jours : les zips de Penderie et les captures d'écran des essais (section 13) |
| **Assembleur** | Le langage le plus proche du processeur, à peine plus lisible que du binaire ; c'est aussi le nom du programme qui le traduit (`ml64.exe` chez Microsoft). La bibliothèque de calcul de tract en contient, pour aller vite (section 10) |
| **Asynchrone (`async`)** | Se dit d'une fonction qui peut attendre (le disque, la base) sans bloquer le reste du programme |
| **Base de données** | Un ensemble d'informations rangées en tables, qu'on peut interroger rapidement. Dans Penderie : le fichier `penderie.db` |
| **bash** | Le langage des scripts du Terminal, sur Mac et sous Linux. Le Mac fournit une version de 2006, la 3.2 : les scripts de Penderie s'en contentent (section 12) |
| **Binaire universel** | Un programme Mac qui contient deux versions de lui-même : une pour les Mac à puce Apple, une pour les Mac Intel. Le Mac choisit la bonne au lancement (section 10) |
| **Blob** | Un paquet d'octets gardé en mémoire par la page (une photo, une image). Son adresse `blob:…` appartient à la page elle-même (section 7) |
| **Bombe zip** | Un zip piégé, minuscule, qui se « décompresse » en milliards d'octets pour remplir le disque. Penderie compte ce qu'elle décompresse et s'arrête bien avant (section 8) |
| **Brouillon (numérisation)** | Une photo déjà analysée, gardée en mémoire par Rust en attendant « Enregistrer ». Rien n'est écrit sur le disque avant |
| **Build Tools (C++)** | Outils de Microsoft nécessaires pour fabriquer un `.exe` sous Windows (dont l'éditeur de liens) |
| **Bundle (`.app`)** | Le paquet d'un programme Mac : un dossier, `Penderie.app`, que le Finder montre comme un seul fichier. Il contient le programme, son icône et sa fiche `Info.plist` (section 10) |
| **Cache (d'affichage)** | Des fichiers que la WebView garde pour afficher plus vite : dans `%LOCALAPPDATA%\fr.penderie.garderobe` sous Windows, dans plusieurs dossiers de `~/Library` sur Mac (`Caches`, `WebKit`…). Ils ne contiennent aucun vêtement ; la désinstallation les supprime |
| **Cadenas (emplacement gardé)** | Le bouton qui « garde » un emplacement de la tenue : « Surprends-moi » n'y touche pas |
| **Canal alpha** | La quatrième valeur d'un pixel, après le rouge, le vert et le bleu : son opacité (0 = transparent, 255 = opaque) |
| **Canvas** | Une zone de la page où le code dessine pixel par pixel. L'éditeur de contour en utilise un, et l'image d'un look y est dessinée avant d'être enregistrée (section 7) |
| **Capability (permission)** | Dans Tauri, un droit précis accordé à l'interface. Sans permission, l'interface ne peut rien demander au système |
| **Cargo** | Le gestionnaire de projets de Rust : il télécharge les bibliothèques, compile, lance les tests |
| **cargo-about** | L'outil qui rassemble les licences des bibliothèques Rust utilisées par Penderie, pour les joindre au zip (section 10) |
| **CDN** | Un serveur sur internet qui distribue des fichiers (polices, scripts). Penderie n'en utilise **aucun** |
| **CI (intégration continue)** | Des vérifications faites automatiquement, par un ordinateur neutre, à chaque envoi du projet. Chez Penderie : le workflow « Vérifications » de GitHub Actions (section 13) |
| **CLAUDE.md** | Un fichier de notes que Claude Code lit automatiquement au début de chaque session : il y retrouve les règles et les décisions du projet |
| **Clé étrangère** | Une colonne qui pointe vers une ligne d'une autre table (par exemple, la catégorie d'un vêtement) |
| **Clé primaire** | La colonne qui identifie chaque ligne d'une table de façon unique (souvent `id`) |
| **Cloner** | Télécharger un dépôt Git complet, fichiers et historique, en gardant le lien avec l'original : `git clone https://github.com/Truconoru/penderie.git` (section 13) |
| **Code couleur (hexadécimal)** | Une couleur écrite `#` suivi de 6 caractères : deux pour le rouge, deux pour le vert, deux pour le bleu (`#2F5D50` = le vert de Penderie). Chaque caractère est un chiffre de 0 à 9 ou une lettre de A à F |
| **Code de sortie** | Le nombre qu'un programme ou un script renvoie en se terminant : 0 = tout va bien, autre chose = un problème. « Installer Penderie.cmd » lit celui de `setup.ps1` (section 12) |
| **COM (objet)** | Un composant de Windows qu'un programme ou un script peut utiliser. `WScript.Shell` sait fabriquer et lire les raccourcis (section 12) |
| **Commande (Tauri)** | Une fonction Rust que l'interface a le droit d'appeler avec `invoke` |
| **Commit** | Une photo du projet enregistrée par Git, avec un message |
| **Compilateur** | Le programme qui traduit le code source en instructions pour le processeur |
| **Compilation croisée** | Fabriquer sur un système un programme destiné à un autre : un `.exe` Windows compilé sous Linux, par exemple (section 10) |
| **Composant** | Un morceau d'interface réutilisable, dans son propre fichier `.svelte` (par exemple, la carte d'un vêtement) |
| **Compression** | Écrire les mêmes informations en moins d'octets, en profitant des répétitions. La base se compresse bien ; une photo PNG ou JPEG est déjà compressée |
| **Contrôle intelligent des applications** | (*Smart App Control*) Une protection de Windows 11, plus stricte que SmartScreen. Quand elle est activée, elle bloque les programmes non signés et inconnus, comme Penderie, sans bouton pour passer outre (section 11) |
| **Crate** | Une bibliothèque Rust (un paquet de code réutilisable) |
| **CSP** | *Content Security Policy* : la liste de ce que la page a le droit de charger. Tout le reste est bloqué |
| **CSS** | Le langage qui décrit l'apparence : couleurs, polices, tailles, placement |
| **Damier** | Le fond à cases claires et foncées qui montre les parties transparentes d'une image |
| **Dépendance** | Une bibliothèque écrite par d'autres, utilisée par le projet |
| **Dépôt (repository)** | Un projet suivi par Git, avec tout son historique. Celui de Penderie est aussi sur GitHub, en **public** : tout le monde peut le lire, toi seul peux le modifier (section 13) |
| **Détourage** | Retirer le fond d'une photo pour ne garder que l'objet (ici, le vêtement) |
| **Developer ID** | Le certificat qu'Apple vend aux développeurs (99 dollars par an) pour signer leurs programmes et les faire notariser. Penderie s'en passe : d'où l'alerte de Gatekeeper à la première ouverture (section 11) |
| **Dossier des données** | Le dossier `data/` qui contient la base et les photos, séparé de l'application (section 4). Ses sauvegardes sont rangées à côté, dans `sauvegardes/` |
| **Doublure (dans un test)** | Une fausse version d'une partie du système, qui imite la vraie et note ce qu'on lui demande. Les scripts d'installation ont été essayés sous Linux avec des doublures du registre, des raccourcis… (section 12) |
| **Droits administrateur (UAC)** | Les droits qui permettent de modifier tout l'ordinateur (`C:\Program Files`, réglages de tous les comptes, services). Windows les accorde par une fenêtre de confirmation, le Contrôle de compte d'utilisateur (UAC) ; le Mac, par le mot de passe d'un compte administrateur. L'installation de Penderie n'en a besoin ni sur l'un ni sur l'autre (section 11) |
| **Emplacement (tenue)** | Une place dans la tenue : Veste, Haut, Bas, Chaussures (un vêtement chacun) ou Accessoires (jusqu'à 4) |
| **Empreinte (SHA-256)** | Un long nombre calculé à partir de chaque octet d'un fichier : le moindre octet changé donne une empreinte complètement différente. Sert à vérifier qu'un fichier n'a pas été modifié (section 10) |
| **Encodage** | La façon d'écrire les lettres en octets dans un fichier texte. Les lettres accentuées s'écrivent différemment selon l'encodage : d'où l'« UTF-8 avec BOM » des scripts PowerShell (section 12) |
| **Entraînement** | La fabrication d'un modèle d'IA : on lui montre des milliers d'exemples avec la bonne réponse, et on ajuste ses poids jusqu'à ce qu'il réponde juste |
| **État partagé** | Une valeur surveillée (`$state`) rangée dans un fichier `.svelte.ts`, que plusieurs écrans utilisent : la tenue en cours, par exemple (`composer.svelte.ts`) |
| **Étiquette (tag)** | Un nom posé sur un commit, comme `v0.9.0`. Envoyer sur GitHub une étiquette qui commence par `v` lance la fabrication des zips (section 13) |
| **Exécutable** | Un fichier qui contient un programme prêt à lancer : `Penderie.exe` sous Windows ; sur Mac, `Penderie.app/Contents/MacOS/penderie` |
| **EXIF** | Les informations cachées dans une photo : date, modèle de l'appareil, sens de la photo, parfois position GPS. Penderie lit le sens et ne recopie rien |
| **Export** | Fabriquer un fichier à partir de tes données (l'image PNG d'un look, ou un zip de toutes tes données) pour l'emporter, le garder ou le partager. Penderie n'envoie jamais rien elle-même : c'est toi qui envoies le fichier |
| **Faux positif** | Un programme honnête signalé à tort comme dangereux par un antivirus. Penderie évite ce qui attire les soupçons (section 11) |
| **Favori** | Un look marqué d'un cœur. Le filtre « Favoris » de la galerie ne montre que ceux-là |
| **Fenêtre modale** | Une fenêtre qui s'ouvre par-dessus l'écran et qu'il faut fermer pour continuer (par exemple « Modifier la fiche ») |
| **Feuille de style du navigateur** | Les styles qu'un navigateur applique d'office, avant ceux de la page : la bordure d'un bouton, la marge d'un titre… Ils changent d'un moteur à l'autre ; ceux de l'ancien moteur du Mac cachaient les photos des cartes (section 3) |
| **Fiche de l'archive** | Le petit fichier `penderie-sauvegarde.json` rangé dans chaque zip de Penderie : sa date, la version de Penderie, la sorte de sauvegarde et ce qu'il contient. On dit aussi *manifeste* (`manifest` dans le code) |
| **Fichier `.command`** | Un script bash qu'un double-clic ouvre dans le Terminal du Mac : « Installer Penderie », « Desinstaller Penderie » (section 12) |
| **Fichier de commandes (`.cmd`)** | Le plus ancien type de script de Windows, qu'un double-clic exécute. Les lanceurs « Installer Penderie » et « Desinstaller Penderie » en sont (section 12) |
| **Fichier temporaire** | Un fichier écrit à côté du vrai, puis renommé d'un coup quand tout est écrit : jamais de fichier à moitié écrit, même si le disque est plein |
| **Framework** | Une boîte à outils qui impose une façon d'organiser le code (Svelte en est un) |
| **Gatekeeper** | La protection du Mac qui examine un programme téléchargé avant sa première ouverture. Penderie n'étant pas notarisée, il la bloque une fois ; « Ouvrir quand même », dans les Réglages Système, la débloque (section 11) |
| **getUserMedia** | La fonction standard des navigateurs (et des WebViews) pour utiliser une caméra, avec autorisation |
| **GitHub** | Un site qui héberge des dépôts Git et offre des services autour, dont GitHub Actions. Le dépôt de Penderie : `Truconoru/penderie` (section 13) |
| **GitHub Actions** | Le service de GitHub qui exécute des workflows sur des ordinateurs prêtés (Linux, Windows, Mac). C'est lui qui fabrique la version Mac de Penderie (section 13) |
| **Graine** | Le nombre de départ d'un générateur pseudo-aléatoire. Même graine, même suite de nombres : pratique pour les tests |
| **HEIC** | Le format de photo des iPhone. Penderie ne sait pas le lire (section 5) : régler l'iPhone sur « Le plus compatible » |
| **HTML** | Le langage qui décrit la structure d'une page : titres, textes, boutons |
| **IA (intelligence artificielle)** | Ici : un programme qui a appris à partir d'exemples, au lieu de suivre des règles écrites à la main |
| **Idée (look)** | Un look jamais porté : imaginé, pas encore essayé. Le filtre « Idées » de la galerie les rassemble |
| **Import** | Remettre dans Penderie les données d'un zip exporté (le tien, ou celui de quelqu'un d'autre). L'import **remplace** tes données, après t'avoir montré ce que contient le fichier, et garde une copie de tes données d'avant (section 8) |
| **Index (base de données)** | Un sommaire qui permet à la base de retrouver vite certaines lignes, comme l'index d'un livre. Un index *unique* interdit en plus deux lignes identiques ; *partiel*, il ne concerne que certaines lignes (`WHERE …`) |
| **Inférence** | Faire tourner un modèle d'IA déjà entraîné pour obtenir une réponse. *Locale* : sur ton ordinateur, sans internet |
| **Info.plist** | La fiche d'identité d'un programme Mac (nom, identifiant, version, phrase de la demande d'accès à la caméra…), rangée dans son bundle. Penderie en fournit une partie : `src-tauri/Info.plist` (section 3) |
| **Injection SQL** | Une attaque où un texte tapé est pris pour un ordre SQL. Évitée par les requêtes paramétrées |
| **Installateur** | Un programme qui installe une application (fichier `.msi`, `setup.exe`, `.dmg`…). Penderie n'en a pas : un zip et un script lisible font le travail (section 12) |
| **IPC (le pont)** | *Inter-Process Communication* : la façon dont l'interface et Rust s'échangent des messages. Les photos y passent en **binaire** (les octets tels quels), sans être traduites en JSON |
| **JavaScript** | Le langage exécuté par les navigateurs et les WebViews |
| **Job** | Un morceau d'un workflow, exécuté sur un seul ordinateur prêté : « Zip Mac », « Zip Windows »… (section 13) |
| **JPEG** | Le format de photo le plus courant. Il ne sait pas faire de transparence |
| **JSON** | Un format texte pour ranger des données : `{"nom": "valeur"}` |
| **k-moyennes (k-means)** | Une méthode qui range des valeurs (ici des couleurs) en *k* groupes de valeurs voisines |
| **Lab** | Un espace de couleurs construit pour imiter la vision humaine : `L` = clarté, `a` = du vert au rouge, `b` = du bleu au jaune |
| **Launchpad** | L'écran du Mac qui montre toutes les applications en grandes icônes (remplacé par « Apps » depuis macOS 26). Penderie y apparaît dès qu'elle est dans le dossier Applications : pas besoin de raccourci |
| **Licence** | Le texte qui dit ce qu'on a le droit de faire avec un logiciel, une police ou un modèle. Les licences *libres* (MIT, Apache 2.0, OFL…) permettent de les utiliser et de les redistribuer gratuitement, à condition de joindre leur texte : d'où le dossier `licences` du zip (section 10) |
| **lipo** | L'outil d'Apple qui assemble ou examine un binaire universel : `lipo -archs` affiche les processeurs qu'un programme connaît, `x86_64 arm64` pour Penderie (section 10) |
| **LOCALAPPDATA** (`%LOCALAPPDATA%`) | Une façon courte d'écrire, sous Windows, le dossier `C:\Users\<ton nom>\AppData\Local`, propre à ton compte. On peut la taper dans la barre d'adresse de l'Explorateur. Penderie y range son programme (`Programs\Penderie`) et tes données (`Penderie`) |
| **Look** | Une tenue que tu as enregistrée dans la galerie, avec un nom, des occasions et peut-être un cœur (table `looks`, section 7) |
| **Markdown** | Un format de texte simple avec mise en forme (`#` titre, `**gras**`) ; ce document en est un |
| **Marque internet** | Étiquette invisible posée par le système sur les fichiers téléchargés : *Mark of the Web* sous Windows (un petit fichier caché, `Zone.Identifier`), la quarantaine sur Mac. Elle déclenche SmartScreen ou Gatekeeper ; `Unblock-File` (Windows) et `xattr -dr com.apple.quarantine` (Mac) la retirent (section 11) |
| **Masque** | Une image en niveaux de gris qui dit, pour chaque pixel, s'il appartient au vêtement (blanc) ou au fond (noir) |
| **Migration** | Un script SQL numéroté qui fait évoluer la structure de la base. Chacun n'est appliqué qu'une seule fois |
| **Mise à plat (flat lay)** | La présentation d'un look comme sur une photo prise d'en haut : les pièces posées côte à côte sur une planche. Calculée par `src/lib/flatlay.ts` |
| **Modèle (d'IA)** | Un fichier qui contient une très grande formule mathématique et ses poids, réglés pendant l'entraînement. Celui de Penderie : u2netp |
| **Moodboard** | Une planche d'inspiration : ici, un groupe de looks autour d'un thème (« Automne 2026 ») |
| **Mutex (verrou)** | En Rust, un verrou qui garantit qu'une seule tâche à la fois utilise une ressource (ici, la connexion à la base) |
| **Node.js** | Un programme qui exécute du JavaScript en dehors d'un navigateur ; il fait tourner Vite |
| **Notarisation** | La vérification d'un programme par les serveurs d'Apple, réservée aux détenteurs d'un Developer ID : un programme notarisé s'ouvre sans alerte. Penderie ne l'est pas (section 11) |
| **npm** | Le gestionnaire de paquets de Node.js : il télécharge les bibliothèques JavaScript |
| **Numéro de version** | Trois nombres, comme 0.9.0 : le premier change pour une grosse nouveauté, le deuxième pour un ajout, le troisième pour une correction. Celui de Penderie est écrit dans `tauri.conf.json`, `package.json` et `Cargo.toml`, et inscrit dans `Penderie.exe` et dans le `Info.plist` de `Penderie.app` |
| **Occasion** | Ce pour quoi un look est fait : Bureau, Soirée, Week-end, Sport. Un look peut en avoir plusieurs, ou aucune |
| **OFL** | *SIL Open Font License* : licence libre des polices Inter et Space Grotesk (usage et redistribution gratuits) |
| **ONNX** | Un format de fichier standard pour les modèles d'IA, lisible par différents moteurs (comme le PDF pour les documents) |
| **Option / Result** | En Rust, `Option` = « une valeur, ou rien » ; `Result` = « un résultat, ou une erreur » |
| **Origine (web)** | D'où vient une page ou une image, pour le navigateur (le début de son adresse). Une page n'a pas le droit de recopier les images d'une autre origine : c'est pourquoi les photos d'un look sont envoyées en octets (section 7) |
| **Planning** | Les tenues placées sur des jours, prévues ou portées (table `outfit_days`) |
| **PNG** | Un format d'image qui peut contenir des zones transparentes |
| **Poids (d'un modèle)** | Les nombres réglés pendant l'entraînement d'un modèle d'IA. u2netp en a 1,1 million |
| **Politique d'exécution** | Le réglage de PowerShell qui dit quels scripts peuvent se lancer. Ce n'est pas une protection contre les virus, mais un garde-fou contre les lancements par erreur ; `-ExecutionPolicy Bypass` l'écarte pour un seul lancement (section 11) |
| **PowerShell** | Le langage de script et le terminal de Windows |
| **PRAGMA** | Une commande de réglage propre à SQLite (par exemple `PRAGMA user_version`, le numéro de version de la base) |
| **Props** | Les informations qu'un composant Svelte reçoit de celui qui l'affiche (`$props()`) |
| **Protocole `asset`** | L'adresse spéciale par laquelle Tauri donne à la WebView les photos du dossier `data/photos/`, et seulement celles-là |
| **Pseudo-aléatoire** | Se dit de nombres calculés qui ont l'air tirés au hasard (section 6) |
| **Puce Apple, Intel** | Les deux familles de processeurs des Mac : Intel jusqu'en 2020, puis les puces d'Apple (M1, M2…). Elles ne comprennent pas les mêmes instructions (`x86_64` pour Intel, `arm64` pour Apple) : d'où le binaire universel (section 10) |
| **Quarantaine** | La marque internet du Mac (`com.apple.quarantine`), posée sur chaque fichier téléchargé ; c'est elle qui fait intervenir Gatekeeper. `xattr -dr com.apple.quarantine` la retire (section 11) |
| **Raccourci (`.lnk`)** | Un petit fichier qui ouvre un programme rangé ailleurs : l'icône « Penderie » du Bureau et du menu Démarrer. Le supprimer ne supprime pas le programme |
| **Rechargement à chaud** | En mode développement, l'interface se met à jour dès qu'on enregistre un fichier |
| **Registre (Windows)** | La grande base de réglages de Windows. `HKEY_CURRENT_USER` (« HKCU ») est la partie propre à ton compte, modifiable sans droits administrateur : Penderie n'y écrit que sa ligne de Paramètres > Applications (section 12) |
| **Release / debug** | Deux façons de compiler : *debug* (rapide à fabriquer, pour tester) et *release* (optimisée, pour livrer) |
| **Requête (SQL)** | Une phrase en SQL qui demande quelque chose à la base : lire, ajouter, modifier ou supprimer des lignes |
| **Requête paramétrée** | Une requête avec des cases à remplir (`?1`, `?2`…) dans lesquelles la base place elle-même les valeurs |
| **Restaurer** | Remettre les données d'une sauvegarde à la place des données actuelles. Dans Penderie, c'est un import fait à partir d'un zip du dossier `sauvegardes/` |
| **rfd** | *Rusty File Dialog* : la bibliothèque Rust qui ouvre la fenêtre « Enregistrer sous » du système |
| **Run** | Une exécution d'un workflow, avec ses messages et son résultat : coche verte ou croix rouge, dans l'onglet « Actions » du dépôt (section 13) |
| **Rune (Svelte)** | Un mot spécial de Svelte 5 qui commence par `$` : `$state`, `$derived`, `$props`, `$effect` |
| **Runner** | Un ordinateur prêté par GitHub Actions le temps d'un job, puis effacé : `ubuntu-24.04`, `macos-15`, `windows-2025`… (section 13) |
| **Rust** | Le langage du cœur de l'application : compilé, rapide et très strict |
| **rustup** | L'installateur et le gestionnaire de versions de Rust |
| **Sauvegarde** | Un zip de tes données, rangé dans le dossier `sauvegardes/`. *Automatique* : faite au démarrage, une fois par jour au plus, et seules les N dernières sont gardées. *Manuelle* : « Sauvegarder maintenant ». *Avant import* : faite juste avant qu'un import remplace tes données (section 8) |
| **Script** | Un fichier texte contenant une suite de commandes à exécuter (PowerShell sous Windows, bash sur Mac) |
| **SDK** | *Software Development Kit* : un ensemble d'outils et de bibliothèques pour programmer sur un système |
| **sessionStorage** | Une petite mémoire de la fenêtre, qui survit au rechargement de l'interface mais s'efface quand Penderie se ferme. Elle garde le message de fin d'un import pendant le rechargement |
| **Signature (d'un fichier)** | Les premiers octets d'un fichier, qui disent son format quel que soit son nom : un PNG commence toujours par les mêmes 8 octets |
| **Signature ad hoc** | Une signature de code faite sans certificat : elle ne dit pas qui a fabriqué le programme, mais permet de vérifier qu'il n'a pas été modifié. Les Mac à puce Apple refusent de lancer un programme qui n'en a aucune ; Penderie a celle-là (section 11) |
| **Signature de code** | Une marque numérique attachée à un programme, qui prouve qui l'a fabriqué et qu'il n'a pas été modifié depuis. Il faut acheter un certificat chaque année (sur Mac, un Developer ID) ; Penderie n'en a pas (section 11). À ne pas confondre avec la signature d'un fichier, plus haut |
| **SIMD** | Des instructions du processeur qui font plusieurs calculs identiques d'un coup (8 ou 16 multiplications à la fois) |
| **SmartScreen** | La protection de Windows qui se méfie des programmes téléchargés peu connus (« Windows a protégé votre ordinateur »). Pour Penderie : « Informations complémentaires », puis « Exécuter quand même » (section 11) |
| **Snippet (Svelte)** | Un morceau de HTML nommé qu'un composant transmet à un autre (par exemple, les boutons en bas d'une fenêtre) |
| **SQL** | Le langage pour créer et interroger une base de données (`SELECT`, `INSERT`, `UPDATE`, `DELETE`) |
| **SQLite** | Un moteur de base de données qui range toute la base dans un seul fichier, sans serveur |
| **Step** | Une étape d'un job : une commande, ou une action toute faite comme `actions/checkout` (section 13) |
| **Suppression en cascade** | Règle (`ON DELETE CASCADE`) qui supprime automatiquement les lignes liées quand on supprime une ligne |
| **Svelte** | Le framework de l'interface : il permet d'écrire HTML, CSS et TypeScript dans un même fichier `.svelte` |
| **Table** | Un tableau de la base de données : des colonnes fixes, une ligne par élément |
| **Tauri** | La boîte à outils qui assemble l'interface web et le cœur Rust en application de bureau |
| **Tenue** | Un ensemble de vêtements portés ensemble. Une même combinaison n'est enregistrée qu'une fois, même portée plusieurs jours. Enregistrée dans la galerie, elle devient un look |
| **Terminal** | La fenêtre où l'on tape des commandes. Sur Mac, l'application Terminal (dossier Applications > Utilitaires) : un fichier `.command` s'y ouvre par un double-clic |
| **Test automatique** | Un petit programme qui vérifie qu'un morceau de code fait ce qu'on attend |
| **Toast** | Un petit message temporaire en bas de l'écran (« Fiche enregistrée »), qui disparaît tout seul. Il reste affiché tant que la souris est dessus, le temps de le lire ou de cliquer sur son bouton |
| **TOML** | Un format de fichier de réglages (utilisé par `Cargo.toml`) |
| **tract** | La bibliothèque Rust qui exécute le modèle de détourage, à l'intérieur de l'exécutable de Penderie |
| **Transaction** | Un groupe d'écritures dans la base qui réussit en entier ou pas du tout |
| **TypeScript** | JavaScript avec des types, vérifiés avant l'exécution |
| **`Unblock-File`** | La commande PowerShell qui retire la marque internet d'un fichier, comme la case « Débloquer » de ses Propriétés (section 11) |
| **UTF-8 / BOM** | UTF-8 est la façon standard d'écrire les lettres (accents compris) dans un fichier ; le BOM est une marque au début du fichier qui l'annonce |
| **`VACUUM INTO`** | La commande SQLite qui écrit une copie complète et cohérente de la base dans un autre fichier, même pendant que l'application s'en sert (section 8) |
| **Validation** | La vérification des données avant de les enregistrer (nom obligatoire, couleur valide…) |
| **Variable CSS** | Une valeur nommée (`--color-accent`) réutilisée partout dans les styles |
| **Vite** | L'outil qui prépare l'interface : il traduit TypeScript et Svelte, et sert l'interface en mode développement |
| **WebP** | Un format d'image récent, plus léger que le JPEG ; Penderie sait le lire |
| **WebView** | Un navigateur sans barre d'adresse, intégré dans une fenêtre d'application |
| **WebView2 / WKWebView / WebKitGTK** | Les WebViews de Windows (Edge), de macOS (Safari) et de Linux |
| **winget** | L'installateur de logiciels en ligne de commande intégré à Windows |
| **Workflow** | Un fichier YAML, rangé dans `.github/workflows/`, qui décrit un travail pour GitHub Actions et quand le lancer (section 13) |
| **xattr (attribut étendu)** | Une petite étiquette cachée attachée à un fichier Mac ; la quarantaine en est une. La commande `xattr` les affiche ou les retire (section 11) |
| **YAML** | Un format de réglages rangés par retraits (les espaces en début de ligne) : celui des workflows (section 2) |

---

## Annexe : pourquoi ces choix techniques ?

| Choix | Pourquoi | Alternative écartée |
|---|---|---|
| **Tauri 2** | Application légère (WebView du système), cœur en Rust, sécurité par permissions | Electron : embarque un navigateur entier (150 Mo et plus) |
| **Svelte 5** pour l'interface | Syntaxe la plus proche du HTML et du CSS « normaux », peu de code à écrire, résultat léger (le travail est fait à la compilation) | React : très répandu mais plus verbeux et plus abstrait pour débuter |
| **Vite sans SvelteKit** | Une seule page, pas besoin de gestion d'adresses web : plus simple | SvelteKit : pensé pour les sites web à plusieurs pages |
| **TypeScript 6** | TypeScript 7 (réécrit en Go) n'est pas encore compatible avec l'outil de vérification de Svelte | — |
| **Polices embarquées** (fichiers officiels) | Hors ligne, licence OFL jointe aux fichiers | Google Fonts : nécessite internet |
| **Pas d'installateur** (`bundle.active = false`) | On livre un zip + un script lisible, comme demandé : on peut lire tout ce qu'il fait avant de le lancer | Installateurs MSI / DMG : des boîtes noires, qu'on ne peut pas relire |
| **Données dans le dossier d'application du compte** (`%LOCALAPPDATA%\Penderie\data` sous Windows, `~/Library/Application Support/Penderie/data` sous macOS) | Pas synchronisé avec le cloud : les photos restent sur l'ordinateur, et la base de données ne risque pas d'être abîmée par une synchronisation. Le bouton « Ouvrir le dossier des données » (en bas du menu, « Données stockées sur ce PC ») l'ouvre. *(Choix validé à l'étape 1.)* | Le dossier Documents : souvent synchronisé avec OneDrive ou iCloud |
| **Sauvegarde automatique faite par l'application**, au démarrage, une fois par jour au plus | Les données ne changent que quand l'application est ouverte. Rien n'est installé dans le système, donc rien à désinstaller, et pas de soupçon des antivirus. « Une par jour » plutôt que « si la dernière a plus de 24 heures » : ouverte chaque matin vers 9 h, Penderie ne sauvegarderait sinon qu'un jour sur deux. *(Choix validé à l'étape 1, précisé à l'étape 6.)* | Une tâche planifiée Windows / un agent macOS : plus complexe, et créer une tâche planifiée par script est une technique classique des logiciels malveillants |
| **SQLite** (bibliothèque `rusqlite`, moteur inclus dans l'exécutable) | Une vraie base de données dans un seul fichier, sans serveur ni installation ; fiable grâce aux transactions ; facile à sauvegarder (on copie un fichier) | Un fichier JSON : tout réécrire à chaque modification, risque de fichier à moitié écrit ; un serveur de base de données (PostgreSQL…) : bien trop lourd pour un usage personnel |
| **Photos en fichiers, à côté de la base** | La base reste petite et rapide ; les photos restent des fichiers ordinaires, faciles à ouvrir et à sauvegarder | Les images rangées dans la base : base énorme, plus lente à copier |
| **Compteurs calculés** (nombre de fois porté, dernière fois) | Toujours justes, car calculés à partir de la liste des jours portés | Un compteur rangé à part : risque de devenir faux |
| **Recherche faite par Rust** | Mêmes règles partout (sans accents, plusieurs mots), vérifiées par un test, réutilisables par les écrans suivants | Une recherche écrite dans l'interface : à refaire pour chaque écran |
| **Vêtements d'exemple ajoutés au premier lancement, une seule fois** | Découvrir l'application avant d'avoir numérisé ses vêtements ; marqués comme exemples pour être retirés d'un clic sans toucher aux vrais | Une garde-robe vide au départ : moins parlant ; des exemples mélangés aux vrais vêtements : impossibles à retirer proprement |
| **Images d'exemple dessinées pour le projet** (SVG converti en PNG, puis compressé avec l'outil libre pngquant) | Aucun souci de droits d'auteur ; fichiers légers (15 à 49 Ko chacun, 350 Ko pour les 13) | Des photos trouvées sur internet : droits d'auteur incertains |
| **Thème sombre par variables CSS** | Une seule liste de couleurs à changer (`:root[data-theme="dark"]`), le reste de l'interface suit | Un deuxième jeu de styles complet : double travail |
| **Fenêtres avec l'élément HTML `<dialog>`** | Le navigateur gère lui-même le clavier (Échap pour fermer, la touche Tab reste dans la fenêtre) et l'accessibilité | Une bibliothèque d'interface toute faite : plus lourde, une dépendance de plus |
| **Détourage par le modèle u2netp** (4,6 Mo, licence Apache 2.0) | Léger, rapide, licence libre (usage et redistribution gratuits), bon résultat sur un fond uni. *(Comparaison montrée à l'étape 3.)* | IS-Net : 39 fois plus lourd et 5 fois plus lent ; RMBG : licence non commerciale ; un service en ligne : interdit (tout reste hors ligne) |
| **tract** pour exécuter le modèle (bibliothèque en pur Rust) | Compilé dans l'exécutable : aucune bibliothèque à livrer à côté, rien de téléchargé, binaire universel Mac sans difficulté | ONNX Runtime : plus rapide sur les gros modèles, mais un fichier `.dll` / `.dylib` à livrer, téléchargé pendant la compilation |
| **Couleur par k-moyennes et vote, dans l'espace Lab** | Simple, rapide (une fraction de seconde), sans IA, toujours le même résultat pour la même photo | La moyenne de tous les pixels : faussée par les ombres et les détails ; un modèle d'IA des couleurs : lourd pour peu de gain |
| **Photos enregistrées en PNG transparent, 1 024 pixels au plus** | Transparence conservée, qualité suffisante pour l'écran, dossier des données léger | JPEG : pas de transparence ; la photo en pleine taille : 10 à 30 fois plus lourde |
| **Bibliothèques optimisées même en mode développement** (`Cargo.toml`) | Le détourage reste rapide pendant les essais ; seule la première compilation est plus longue | Tout compiler sans optimisation : détourage et enregistrement beaucoup plus lents (section 10) |
| **Webcam par la WebView** (`getUserMedia`) | Une fonction standard : rien à ajouter, la WebView et le système gèrent les autorisations | Une bibliothèque Rust de caméra : du code différent pour chaque système |
| **Glisser-déposer géré par la page** (`dragDropEnabled: false` dans `tauri.conf.json`) | La page reçoit le contenu des fichiers, comme dans un navigateur, sans connaître leur chemin | Le glisser-déposer de Tauri : donne les chemins des fichiers, qu'il aurait fallu autoriser à lire |
| **Une tenue = un ensemble unique de vêtements** | Un look porté trois fois est une seule tenue avec trois jours : la galerie dit « Porté 3 fois » | Une nouvelle tenue à chaque fois : des doublons partout |
| **La saison du mois** (hémisphère nord, mois entiers), modifiable à la main | Simple, prévisible, et hors ligne | La météo du jour : il faudrait internet |
| **« Surprends-moi » et suggestions calculés par Rust** | Les mêmes règles partout, vérifiées par des tests (avec des graines fixes) | Un tirage fait dans l'interface : plus difficile à tester |
| **Un générateur de hasard écrit pour le projet** (SplitMix64, une quinzaine de lignes) | Pas de bibliothèque de plus pour un besoin minuscule ; résultats reproductibles dans les tests | La bibliothèque `rand` : très bien faite, mais beaucoup de code pour choisir un pull |
| **« Aujourd'hui » demandé à SQLite** (`date('now', 'localtime')`) | La date de l'ordinateur, sans bibliothèque de dates | La bibliothèque `chrono` : une dépendance de plus |
| **Les jours portés marqués selon leur origine** (colonne `from_outfit`) | Annuler une tenue n'efface jamais un jour noté autrement (historique des exemples, et demain un import) | Effacer le jour pour toutes les pièces : on pourrait perdre un « porté » qui ne venait pas de la tenue |
| **Un look = une tenue enregistrée** (la table `looks` pointe vers la tenue) | Rien n'est recopié : « Porté N fois » se lit dans le planning, la suppression d'un vêtement se répercute partout, et une même tenue n'est jamais deux fois dans la galerie | Recopier la liste des vêtements dans chaque look : des doublons, et des compteurs à tenir à jour à la main |
| **« Idées » = les looks jamais portés** | Calculé, donc toujours juste : un look porté quitte « Idées » tout seul | Une case « idée » à cocher : il faudrait penser à la décocher |
| **Mise à plat calculée** (`src/lib/flatlay.ts`), sans placement à la main | Rien à enregistrer ; un résultat toujours propre, identique à l'écran et dans l'image exportée | Déplacer les pièces à la souris : beaucoup de code, et des positions à garder dans la base |
| **Image dessinée par l'interface (canvas), écrite par Rust** | Le navigateur sait déjà dessiner, écrire avec nos polices et faire des ombres ; Rust garde la main sur le disque | Dessiner l'image en Rust : une bibliothèque de plus, rien que pour écrire du texte |
| **Photos envoyées en octets pour l'export** | Le canvas n'est pas « marqué » par l'origine `asset`, sans élargir la CSP ni les permissions | Dessiner les photos affichées par `asset` : le navigateur refuserait d'en faire un fichier |
| **Fenêtre « Enregistrer sous » ouverte par Rust** (bibliothèque `rfd`) | Aucune permission en plus pour la page, qui ne voit jamais un chemin du disque | Les modules `dialog` et `fs` de Tauri : il aurait fallu donner à la page le droit d'écrire des fichiers. Un dossier d'export fixe : il aurait fallu ensuite retrouver le fichier |
| **Statistiques recalculées à chaque affichage**, classées par Rust (`stats.rs`) | Toujours justes, même juste après un import ; chaque classement est une petite fonction testée | Des totaux rangés dans la base : ils pourraient devenir faux |
| **Barres en HTML simple** (`Bar.svelte`), avec le nombre écrit au bout | Quelques lignes de code, les couleurs et les polices de Penderie, rien de plus à livrer | Une bibliothèque de graphiques : beaucoup de code pour dessiner des barres |
| **Exports et sauvegardes en zip ordinaire**, avec une fiche et un LISEZMOI | S'ouvre sans Penderie, sur tous les systèmes : tes données restent lisibles même sans l'application. Un zip fait à la main est accepté aussi | Un format propre à Penderie : illisible sans elle |
| **Bibliothèque `zip` sans ses options par défaut** (seule la compression « deflate » est activée) | Moins de code compilé dans l'application, rien d'inutile | Les options par défaut : plusieurs méthodes de compression et le chiffrement, dont Penderie n'a pas besoin |
| **Copie de la base par `VACUUM INTO`** | Une copie complète et cohérente, faite par SQLite lui-même, même pendant que tu utilises Penderie | Copier le fichier `penderie.db` : la copie pourrait être prise au milieu d'un enregistrement |
| **Sauvegardes rangées à côté de `data/`, pas dedans** | Une sauvegarde ne contient pas les précédentes ; restaurer remplace `data/` sans toucher aux sauvegardes | Un dossier `data/sauvegardes/` : chaque sauvegarde emporterait toutes les autres et grossirait à chaque fois |
| **N sauvegardes gardées, seulement pour les automatiques** | Penderie n'efface jamais une sauvegarde que tu as demandée (manuelle) ni sa copie de sécurité (avant import) | Une seule limite pour toutes : une sauvegarde importante pourrait disparaître sans que tu le saches |
| **Un import remplace les données**, après un aperçu, et garde une copie de celles d'avant | Simple et prévisible ; tu vois ce que contient le fichier avant que rien ne change, et rien n'est perdu | Mélanger deux garde-robes : doublons, jours portés en double, looks faits avec les vêtements de quelqu'un d'autre |
| **Échange des dossiers par deux renommages**, réparé au démarrage s'il est interrompu | Instantané (rien n'est recopié) ; il y a toujours un dossier complet en place, même après une coupure de courant | Recopier les fichiers un par un dans `data/` : lent, et un mélange d'ancien et de nouveau si ça s'arrête en route |
| **Thème et réglages des sauvegardes gardés lors d'un import** | Ce sont des choix de ton ordinateur, pas de ta garde-robe | Tout reprendre du zip : les données de quelqu'un d'autre changeraient ton thème et tes sauvegardes |
| **Interface rechargée après un import** | Tous les écrans repartent des nouvelles données, sans risque d'en oublier un | Prévenir chaque écran un par un que tout a changé |
| **Restauration proposée par l'écran d'erreur** | Quand la base est abîmée, Penderie ne s'ouvre plus : la liste des sauvegardes est là, avec un bouton pour importer un zip | Seulement une explication pour restaurer à la main (elle reste écrite dans le LISEZMOI de chaque zip) |
| **Programme installé dans `%LOCALAPPDATA%\Programs\Penderie`, pour ton compte seulement** | L'emplacement prévu par Windows pour les applications d'un seul compte : aucun droit administrateur, rien de modifié pour les autres comptes. Une ligne dans Paramètres > Applications, comme les autres applications | `C:\Program Files` : demande les droits administrateur. Lancer Penderie depuis le dossier du zip : facile à supprimer par erreur avec les téléchargements, et pas de désinstallation propre |
| **Lanceurs `.cmd` à double-cliquer** | Tu n'as jamais à ouvrir PowerShell : un double-clic suffit, et le `.cmd` lance le script avec les bonnes options. *(Demandé à l'étape 7.)* | Clic droit sur le `.ps1`, « Exécuter avec PowerShell » : caché sous Windows 11, et bloqué par la politique d'exécution. Un double-clic sur un `.ps1` l'ouvre dans le Bloc-notes |
| **Raccourcis sur le Bureau et dans le menu Démarrer** | *(Demandé à l'étape 7.)* Le menu Démarrer est obligatoire (on y tape « Penderie ») ; le Bureau est un plus : s'il échoue, l'installation continue | Le menu Démarrer seul : moins visible pour une personne qui débute |
| **La désinstallation garde les données et les sauvegardes** | *(Choix de l'étape 7, repris sur Mac à l'étape 8.)* Désinstaller pour réinstaller, ou par erreur, ne fait rien perdre ; le chemin du dossier est rappelé, pour l'effacer soi-même si on le veut vraiment | Tout effacer, ou poser la question : un « oui » trop rapide ferait perdre toute la garde-robe |
| **Le zip contient les fichiers à sa racine, avec des noms sans accents** | « Extraire tout » crée déjà un dossier du nom du zip ; certains outils de décompression abîment les accents des noms | Un dossier de plus dans le zip : il faudrait le chercher |
| **Zip fabriqué par la bibliothèque de .NET**, chaque chemin écrit avec `/` | Le format zip le demande : le zip s'ouvre correctement partout, Mac compris | `Compress-Archive` de Windows PowerShell 5.1 : écrit des `\`, mal compris ailleurs |
| **Licences listées par cargo-about et par une compilation de l'interface en mémoire** | La liste exacte de ce qui est dans le programme : les bibliothèques Rust compilées pour ce système, et seulement le JavaScript vraiment embarqué (2 bibliothèques sur plus de 100 installées) | Une liste écrite à la main : des oublis certains. Tout `node_modules` : des centaines d'outils qui ne sont pas livrés |
| **WebView2 pas embarqué dans le zip** | Il est déjà dans Windows 10 et 11, et Microsoft le tient à jour ; le zip reste léger. Le script vérifie qu'il est là | Joindre un WebView2 à version fixe : plus de 100 Mo, et plus de mises à jour de sécurité automatiques |
| **Programme ni signé, ni compressé, ni brouillé** | Pas de certificat payant pour un usage personnel ; un programme compressé (UPX) ou brouillé ressemble à un virus pour les antivirus | Un certificat de signature : plusieurs centaines d'euros par an, et SmartScreen peut se méfier quand même au début |
| **Scripts essayés par simulation sous Linux, puis sur ton PC** | Les fautes de syntaxe et de logique sont trouvées avant ton essai, dans 13 situations difficiles à provoquer à la main | Attendre ton essai pour découvrir chaque erreur, une à une |
| **La version Mac compilée par GitHub Actions** | Apple ne fournit ses outils de compilation que sur Mac ; GitHub prête des Mac, gratuitement pour un dépôt public, et une machine neuve à chaque fois : rien ne dépend de ce qui traîne sur un ordinateur. *(Demandé dans le cahier des charges.)* | Acheter ou emprunter un Mac. Compiler pour Mac depuis Windows ou Linux : la licence des outils d'Apple réserve leur usage aux Mac, et le résultat serait fragile |
| **Un seul programme universel** (puce Apple et Intel) | Un seul zip, qui marche sur tous les Mac : la personne n'a pas à savoir quel processeur a le sien. *(Demandé dans le cahier des charges.)* | Deux zips, un par sorte de Mac : deux fois plus légers, mais il faudrait choisir le bon |
| **macOS 11 au minimum** | La première version des Mac à puce Apple ; une fois à jour, son moteur Safari connaît tout ce que l'interface utilise | Viser plus ancien : un moteur de page trop vieux pour l'interface, sur des Mac qu'Apple ne met plus à jour |
| **Signature ad hoc, sans notarisation ni runtime renforcé** | Gratuite, suffisante pour un usage personnel, et obligatoire pour qu'un Mac à puce Apple lance le programme. Le runtime renforcé ne sert qu'à la notarisation | Un Developer ID et la notarisation : 99 dollars par an, un compte Apple à gérer, et l'envoi de chaque version aux serveurs d'Apple |
| **Installation dans Applications, ou dans le dossier Applications du compte s'il ne peut pas écrire dans le premier** | Le dossier habituel : Penderie apparaît dans le Launchpad (« Apps » depuis macOS 26), le Finder et Spotlight, sans mot de passe d'administrateur | Demander le mot de passe d'administrateur : interdit par le cahier des charges. Lancer Penderie depuis le dossier du zip : facile à jeter avec les téléchargements, et absente du Launchpad |
| **Scripts Mac en bash 3.2**, lancés par un double-clic (`.command`) | Rien à installer : bash 3.2 est sur tous les Mac, et un `.command` s'ouvre dans le Terminal. ShellCheck, l'outil de relecture, connaît bash | zsh, l'autre langage de script du Mac : ShellCheck ne sait pas le relire. Un installateur `.pkg` : une boîte noire, qui demande souvent le mot de passe d'administrateur |
| **Quarantaine retirée seulement des fichiers apportés par le zip** | Le script ne touche à rien d'autre que ce qu'il installe | Retirer la quarantaine de tout le dossier où le zip a été ouvert (souvent Téléchargements) : d'autres fichiers perdraient leur protection |
| **Zip Mac fabriqué par `ditto`, l'outil d'Apple** | Il garde le droit d'exécution et la signature, sans ajouter de dossier caché `__MACOSX` | Le « Compresser » du Finder : ajoute des fichiers cachés. Compresser sous Windows : perd le droit d'exécution |
| **Zip essayé sur trois Mac et un Windows par GitHub** | Installation, ouverture et désinstallation vérifiées pour de vrai avant d'envoyer le zip, y compris sur un Mac Intel et sur le macOS le plus récent | N'essayer que sur le Mac qui compile : un problème propre aux Mac Intel ne se verrait que chez la personne |
| **Zips gardés comme artifacts, à la demande** | Rien n'est publié tant que tu ne le décides pas ; une release reste possible (`docs/GITHUB_PAS_A_PAS.md`) | Une release à chaque fabrication : dans un dépôt public, visible par tout le monde |
| **Versions fixées dans les workflows** (Rust 1.97.0, `macos-15`, actions `@v7`…) | Une fabrication qui marchait un jour marche encore le lendemain ; on change de version quand on le décide | Toujours « la dernière version » : une nouveauté extérieure pourrait tout casser du jour au lendemain |
| **Le menu du Mac en français** (`src-tauri/src/macos_menu.rs`) | Le Mac affiche toujours une barre de menus en haut de l'écran ; celle de Tauri est en anglais | Garder le menu de Tauri : « Quit Penderie » dans une application tout en français |

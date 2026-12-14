# Comprendre le projet Penderie

Ce document explique **comment Penderie est construite**, pour apprendre les bases de l'informatique à travers un vrai projet. Il grandit avec l'application : il est complété à chaque étape.

> **État actuel : étape 3 sur 9, la numérisation.** Penderie range les vêtements dans une base de données sur ton ordinateur et affiche la garde-robe (grille, filtres, recherche, fiche, modification, suppression). Depuis l'étape 3, l'écran **Numériser** ajoute tes propres vêtements : photo (webcam, glisser-déposer ou fichiers, une ou plusieurs à la fois), **détourage automatique** par un petit modèle d'IA qui tourne sur ton ordinateur, retouche du contour, puis fiche pré-remplie avec la couleur détectée. Les tenues et le planning arrivent à l'étape 4.

**Comment le lire :**

- Pas besoin de tout lire d'un coup. Les sections marquées *« à venir »* seront écrites aux étapes suivantes.
- Les mots techniques sont expliqués dans le **glossaire** (section 12).
- Le texte `écrit comme ceci` est du code, un nom de fichier ou une commande à taper.
- Les schémas s'affichent tout seuls sur GitHub et dans VS Code (avec une extension « Mermaid »). Ailleurs, tu verras leur texte, qui reste lisible.

## Journal des étapes

| Étape | Ce qui a été ajouté | Sections mises à jour |
|---|---|---|
| 1. Préparation | Projet Tauri qui s'ouvre, polices et couleurs de la maquette, pont interface ↔ Rust, verrous anti-internet, script de vérification de Windows | 1, 2, 3, 6, 7, 8, 9, 10, 11, 12 et l'annexe |
| 2. Base de données et Garde-robe | Base SQLite et dossier des données, 11 vêtements d'exemple, écran Garde-robe (filtres, recherche, fiche, modification, suppression), menu latéral, thème sombre, fenêtre « Tes données » | 1, 2, 3, **4**, 6, 7, 8, 10, 11, 12 et l'annexe |
| 3. Numérisation | Assistant Numériser en 3 étapes : photo (webcam, glisser-déposer, fichiers, import en lot), détourage automatique (modèle u2netp exécuté en local) avec retouche à la gomme et au pinceau, fiche pré-remplie (couleur détectée + 2 alternatives, catégorie et saisons retenues d'une photo à l'autre) | **5**, 6, 7, 8, 11, 12 et l'annexe |

---

## Sommaire

1. [Vue d'ensemble](#1-vue-densemble)
2. [Les langages](#2-les-langages)
3. [Tauri et la WebView](#3-tauri-et-la-webview)
4. [La base de données](#4-la-base-de-données)
5. [Le détourage](#5-le-détourage)
6. [La structure des dossiers](#6-la-structure-des-dossiers)
7. [La compilation](#7-la-compilation)
8. [La sécurité](#8-la-sécurité)
9. [Les scripts](#9-les-scripts)
10. [Git et GitHub](#10-git-et-github)
11. [« Comment je modifie X ? »](#11-comment-je-modifie-x-)
12. [Glossaire](#12-glossaire)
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
    UI-->>Toi: affiche les 6 cartes trouvées
```

1. Tu tapes « hiver » dans la barre de recherche. L'écran `src/screens/WardrobeScreen.svelte` attend 200 millisecondes que tu aies fini de taper, pour ne pas lancer une recherche à chaque lettre.
2. Il appelle `api.listGarments("hiver")`, une petite fonction de `src/lib/api.ts` qui fait `invoke("list_garments", { query: "hiver" })` : « Rust, exécute ta commande `list_garments` avec ce texte ».
3. Tauri transmet la demande à la fonction Rust `list_garments`, dans `src-tauri/src/commands.rs`. Elle emprunte la connexion à la base et appelle `garments::list`, dans `src-tauri/src/garments.rs`.
4. `garments::list` envoie une **requête SQL** à la base, qui renvoie les vêtements avec leur nombre de jours portés (section 4).
5. Rust garde ceux dont le nom, la couleur, la catégorie, les saisons ou les étiquettes contiennent « hiver », sans tenir compte des majuscules ni des accents.
6. Tauri traduit la liste en **JSON**, un format texte que TypeScript sait lire, et Svelte affiche les cartes.

Toutes les actions suivent ce même chemin : enregistrer une fiche (`update_garment`), supprimer un vêtement (`delete_garment`), retenir le thème choisi (`set_setting`)… La liste complète des commandes est dans `src-tauri/src/lib.rs`, et leur version TypeScript dans `src/lib/api.ts`.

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

Rust est un langage **compilé** : le code est traduit à l'avance en instructions pour le processeur (section 7). Résultat : il est **rapide**, et son compilateur est très strict, ce qui évite toute une famille de bugs (plantages, corruption de mémoire). Il sert ici à tout ce qui touche au disque et aux calculs lourds.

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
| **PowerShell** | `outils/*.ps1` | Des scripts pour Windows |
| **SQL** | `src-tauri/migrations/*.sql`, et des requêtes dans `src-tauri/src/*.rs` | Le langage pour créer et interroger la base de données (section 4) |
| **SVG** | les icônes (`src/lib/icons.ts`), les dessins des exemples (`src-tauri/samples/sources/`) | Un dessin décrit par du texte (des traits, des courbes) |
| **PNG** | `src-tauri/samples/*.png` | Une image qui peut avoir des zones transparentes : le fond autour du vêtement |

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
| `outfit` | une tenue *(étape 4)* |
| `scan` | numériser *(étape 3)* |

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

Conséquence : l'application est **légère** (une dizaine de Mo, contre 150 Mo et plus pour une application Electron, qui embarque un navigateur complet). Revers de la médaille : les trois moteurs ont de petites différences, donc on teste sur chaque système.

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
| `img-src` | `'self' asset: http://asset.localhost data: blob:` | Les images de l'application, les photos de tes vêtements (adresse spéciale `asset`, expliquée plus bas), et celles fabriquées en mémoire (photos de la webcam, plus tard) |
| `font-src` | `'self'` | Les polices : seulement celles embarquées |
| `connect-src` | `ipc: http://ipc.localhost` | Les échanges de données : **uniquement** le pont vers Rust. Aucune adresse internet. |
| `object-src`, `frame-src` | `'none'` | Aucun module externe, aucune page dans la page |
| `base-uri`, `form-action` | `'none'` | Empêche de détourner les liens et les formulaires |

Le bouton **« Vérifier le blocage d'internet »** (en bas du menu, clique sur « Données stockées sur ce PC ») tente volontairement une connexion, et montre qu'elle est refusée par la règle `connect-src`. L'adresse utilisée se termine par `.invalid`, un nom réservé qui n'existe nulle part : même si la CSP manquait, rien ne pourrait partir.

**Verrou 2 : les permissions (« capabilities »).** Avec Tauri 2, l'interface n'a **aucun pouvoir** par défaut. On lui en donne au cas par cas dans `src-tauri/capabilities/default.json`. Nous n'accordons que `core:default` (gérer la fenêtre, recevoir des événements). Il n'y a **pas** de module `http` (qui permettrait à Rust de faire des requêtes pour l'interface), **pas** de module d'ouverture de liens, **pas** de mise à jour automatique.

**Verrou 3 : le garde-fou de navigation** (`src-tauri/src/network_guard.rs`). Si un jour un lien vers un site web se glissait dans l'interface, la fenêtre refuserait d'y aller. Ce garde-fou a ses **tests automatiques** (section 7).

**Verrou 4 : côté Rust, aucune bibliothèque réseau.** On n'ajoute aucune « crate » qui sait contacter internet. Pas de télémétrie (statistiques envoyées à un serveur), pas de compte, pas de mise à jour.

> **Honnêteté :** sous Windows, WebView2 est un composant du système, maintenu par Microsoft. Windows le met à jour lui-même, comme Edge : cela ne passe pas par Penderie. Tauri désactive d'ailleurs par défaut la vérification « SmartScreen » des pages dans la WebView (qui enverrait les adresses visitées à Microsoft).

### Afficher les photos sans ouvrir tout le disque : l'adresse `asset`

Les photos de tes vêtements sont des fichiers rangés dans `data/photos/`, **en dehors** de l'application. Or la WebView n'a pas le droit de lire tes fichiers, et c'est voulu. Tauri prévoit une porte étroite : le **protocole `asset`**. Dans l'interface, la fonction `photoUrl()` (`src/lib/api.ts`) transforme le chemin d'une photo en adresse spéciale (`asset://localhost/…` sous macOS et Linux, `http://asset.localhost/…` sous Windows). Tauri lit alors le fichier et le donne à la WebView. Comme `tauri.localhost`, cette adresse ne quitte jamais l'ordinateur.

Cette porte est **limitée au seul dossier des photos**. Dans `tauri.conf.json`, la liste des dossiers permis est vide (`"scope": []`) ; au démarrage, Rust y ajoute `data/photos/` et rien d'autre (`src-tauri/src/state.rs`). Une image située ailleurs sur le disque serait refusée.

### Le mode développement et la version finale

| | Mode développement | Version finale |
|---|---|---|
| Commande | `npm run tauri dev` | `npm run tauri build` *(étape 7)* |
| D'où vient l'interface | Du serveur de **Vite**, à l'adresse `http://127.0.0.1:1420` (`127.0.0.1` = « cet ordinateur uniquement ») | De l'intérieur de l'exécutable |
| Modifications | Visibles **tout de suite** (rechargement à chaud) | Il faut refabriquer l'application |
| Vitesse | Plus lent, mais pratique pour tester | Optimisé |

### Le fichier `tauri.conf.json`, clé par clé

| Clé | Valeur | Rôle |
|---|---|---|
| `productName` | `Penderie` | Le nom affiché de l'application |
| `version` | `0.2.0` | Le numéro de version (augmenté à chaque étape : 0.2.0 pour l'étape 2) |
| `identifier` | `fr.penderie.garderobe` | L'identifiant unique de l'application, utilisé par macOS (sous forme de « nom de domaine à l'envers ») |
| `build.devUrl` | `http://127.0.0.1:1420` | Où trouver l'interface en mode développement |
| `build.frontendDist` | `../dist` | Où trouver l'interface fabriquée par Vite, pour l'embarquer |
| `build.beforeDevCommand` / `beforeBuildCommand` | `npm run dev` / `npm run build` | Ce que Tauri lance avant de démarrer |
| `app.windows` | 1200 × 780, minimum 900 × 600 | La taille de la fenêtre |
| `app.security.csp` / `devCsp` | voir le tableau plus haut | Les règles de sécurité (version finale / développement) |
| `app.security.freezePrototype` | `true` | Une protection de plus contre certaines attaques en JavaScript |
| `app.security.assetProtocol` | `enable: true`, `scope: []` | Active l'adresse `asset` pour afficher les photos ; la liste des dossiers permis est vide au départ (Rust n'y ajoute que `data/photos/`) |
| `bundle.active` | `false` | Pas d'installateur : on livrera un simple zip (étapes 7 et 8) |
| `bundle.icon` | `icons/...` | Les icônes de l'application, à toutes les tailles |

---

## 4. La base de données

### Où sont rangées tes données ?

Tout ce que tu enregistres dans Penderie est rangé dans **un seul dossier**, `data/`, **séparé de l'application** :

| Système | Emplacement du dossier `data/` |
|---|---|
| Windows | `C:\Users\<ton nom>\AppData\Local\Penderie\data` (raccourci : `%LOCALAPPDATA%\Penderie\data`) |
| macOS | `~/Library/Application Support/Penderie/data` (`~` = ton dossier personnel) |
| Linux | `~/.local/share/penderie/data` |

Le plus simple pour l'ouvrir : en bas du menu, clique sur **« Données stockées sur ce PC »**, puis sur **« Ouvrir le dossier des données »**.

```text
data/
├── penderie.db     La base de données : toutes les fiches, dans un seul fichier
└── photos/         Les images des vêtements (un fichier par vêtement)
```

Mettre à jour l'application ne touche **jamais** à ce dossier : l'application et tes données vivent à deux endroits différents.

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

Toutes les tables sont créées par le fichier `src-tauri/migrations/001_garde_robe.sql`, commenté ligne par ligne.

| Table | Ce qu'elle contient | Une ligne = |
|---|---|---|
| `garments` | Les fiches des vêtements | un vêtement |
| `categories` | Les 5 catégories : Hauts, Bas, Vestes, Chaussures, Accessoires | une catégorie |
| `seasons` | Les 4 saisons | une saison |
| `garment_seasons` | Les saisons de chaque vêtement | un couple (vêtement, saison) |
| `tags` | Les étiquettes (« coton », « bureau »…), chacune écrite une seule fois | une étiquette |
| `garment_tags` | Quelles étiquettes sur quels vêtements | un couple (vêtement, étiquette) |
| `garment_wears` | Les jours où chaque vêtement a été porté | un vêtement porté un jour donné |
| `settings` | Les réglages, comme le thème clair ou sombre | un réglage |

Le même schéma en image, avec les colonnes principales (`PK` = clé primaire, `FK` = clé étrangère, expliquées plus bas). Chaque trait relie deux tables et se lit : « **un** élément du côté `||` pour **zéro, un ou plusieurs** du côté `o{` ». Par exemple : une catégorie contient plusieurs vêtements, mais un vêtement n'a qu'une catégorie. La table `settings`, reliée à aucune autre, n'y figure pas.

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

La structure de la base (les tables et leurs colonnes) est créée par des **migrations** : des scripts SQL numérotés, rangés dans `src-tauri/migrations/`. Pour l'instant, il y en a une seule : `001_garde_robe.sql`.

La base retient le numéro de la dernière migration appliquée (dans une case spéciale de SQLite, `PRAGMA user_version`). À chaque démarrage, `src-tauri/src/db.rs` compare ce numéro au nombre de migrations connues :

```mermaid
flowchart TD
    A["Démarrage de Penderie"] --> B{"Numéro noté dans la base,<br/>comparé au nombre de migrations"}
    B -- "plus petit (0 = base neuve)" --> C["Applique les migrations manquantes,<br/>dans l'ordre, puis note le nouveau numéro"]
    B -- "égal" --> D["Rien à faire"]
    B -- "plus grand" --> E["N'y touche pas et affiche :<br/>« données créées par une version plus récente »"]
```

**Règle d'or :** on ne modifie **jamais** une migration déjà livrée. Elle a déjà été appliquée chez toi : la changer n'aurait aucun effet sur ta base, et les bases deviendraient différentes d'un ordinateur à l'autre. Pour faire évoluer la structure, on **ajoute** une migration (`002_….sql`), qui complète la base existante. C'est ce qui garantit qu'une mise à jour de Penderie **n'efface jamais tes données**. Tu en écriras une à l'exercice 3 (section 11).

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

### Les requêtes paramétrées : ne jamais mélanger données et ordres

Dans la requête ci-dessus, `?1` et `?6` sont des **cases à remplir** : SQLite y place lui-même les valeurs (le nom, le numéro du vêtement). On ne colle **jamais** un texte tapé par l'utilisateur au milieu d'une phrase SQL. Sinon, un nom de vêtement bizarre comme `x'; DELETE FROM garments; --` pourrait être compris comme un ordre ! C'est une attaque classique, l'**injection SQL**. Avec les cases à remplir, ce texte reste un simple nom.

### Rust vérifie tout ce qu'il reçoit

Avant d'écrire dans la base, Rust contrôle chaque fiche (fonction `validate` dans `garments.rs`) : nom obligatoire (80 caractères au plus), catégorie existante, code couleur valide, saisons connues, étiquettes de 30 caractères au plus et 20 au maximum par vêtement. Il nettoie aussi : espaces en trop, étiquettes en double (« Coton » et « coton » comptent pour une). En cas de problème, il renvoie une phrase claire, affichée en haut du formulaire. Le formulaire fait déjà quelques vérifications, mais c'est **Rust qui a le dernier mot** : c'est lui qui garde la porte de la base.

### La recherche

La barre de recherche passe aussi par Rust (fonction `keep_matching` dans `garments.rs`). Pour chaque vêtement, Rust assemble un texte avec son nom, sa marque, sa couleur, sa catégorie (au singulier et au pluriel), ses saisons et ses étiquettes. Il le simplifie (minuscules, sans accents : « Été » devient « ete », grâce à `text.rs`), fait de même avec ce que tu as tapé, puis compare. Avec plusieurs mots (« pull hiver »), un vêtement doit les contenir **tous**.

### Les vêtements d'exemple

Au **tout premier lancement**, si la garde-robe est vide, Penderie ajoute **11 vêtements d'exemple**, avec un historique « porté » inventé, pour que l'écran ne soit pas vide (`src-tauri/src/samples.rs`). Ils sont marqués `is_sample = 1` dans la base :

- le bouton **« Retirer les exemples »** supprime ces fiches et leurs images, **sans toucher** à tes vrais vêtements ;
- une fois retirés, ils ne reviennent pas tout seuls (la base retient qu'ils ont déjà été proposés) ;
- quand la garde-robe est vide, le bouton **« Charger des exemples »** les remet.

Leurs images ont été dessinées pour le projet (fichiers `src-tauri/samples/sources/*.svg`), puis converties en PNG : aucune ne vient d'internet. Elles sont rangées **dans l'exécutable**, et copiées dans `data/photos/` (noms commençant par `exemple-`) quand les exemples sont chargés.

### Les réglages

Au départ, Penderie suit le thème clair ou sombre de ton système. Dès que tu cliques sur le bouton soleil / lune (en haut du menu), ton choix est enregistré dans la table `settings` et conservé d'un lancement à l'autre.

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
- **Le mode développement** : sans optimisation, ces calculs seraient des dizaines de fois plus lents. C'est pourquoi `Cargo.toml` demande d'optimiser les bibliothèques même en mode développement (section 7).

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
- **Annuler** (ou Ctrl+Z) revient en arrière, jusqu'à 15 gestes ; « Détourage automatique » reprend le masque du modèle ; « Tout garder » rend toute la photo opaque.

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

## 6. La structure des dossiers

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
├── .gitignore                     Fichiers que Git doit ignorer (node_modules, dist…)
├── .gitattributes                 Règles de fins de ligne pour Windows / macOS / Linux
├── .vscode/extensions.json        Extensions recommandées pour VS Code
│
├── src/                           L'INTERFACE (ce que tu vois)
│   ├── main.ts                    Premier fichier exécuté : affiche App.svelte dans la page
│   ├── App.svelte                 Le cadre : menu latéral + écran choisi, thème, messages
│   ├── lib/                       Les outils partagés (TypeScript)
│   │   ├── api.ts                 TOUTES les demandes à Rust (invoke) et la forme des réponses
│   │   ├── format.ts              Mise en forme des textes : dates, « porté 3 fois »…
│   │   ├── scan.ts                Outils de la numérisation : lire les fichiers déposés, proposer un nom, messages de la webcam
│   │   ├── scanMemory.svelte.ts   Retient la catégorie et les saisons d'une photo à la suivante
│   │   ├── navigation.ts          La liste des écrans du menu
│   │   ├── theme.ts               Thème clair / sombre
│   │   ├── toasts.svelte.ts       Les petits messages temporaires (« Fiche enregistrée »)
│   │   └── icons.ts               Le dessin des icônes (traits SVG)
│   ├── components/                Les morceaux d'interface réutilisables
│   │   ├── Sidebar.svelte         Le menu latéral
│   │   ├── Modal.svelte           Une fenêtre par-dessus l'écran (base des autres fenêtres)
│   │   ├── ConfirmDialog.svelte   La demande de confirmation avant une suppression
│   │   ├── DataDialog.svelte      La fenêtre « Tes données »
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
│   │   ├── ComingSoon.svelte      « Bientôt » : la place des écrans des étapes suivantes
│   │   └── StartupError.svelte    L'écran affiché si les données n'ont pas pu être ouvertes
│   ├── styles/
│   │   ├── theme.css              Couleurs (clair et sombre), polices, boutons : TOUTES les couleurs sont ici
│   │   └── fonts.css              Déclaration des polices embarquées
│   └── assets/fonts/              Fichiers des polices Inter et Space Grotesk + leur licence (OFL.txt)
│
├── src-tauri/                     LE CŒUR (Rust + Tauri)
│   ├── Cargo.toml                 Fiche du cœur : bibliothèques Rust utilisées
│   ├── Cargo.lock                 Versions exactes des bibliothèques (généré, ne pas modifier)
│   ├── build.rs                   Petit programme lancé avant la compilation
│   ├── tauri.conf.json            Réglages de Tauri : fenêtre, sécurité (CSP), icônes
│   ├── capabilities/default.json  Permissions accordées à l'interface (le strict minimum)
│   ├── icons/                     Icône de l'application (app-icon.svg = la source)
│   ├── migrations/                La structure de la base de données (scripts SQL numérotés)
│   │   └── 001_garde_robe.sql     Création des tables de la garde-robe
│   ├── samples/                   Les images des vêtements d'exemple (PNG) et leurs dessins (sources/)
│   ├── models/                    Le modèle de détourage, intégré à l'exécutable
│   │   ├── u2netp.onnx            Le modèle (4,6 Mo)
│   │   ├── LICENCE-u2netp-Apache-2.0.txt  Sa licence
│   │   └── LISEZMOI.md            Auteurs, source, empreinte du fichier, pourquoi ce modèle
│   ├── src/
│   │   ├── main.rs                Point d'entrée : lance l'application
│   │   ├── lib.rs                 Assemble l'application et déclare les commandes
│   │   ├── commands.rs            Les commandes appelées par l'interface (le « passe-plat »)
│   │   ├── state.rs               L'état partagé : dossier des données et connexion à la base
│   │   ├── data_dir.rs            L'emplacement du dossier des données
│   │   ├── db.rs                  Ouverture de la base et migrations (+ tests)
│   │   ├── garments.rs            Les fiches : lire, chercher, modifier, supprimer (+ tests)
│   │   ├── samples.rs             Les vêtements d'exemple (+ tests)
│   │   ├── reference_data.rs      Catégories et saisons
│   │   ├── colors.rs              La palette de 20 couleurs nommées (+ tests)
│   │   ├── scan/                  La numérisation (section 5)
│   │   │   ├── mod.rs             Les brouillons en mémoire, le recadrage, l'enregistrement (+ tests)
│   │   │   ├── photo.rs           Lire une photo : formats, garde-fous, remise à l'endroit (+ tests)
│   │   │   ├── cutout.rs          Le détourage : le modèle, puis le nettoyage du masque (+ tests)
│   │   │   └── color.rs           La couleur dominante et les couleurs proches (+ tests)
│   │   ├── settings.rs            Les réglages, comme le thème (+ tests)
│   │   ├── text.rs                Comparer des textes sans accents ni majuscules, fabriquer
│   │   │                          des noms de fichiers (+ tests)
│   │   ├── error.rs               Les messages d'erreur, en français
│   │   └── network_guard.rs       Garde-fou : empêche la fenêtre d'aller sur internet (+ tests)
│   └── target/                    (créé à la compilation, ignoré par Git, peut peser plusieurs Go)
│
├── docs/
│   ├── COMPRENDRE_LE_PROJET.md    Ce document
│   ├── CAHIER_DES_CHARGES.md      La demande initiale, complète (ce que l'application doit faire)
│   └── INSTALLER_LES_OUTILS_WINDOWS.md  Préparer ton PC pour développer
│
├── outils/
│   └── verifier-environnement-windows.ps1  Vérifie que ton PC a les bons outils (lecture seule)
│
├── node_modules/                  (créé par npm install, ignoré par Git)
└── dist/                          (créé par Vite, ignoré par Git)
```

Les dossiers entre parenthèses sont **produits automatiquement** : on peut les supprimer sans risque, ils seront recréés.

Tes **données** (la base et les photos) ne sont **pas** dans le dossier du projet : elles sont dans le dossier d'application de ton compte (section 4). Le code et les données sont bien séparés.

---

## 7. La compilation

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

C'est comme une prise électrique : le même appareil, mais une prise différente selon le pays. Pour le Mac, on fabriquera un binaire **universel** : deux versions (Intel et puce Apple) collées dans un seul fichier, et le Mac choisit la bonne au lancement.

Comme tu n'as pas de Mac, la version Mac sera fabriquée par **GitHub Actions** : un ordinateur prêté par GitHub qui compile le projet automatiquement (étape 8).

### Les commandes à connaître

| Commande | Où la taper | Ce qu'elle fait |
|---|---|---|
| `npm install` | dossier du projet | Télécharge les outils de l'interface dans `node_modules/` (une fois, puis quand `package.json` change) |
| `npm run tauri dev` | dossier du projet | Lance l'application en mode développement |
| `npm run check` | dossier du projet | Vérifie le TypeScript et les fichiers Svelte, sans lancer l'application |
| `cargo test` | dossier `src-tauri` | Lance les tests automatiques du cœur Rust |
| `cargo clippy` | dossier `src-tauri` | Relit le code Rust et signale les maladresses, comme un correcteur de style |
| `cargo fmt` | dossier `src-tauri` | Remet en forme le code Rust (retraits, espaces) selon les règles communes |
| `npm run tauri build` | dossier du projet | Fabrique la version finale *(étape 7)* |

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

Un autre exemple, dans `src-tauri/src/garments.rs` : on vérifie le compteur « porté N fois ».

```rust
#[test]
fn compte_les_jours_portes() {
    let connection = db::open_in_memory().unwrap();   // une base temporaire, en mémoire
    let id = create(&connection, &input("Jean", "bottom", &[], &[]), None).unwrap();
    record_wear(&connection, id, "2026-12-01").unwrap();
    record_wear(&connection, id, "2026-12-10").unwrap();
    record_wear(&connection, id, "2026-12-10").unwrap(); // même jour : compté une fois
    let garment = get(&connection, photos(), id).unwrap();
    assert_eq!(garment.wear_count, 2);                 // assert_eq! : « je certifie que les deux sont égaux »
    assert_eq!(garment.last_worn_on.as_deref(), Some("2026-12-10"));
}
```

Les tests de la base travaillent sur une **base temporaire, en mémoire** (`open_in_memory`), qui disparaît à la fin du test : ils ne touchent jamais à tes vraies données.

Il y a **48 tests** à l'étape 3 (23 à l'étape 2). Leurs noms sont des phrases en français, pour être lisibles dans le résultat :

```text
test colors::tests::la_palette_est_valide ... ok
test colors::tests::reconnait_les_codes_couleur ... ok
test db::tests::refuse_une_base_venue_du_futur ... ok
test db::tests::rouvrir_la_base_ne_rejoue_pas_les_migrations ... ok
test db::tests::une_base_neuve_recoit_toutes_les_migrations ... ok
test garments::tests::compte_les_jours_portes ... ok
test garments::tests::creer_puis_relire_une_fiche ... ok
test garments::tests::la_recherche_ignore_accents_et_majuscules ... ok
test garments::tests::modifier_une_fiche ... ok
test garments::tests::ne_supprime_jamais_hors_du_dossier_photos ... ok
test garments::tests::refuse_une_fiche_incomplete ... ok
test garments::tests::supprimer_efface_aussi_historique_et_photo ... ok
test network_guard::tests::accepte_les_adresses_de_l_application ... ok
test network_guard::tests::refuse_internet ... ok
test network_guard::tests::serveur_de_dev_seulement_sur_le_port_1420 ... ok
test samples::tests::charge_les_exemples_une_seule_fois ... ok
test samples::tests::les_compteurs_des_exemples_sont_justes ... ok
test samples::tests::premier_lancement_une_seule_fois ... ok
test samples::tests::retirer_les_exemples_ne_touche_pas_aux_vrais_vetements ... ok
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
test text::tests::fabrique_des_noms_de_fichiers_sages ... ok
test text::tests::laisse_le_reste_intact ... ok
test text::tests::retire_accents_et_majuscules ... ok

test result: ok. 48 passed; 0 failed
```

Un test un peu spécial, `detoure_un_objet_sombre_sur_fond_clair` (dans `src-tauri/src/scan/cutout.rs`), fait tourner le **vrai modèle** de détourage sur une image fabriquée par le test lui-même : un disque bleu marine sur un fond beige. Il vérifie que le centre est gardé et que les coins sont retirés. Les tests de la numérisation n'utilisent aucune photo du disque : chaque test dessine ses propres images.

(Dans ton Terminal, l'ordre peut changer d'une fois à l'autre : les tests tournent en même temps.)

### Bon à savoir

- **La première compilation est longue** (une dizaine de minutes depuis l'étape 3) : Cargo compile environ 450 bibliothèques, dont **tract**, le moteur du détourage, qui est grosse. Les suivantes ne recompilent que ce qui a changé (une demi-minute environ).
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

---

## 8. La sécurité

Les quatre verrous anti-internet sont décrits dans la section 3. Le reste de cette section sera complété aux étapes 7 et 8 : **signature de code**, **SmartScreen** (Windows), **Gatekeeper** (macOS), **faux positifs des antivirus**, et pourquoi le script d'installation ne demande **jamais** les droits administrateur.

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

### La marque internet

Une notion utile dès maintenant : la **« marque internet »**. Quand tu télécharges un fichier, Windows (et macOS) lui colle une **étiquette invisible** qui dit « ce fichier vient d'internet ». Grâce à elle, le système se méfie davantage : il affiche un avertissement avant d'ouvrir le fichier, ou bloque les scripts. C'est pour cela que le script de vérification se lance par « Exécuter avec PowerShell », qui autorise ce script précis pour cette fois.

---

## 9. Les scripts

Un **script** est un fichier texte qui contient une suite de commandes, exécutées l'une après l'autre. Les scripts d'installation et de désinstallation de Penderie arriveront à l'étape 7, avec une explication ligne par ligne.

### Le script de vérification (`outils/verifier-environnement-windows.ps1`)

Il est écrit en **PowerShell**, le langage de script de Windows. Il **lit** seulement : il ne modifie rien, ne demande pas les droits administrateur et n'utilise pas internet. Chaque ligne y est commentée ; voici les notions qu'il utilise :

| Notion | Exemple dans le script | Explication |
|---|---|---|
| Commentaire | `# Vérifie que…` | Tout ce qui suit `#` est ignoré : c'est une note pour l'humain |
| Variable | `$node = …` | Une boîte nommée qui garde une valeur. En PowerShell, son nom commence par `$` |
| Fonction | `function Show-Result { … }` | Un bloc de commandes réutilisable, qu'on appelle par son nom |
| Condition | `if ($nodeOk) { … } else { … }` | « Si… alors… sinon… » |
| Boucle | `foreach ($key in $webview2Keys) { … }` | Répète les mêmes commandes pour chaque élément d'une liste |
| Tuyau | `… \| Select-Object -First 1` | Le résultat de la commande de gauche est envoyé à celle de droite |
| Registre | `Get-ItemProperty -Path "HKLM:\…"` | La base de réglages de Windows, où les logiciels notent leur version |

Le fichier est enregistré en **UTF-8 avec BOM** : une petite marque invisible au début du fichier, sans laquelle Windows PowerShell afficherait mal les accents.

---

## 10. Git et GitHub

### Git : la machine à remonter le temps du projet

**Git** enregistre des **photos** successives du projet. Chaque photo s'appelle un **commit** et porte un message qui dit ce qui a changé. On peut revoir n'importe quelle photo, comparer deux photos, ou revenir en arrière.

| Mot | Ce que c'est |
|---|---|
| **Dépôt** (*repository*, « repo ») | Le projet + tout son historique (rangé dans un dossier caché `.git`) |
| **Commit** | Une photo du projet à un instant, avec un message |
| **Branche** | Une ligne d'historique. La principale s'appelle `main` |
| **Dépôt distant** (*remote*) | Une copie du dépôt sur un serveur, par exemple sur GitHub |
| **Push** | Envoyer ses commits vers le dépôt distant |
| **Pull** | Récupérer les commits du dépôt distant |
| **Clone** | Télécharger un dépôt distant complet sur son ordinateur |
| **Release** | Une version publiée, avec des fichiers à télécharger *(étape 8)* |

Notre règle : **un commit par étape**, avec un message clair qui commence par « Étape N : ».

```mermaid
gitGraph
    commit id: "Étape 1 : préparation"
    commit id: "Étape 1 : décisions validées"
    commit id: "Étape 2 : base de données"
    commit id: "Étape 3 (à venir)" type: HIGHLIGHT
```

### Commandes utiles (dans le dossier du projet)

| Commande | Ce qu'elle montre ou fait |
|---|---|
| `git status` | Les fichiers modifiés depuis le dernier commit |
| `git log --oneline` | La liste des commits, un par ligne |
| `git show --stat HEAD` | Le dernier commit et les fichiers qu'il a touchés |
| `git diff` | Les modifications pas encore enregistrées, ligne par ligne |
| `git restore src/styles/theme.css` | Annule tes modifications non enregistrées sur ce fichier |

### GitHub

**GitHub** est un site qui héberge des dépôts Git et offre des services autour : partage du code, et **GitHub Actions** (des ordinateurs qui compilent automatiquement, dont des Mac). Un dépôt peut être **privé** : seul toi (et les personnes que tu invites) le voient.

---

## 11. « Comment je modifie X ? »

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
- **Pour aller plus loin :** remplace le code par `"#B9A7G6"` (G n'est pas un chiffre hexadécimal, voir « Code couleur » dans le glossaire). Après la recompilation, choisis cette pastille et enregistre : Rust refuse la fiche avec le message « Le code de la couleur est invalide. ». Ferme ensuite l'application et lance `cargo test` dans le dossier `src-tauri` : le test `la_palette_est_valide` échoue avec le message « code invalide pour Lavande ». Les tests attrapent ce genre d'erreur avant qu'elle n'arrive dans l'application.
- **Ce que tu apprends :** l'interface et le cœur sont deux programmes différents ; le cœur doit être **recompilé** à chaque modification. La palette n'est définie qu'à un seul endroit, côté Rust : l'interface la demande avec la commande `color_palette`.

### Exercice 3 : ajouter une catégorie « Robes » (base de données, SQL)

- **But :** faire évoluer la base de données **sans rien perdre**, avec une migration (section 4).
- **Fichiers :** un nouveau fichier `src-tauri/migrations/002_robes.sql`, et `src-tauri/src/db.rs`.
- **À faire :** crée le fichier `src-tauri/migrations/002_robes.sql` avec ce contenu :

```sql
-- Migration 2 : ajoute la catégorie « Robes ».
INSERT INTO categories (code, label, label_plural, sort_order)
VALUES ('dress', 'Robe', 'Robes', 6);
```

Puis, dans `src-tauri/src/db.rs`, ajoute ce fichier à la liste `MIGRATIONS`, qui devient :

```rust
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_garde_robe.sql"),
    include_str!("../migrations/002_robes.sql"),
];
```

- **Ce que tu dois voir :** après la recompilation, un filtre **« Robes »** apparaît au-dessus de la grille, et la catégorie « Robe » est proposée dans « Modifier la fiche ». Tes vêtements sont toujours là : la base a été **complétée**, pas recréée.
- **Ce que tu apprends :** les catégories sont des **données** (des lignes de la table `categories`), pas du code : l'interface affiche ce que la base contient. Et une migration fait évoluer une base existante.
- **Remarque :** si tu lances `cargo test`, le test `une_base_neuve_recoit_toutes_les_migrations` échoue, car il vérifie qu'il y a 5 catégories. Ici, le changement est voulu : il faudrait donc mettre le test à jour (6 au lieu de 5).

**Pour annuler** (application fermée) : supprime le fichier `002_robes.sql`, tape `git restore src-tauri/src/db.rs`, puis supprime le dossier `data` **de développement** : `%LOCALAPPDATA%\Penderie-dev\data` sous Windows, `~/Library/Application Support/Penderie-dev/data` sous macOS. Il ne contient que des données d'essai, et sera recréé avec les exemples au lancement suivant. Pourquoi ce dernier geste ? Ta base d'essai a déjà reçu la migration n° 2. Sans lui, Penderie y verrait une base « plus récente » qu'elle et refuserait d'y toucher : c'est la protection décrite à la section 4.

### Exercice 4 : ajouter la taille à la fiche (toute la chaîne)

- **But :** suivre le trajet complet d'une information : base de données → Rust → pont → TypeScript → écran.
- **Durée :** compte une heure. Fais d'abord les exercices 2 et 3, et annule l'exercice 3 avant de commencer.

**1. La base.** Crée `src-tauri/migrations/002_taille.sql` et ajoute-le à la liste `MIGRATIONS` de `db.rs`, comme à l'exercice 3 :

```sql
-- Migration 2 : la taille du vêtement (facultative), par exemple « M » ou « 42 ».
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

**6. Suivre le compilateur.** Lance l'application : Rust signale (en rouge) chaque endroit où une `GarmentInput` est fabriquée sans taille, avec le message `` missing field `size` ``. Il y en a un dans `samples.rs`, et deux autres dans les tests, que `cargo test` signalera. À chacun, ajoute `size: None,` sous la ligne `brand: …` (`None` = « pas de taille »).

**7. TypeScript** (`src/lib/api.ts`). Sous `brand: string | null;`, qui apparaît deux fois (dans `Garment` et dans `GarmentInput`), ajoute `size: string | null;`. Lance `npm run check` : il signale le formulaire, qui n'envoie pas encore la taille.

**8. Le formulaire** (`src/screens/wardrobe/GarmentForm.svelte`). Trois ajouts, chacun juste sous son équivalent pour la marque (`brand`) :

```svelte
let size = $state(initial.size ?? "");
```

```svelte
size: size.trim() || null,
```

```svelte
<div class="field">
  <label for="{uid}-size">Taille <span class="optional">(facultatif)</span></label>
  <input id="{uid}-size" class="input" bind:value={size} maxlength="10" autocomplete="off" />
</div>
```

**9. Le panneau de détail** (`src/screens/wardrobe/GarmentDetail.svelte`). Dans `<dl class="facts">`, après le bloc `<div>` des saisons, ajoute :

```svelte
{#if garment.size}
  <div>
    <dt>Taille</dt>
    <dd>{garment.size}</dd>
  </div>
{/if}
```

- **Ce que tu dois voir :** dans « Modifier la fiche », un champ « Taille » sous « Marque ». Tape « M » et enregistre : la ligne « Taille : M » apparaît dans le panneau de droite, sous les saisons. Ferme et relance l'application : la taille est toujours là, elle est bien dans la base.
- **Ce que tu apprends :** une information traverse quatre couches (base, Rust, pont, interface). Le compilateur Rust et `npm run check` signalent beaucoup d'oublis, mais pas tous : une colonne oubliée dans une requête SQL ne se voit qu'à l'usage. C'est pour cela qu'on écrit des tests.
- **Pour aller plus loin :** dans `validate`, refuse une taille de plus de 10 caractères, sur le modèle de la marque.

**Pour annuler** (application fermée) : supprime `002_taille.sql`, puis tape :

```bash
git restore src-tauri/src/db.rs src-tauri/src/garments.rs src-tauri/src/samples.rs src/lib/api.ts src/screens/wardrobe/GarmentForm.svelte src/screens/wardrobe/GarmentDetail.svelte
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

### Exercice 6

*À venir à l'étape 6 :* changer le nombre de sauvegardes conservées.

---

## 12. Glossaire

| Terme | Définition simple |
|---|---|
| **Application de bureau** | Un programme qui s'ouvre dans sa propre fenêtre sur l'ordinateur (par opposition à un site web) |
| **Asynchrone (`async`)** | Se dit d'une fonction qui peut attendre (le disque, la base) sans bloquer le reste du programme |
| **Base de données** | Un ensemble d'informations rangées en tables, qu'on peut interroger rapidement. Dans Penderie : le fichier `penderie.db` |
| **Brouillon (numérisation)** | Une photo déjà analysée, gardée en mémoire par Rust en attendant « Enregistrer ». Rien n'est écrit sur le disque avant |
| **Build Tools (C++)** | Outils de Microsoft nécessaires pour fabriquer un `.exe` sous Windows (dont l'éditeur de liens) |
| **Canal alpha** | La quatrième valeur d'un pixel, après le rouge, le vert et le bleu : son opacité (0 = transparent, 255 = opaque) |
| **Canvas** | Une zone de la page où le code dessine pixel par pixel. L'éditeur de contour en utilise un |
| **Capability (permission)** | Dans Tauri, un droit précis accordé à l'interface. Sans permission, l'interface ne peut rien demander au système |
| **Cargo** | Le gestionnaire de projets de Rust : il télécharge les bibliothèques, compile, lance les tests |
| **CDN** | Un serveur sur internet qui distribue des fichiers (polices, scripts). Penderie n'en utilise **aucun** |
| **CLAUDE.md** | Un fichier de notes que Claude Code lit automatiquement au début de chaque session : il y retrouve les règles et les décisions du projet |
| **Clé étrangère** | Une colonne qui pointe vers une ligne d'une autre table (par exemple, la catégorie d'un vêtement) |
| **Clé primaire** | La colonne qui identifie chaque ligne d'une table de façon unique (souvent `id`) |
| **Code couleur (hexadécimal)** | Une couleur écrite `#` suivi de 6 caractères : deux pour le rouge, deux pour le vert, deux pour le bleu (`#2F5D50` = le vert de Penderie). Chaque caractère est un chiffre de 0 à 9 ou une lettre de A à F |
| **Commande (Tauri)** | Une fonction Rust que l'interface a le droit d'appeler avec `invoke` |
| **Commit** | Une photo du projet enregistrée par Git, avec un message |
| **Compilateur** | Le programme qui traduit le code source en instructions pour le processeur |
| **Composant** | Un morceau d'interface réutilisable, dans son propre fichier `.svelte` (par exemple, la carte d'un vêtement) |
| **Crate** | Une bibliothèque Rust (un paquet de code réutilisable) |
| **CSP** | *Content Security Policy* : la liste de ce que la page a le droit de charger. Tout le reste est bloqué |
| **CSS** | Le langage qui décrit l'apparence : couleurs, polices, tailles, placement |
| **Damier** | Le fond à cases claires et foncées qui montre les parties transparentes d'une image |
| **Dépendance** | Une bibliothèque écrite par d'autres, utilisée par le projet |
| **Dépôt (repository)** | Un projet suivi par Git, avec tout son historique |
| **Détourage** | Retirer le fond d'une photo pour ne garder que l'objet (ici, le vêtement) |
| **Dossier des données** | Le dossier `data/` qui contient la base et les photos, séparé de l'application (section 4) |
| **Entraînement** | La fabrication d'un modèle d'IA : on lui montre des milliers d'exemples avec la bonne réponse, et on ajuste ses poids jusqu'à ce qu'il réponde juste |
| **Exécutable** | Un fichier qui contient un programme prêt à lancer (`.exe` sous Windows) |
| **EXIF** | Les informations cachées dans une photo : date, modèle de l'appareil, sens de la photo, parfois position GPS. Penderie lit le sens et ne recopie rien |
| **Fenêtre modale** | Une fenêtre qui s'ouvre par-dessus l'écran et qu'il faut fermer pour continuer (par exemple « Modifier la fiche ») |
| **Framework** | Une boîte à outils qui impose une façon d'organiser le code (Svelte en est un) |
| **getUserMedia** | La fonction standard des navigateurs (et des WebViews) pour utiliser une caméra, avec autorisation |
| **HEIC** | Le format de photo des iPhone. Penderie ne sait pas le lire (section 5) : régler l'iPhone sur « Le plus compatible » |
| **HTML** | Le langage qui décrit la structure d'une page : titres, textes, boutons |
| **IA (intelligence artificielle)** | Ici : un programme qui a appris à partir d'exemples, au lieu de suivre des règles écrites à la main |
| **Index (base de données)** | Un sommaire qui permet à la base de retrouver vite certaines lignes, comme l'index d'un livre |
| **Inférence** | Faire tourner un modèle d'IA déjà entraîné pour obtenir une réponse. *Locale* : sur ton ordinateur, sans internet |
| **Injection SQL** | Une attaque où un texte tapé est pris pour un ordre SQL. Évitée par les requêtes paramétrées |
| **IPC (le pont)** | *Inter-Process Communication* : la façon dont l'interface et Rust s'échangent des messages. Les photos y passent en **binaire** (les octets tels quels), sans être traduites en JSON |
| **JavaScript** | Le langage exécuté par les navigateurs et les WebViews |
| **JPEG** | Le format de photo le plus courant. Il ne sait pas faire de transparence |
| **JSON** | Un format texte pour ranger des données : `{"nom": "valeur"}` |
| **k-moyennes (k-means)** | Une méthode qui range des valeurs (ici des couleurs) en *k* groupes de valeurs voisines |
| **Lab** | Un espace de couleurs construit pour imiter la vision humaine : `L` = clarté, `a` = du vert au rouge, `b` = du bleu au jaune |
| **Licence** | Le texte qui dit ce qu'on a le droit de faire avec un logiciel, une police ou un modèle |
| **Markdown** | Un format de texte simple avec mise en forme (`#` titre, `**gras**`) ; ce document en est un |
| **Marque internet** | Étiquette invisible posée par le système sur les fichiers téléchargés (*Mark of the Web* sous Windows, *quarantine* sous macOS) |
| **Masque** | Une image en niveaux de gris qui dit, pour chaque pixel, s'il appartient au vêtement (blanc) ou au fond (noir) |
| **Migration** | Un script SQL numéroté qui fait évoluer la structure de la base. Chacun n'est appliqué qu'une seule fois |
| **Modèle (d'IA)** | Un fichier qui contient une très grande formule mathématique et ses poids, réglés pendant l'entraînement. Celui de Penderie : u2netp |
| **Mutex (verrou)** | En Rust, un verrou qui garantit qu'une seule tâche à la fois utilise une ressource (ici, la connexion à la base) |
| **Node.js** | Un programme qui exécute du JavaScript en dehors d'un navigateur ; il fait tourner Vite |
| **npm** | Le gestionnaire de paquets de Node.js : il télécharge les bibliothèques JavaScript |
| **OFL** | *SIL Open Font License* : licence libre des polices Inter et Space Grotesk (usage et redistribution gratuits) |
| **ONNX** | Un format de fichier standard pour les modèles d'IA, lisible par différents moteurs (comme le PDF pour les documents) |
| **Option / Result** | En Rust, `Option` = « une valeur, ou rien » ; `Result` = « un résultat, ou une erreur » |
| **PNG** | Un format d'image qui peut contenir des zones transparentes |
| **Poids (d'un modèle)** | Les nombres réglés pendant l'entraînement d'un modèle d'IA. u2netp en a 1,1 million |
| **PowerShell** | Le langage de script et le terminal de Windows |
| **PRAGMA** | Une commande de réglage propre à SQLite (par exemple `PRAGMA user_version`, le numéro de version de la base) |
| **Props** | Les informations qu'un composant Svelte reçoit de celui qui l'affiche (`$props()`) |
| **Protocole `asset`** | L'adresse spéciale par laquelle Tauri donne à la WebView les photos du dossier `data/photos/`, et seulement celles-là |
| **Rechargement à chaud** | En mode développement, l'interface se met à jour dès qu'on enregistre un fichier |
| **Release / debug** | Deux façons de compiler : *debug* (rapide à fabriquer, pour tester) et *release* (optimisée, pour livrer) |
| **Requête (SQL)** | Une phrase en SQL qui demande quelque chose à la base : lire, ajouter, modifier ou supprimer des lignes |
| **Requête paramétrée** | Une requête avec des cases à remplir (`?1`, `?2`…) dans lesquelles la base place elle-même les valeurs |
| **Rune (Svelte)** | Un mot spécial de Svelte 5 qui commence par `$` : `$state`, `$derived`, `$props` |
| **Rust** | Le langage du cœur de l'application : compilé, rapide et très strict |
| **rustup** | L'installateur et le gestionnaire de versions de Rust |
| **Script** | Un fichier texte contenant une suite de commandes à exécuter |
| **SDK** | *Software Development Kit* : un ensemble d'outils et de bibliothèques pour programmer sur un système |
| **SIMD** | Des instructions du processeur qui font plusieurs calculs identiques d'un coup (8 ou 16 multiplications à la fois) |
| **Snippet (Svelte)** | Un morceau de HTML nommé qu'un composant transmet à un autre (par exemple, les boutons en bas d'une fenêtre) |
| **SQL** | Le langage pour créer et interroger une base de données (`SELECT`, `INSERT`, `UPDATE`, `DELETE`) |
| **SQLite** | Un moteur de base de données qui range toute la base dans un seul fichier, sans serveur |
| **Suppression en cascade** | Règle (`ON DELETE CASCADE`) qui supprime automatiquement les lignes liées quand on supprime une ligne |
| **Svelte** | Le framework de l'interface : il permet d'écrire HTML, CSS et TypeScript dans un même fichier `.svelte` |
| **Table** | Un tableau de la base de données : des colonnes fixes, une ligne par élément |
| **Tauri** | La boîte à outils qui assemble l'interface web et le cœur Rust en application de bureau |
| **Test automatique** | Un petit programme qui vérifie qu'un morceau de code fait ce qu'on attend |
| **Toast** | Un petit message temporaire en bas de l'écran (« Fiche enregistrée »), qui disparaît tout seul |
| **TOML** | Un format de fichier de réglages (utilisé par `Cargo.toml`) |
| **tract** | La bibliothèque Rust qui exécute le modèle de détourage, à l'intérieur de l'exécutable de Penderie |
| **Transaction** | Un groupe d'écritures dans la base qui réussit en entier ou pas du tout |
| **TypeScript** | JavaScript avec des types, vérifiés avant l'exécution |
| **UTF-8 / BOM** | UTF-8 est la façon standard d'écrire les lettres (accents compris) dans un fichier ; le BOM est une marque au début du fichier qui l'annonce |
| **Validation** | La vérification des données avant de les enregistrer (nom obligatoire, couleur valide…) |
| **Variable CSS** | Une valeur nommée (`--color-accent`) réutilisée partout dans les styles |
| **Vite** | L'outil qui prépare l'interface : il traduit TypeScript et Svelte, et sert l'interface en mode développement |
| **WebP** | Un format d'image récent, plus léger que le JPEG ; Penderie sait le lire |
| **WebView** | Un navigateur sans barre d'adresse, intégré dans une fenêtre d'application |
| **WebView2 / WKWebView / WebKitGTK** | Les WebViews de Windows (Edge), de macOS (Safari) et de Linux |
| **winget** | L'installateur de logiciels en ligne de commande intégré à Windows |

---

## Annexe : pourquoi ces choix techniques ?

| Choix | Pourquoi | Alternative écartée |
|---|---|---|
| **Tauri 2** | Application légère (WebView du système), cœur en Rust, sécurité par permissions | Electron : embarque un navigateur entier (150 Mo et plus) |
| **Svelte 5** pour l'interface | Syntaxe la plus proche du HTML et du CSS « normaux », peu de code à écrire, résultat léger (le travail est fait à la compilation) | React : très répandu mais plus verbeux et plus abstrait pour débuter |
| **Vite sans SvelteKit** | Une seule page, pas besoin de gestion d'adresses web : plus simple | SvelteKit : pensé pour les sites web à plusieurs pages |
| **TypeScript 6** | TypeScript 7 (réécrit en Go) n'est pas encore compatible avec l'outil de vérification de Svelte | — |
| **Polices embarquées** (fichiers officiels) | Hors ligne, licence OFL jointe aux fichiers | Google Fonts : nécessite internet |
| **Pas d'installateur** (`bundle.active = false`) | On livre un zip + un script lisible, comme demandé | Installateurs MSI / DMG |
| **Données dans le dossier d'application du compte** (`%LOCALAPPDATA%\Penderie\data` sous Windows, `~/Library/Application Support/Penderie/data` sous macOS) | Pas synchronisé avec le cloud : les photos restent sur l'ordinateur, et la base de données ne risque pas d'être abîmée par une synchronisation. Le bouton « Ouvrir le dossier des données » (en bas du menu, « Données stockées sur ce PC ») l'ouvre. *(Choix validé à l'étape 1.)* | Le dossier Documents : souvent synchronisé avec OneDrive ou iCloud |
| **Sauvegarde automatique faite par l'application**, au démarrage | Les données ne changent que quand l'application est ouverte. Rien n'est installé dans le système, donc rien à désinstaller, et pas de soupçon des antivirus. *(Choix validé à l'étape 1.)* | Une tâche planifiée Windows / un agent macOS : plus complexe, et créer une tâche planifiée par script est une technique classique des logiciels malveillants |
| **SQLite** (bibliothèque `rusqlite`, moteur inclus dans l'exécutable) | Une vraie base de données dans un seul fichier, sans serveur ni installation ; fiable grâce aux transactions ; facile à sauvegarder (on copie un fichier) | Un fichier JSON : tout réécrire à chaque modification, risque de fichier à moitié écrit ; un serveur de base de données (PostgreSQL…) : bien trop lourd pour un usage personnel |
| **Photos en fichiers, à côté de la base** | La base reste petite et rapide ; les photos restent des fichiers ordinaires, faciles à ouvrir et à sauvegarder | Les images rangées dans la base : base énorme, plus lente à copier |
| **Compteurs calculés** (nombre de fois porté, dernière fois) | Toujours justes, car calculés à partir de la liste des jours portés | Un compteur rangé à part : risque de devenir faux |
| **Recherche faite par Rust** | Mêmes règles partout (sans accents, plusieurs mots), vérifiées par un test, réutilisables par les écrans suivants | Une recherche écrite dans l'interface : à refaire pour chaque écran |
| **Vêtements d'exemple ajoutés au premier lancement, une seule fois** | Découvrir l'application avant d'avoir numérisé ses vêtements ; marqués comme exemples pour être retirés d'un clic sans toucher aux vrais | Une garde-robe vide au départ : moins parlant ; des exemples mélangés aux vrais vêtements : impossibles à retirer proprement |
| **Images d'exemple dessinées pour le projet** (SVG converti en PNG, puis compressé avec l'outil libre pngquant) | Aucun souci de droits d'auteur ; fichiers légers (12 à 49 Ko chacun, 332 Ko pour les 11) | Des photos trouvées sur internet : droits d'auteur incertains |
| **Thème sombre par variables CSS** | Une seule liste de couleurs à changer (`:root[data-theme="dark"]`), le reste de l'interface suit | Un deuxième jeu de styles complet : double travail |
| **Fenêtres avec l'élément HTML `<dialog>`** | Le navigateur gère lui-même le clavier (Échap pour fermer, la touche Tab reste dans la fenêtre) et l'accessibilité | Une bibliothèque d'interface toute faite : plus lourde, une dépendance de plus |
| **Détourage par le modèle u2netp** (4,6 Mo, licence Apache 2.0) | Léger, rapide, licence libre (usage et redistribution gratuits), bon résultat sur un fond uni. *(Comparaison montrée à l'étape 3.)* | IS-Net : 39 fois plus lourd et 5 fois plus lent ; RMBG : licence non commerciale ; un service en ligne : interdit (tout reste hors ligne) |
| **tract** pour exécuter le modèle (bibliothèque en pur Rust) | Compilé dans l'exécutable : aucune bibliothèque à livrer à côté, rien de téléchargé, binaire universel Mac sans difficulté | ONNX Runtime : plus rapide sur les gros modèles, mais un fichier `.dll` / `.dylib` à livrer, téléchargé pendant la compilation |
| **Couleur par k-moyennes et vote, dans l'espace Lab** | Simple, rapide (une fraction de seconde), sans IA, toujours le même résultat pour la même photo | La moyenne de tous les pixels : faussée par les ombres et les détails ; un modèle d'IA des couleurs : lourd pour peu de gain |
| **Photos enregistrées en PNG transparent, 1 024 pixels au plus** | Transparence conservée, qualité suffisante pour l'écran, dossier des données léger | JPEG : pas de transparence ; la photo en pleine taille : 10 à 30 fois plus lourde |
| **Bibliothèques optimisées même en mode développement** (`Cargo.toml`) | Le détourage reste rapide pendant les essais ; seule la première compilation est plus longue | Tout compiler sans optimisation : détourage et enregistrement beaucoup plus lents (section 7) |
| **Webcam par la WebView** (`getUserMedia`) | Une fonction standard : rien à ajouter, la WebView et le système gèrent les autorisations | Une bibliothèque Rust de caméra : du code différent pour chaque système |
| **Glisser-déposer géré par la page** (`dragDropEnabled: false` dans `tauri.conf.json`) | La page reçoit le contenu des fichiers, comme dans un navigateur, sans connaître leur chemin | Le glisser-déposer de Tauri : donne les chemins des fichiers, qu'il aurait fallu autoriser à lire |

# Comprendre le projet Penderie

Ce document explique **comment Penderie est construite**, pour apprendre les bases de l'informatique à travers un vrai projet. Il grandit avec l'application : il est complété à chaque étape.

> **État actuel : étape 1 sur 9, la préparation.** L'application s'ouvre, l'interface parle au cœur Rust et internet est bloqué. Elle ne gère pas encore de vêtements.

**Comment le lire :**

- Pas besoin de tout lire d'un coup. Les sections marquées *« à venir »* seront écrites aux étapes suivantes.
- Les mots techniques sont expliqués dans le **glossaire** (section 12).
- Le texte `écrit comme ceci` est du code, un nom de fichier ou une commande à taper.
- Les schémas s'affichent tout seuls sur GitHub et dans VS Code (avec une extension « Mermaid »). Ailleurs, tu verras leur texte, qui reste lisible.

## Journal des étapes

| Étape | Ce qui a été ajouté | Sections mises à jour |
|---|---|---|
| 1. Préparation | Projet Tauri qui s'ouvre, polices et couleurs de la maquette, pont interface ↔ Rust, verrous anti-internet, script de vérification de Windows | 1, 2, 3, 6, 7, 8, 9, 10, 11, 12 et l'annexe |

---

## Sommaire

1. [Vue d'ensemble](#1-vue-densemble)
2. [Les langages](#2-les-langages)
3. [Tauri et la WebView](#3-tauri-et-la-webview)
4. [La base de données](#4-la-base-de-données) *(à venir, étape 2)*
5. [Le détourage](#5-le-détourage) *(à venir, étape 3)*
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
| **Le garde-manger** | **Le dossier `data/`** : la base de données et les photos *(à partir de l'étape 2)* | SQLite, fichiers images |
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
        DATA[("Dossier data/<br/>base SQLite + photos<br/>(à partir de l'étape 2)")]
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
│  │        │  demande : invoke("app_info")        │                │
│  │        ▼          ▲ réponse (JSON)            │                │
│  │  Cœur Rust (Tauri) ─────────────────────────────► dossier data/ │
│  └───────────────────────────────────────────────┘                │
└───────────────────────────────────────────────────────────────────┘
                 ✕ aucune connexion vers internet
```

### Ce qui se passe quand tu cliques sur « Tester le pont avec Rust »

```mermaid
sequenceDiagram
    actor Toi
    participant UI as Interface (App.svelte)
    participant Pont as Pont Tauri
    participant Rust as Cœur Rust (lib.rs)
    Toi->>UI: clic sur « Tester le pont avec Rust »
    UI->>Pont: invoke("app_info")
    Pont->>Rust: appelle la fonction app_info()
    Rust-->>Pont: AppInfo (message, version, système)
    Pont-->>UI: la même réponse, traduite en JSON
    UI-->>Toi: affiche « Bonjour depuis Rust ! »
```

1. Le bouton déclenche la fonction `askRust()` écrite en TypeScript dans `src/App.svelte`.
2. Elle appelle `invoke("app_info")` : « Rust, exécute ta commande nommée `app_info` ».
3. Tauri transmet la demande à la fonction Rust `app_info`, dans `src-tauri/src/lib.rs`.
4. Rust remplit une structure `AppInfo` (nom, version, système, message) et la renvoie.
5. Tauri la traduit en **JSON**, un format texte que TypeScript sait lire.
6. Svelte affiche la réponse à l'écran.

À partir de l'étape 2, ce même chemin servira pour tout : « donne-moi la liste des vêtements », « enregistre cette fiche », etc.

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

Svelte permet d'écrire le HTML, le CSS et le TypeScript d'un même écran dans **un seul fichier**. Extrait simplifié de `src/App.svelte` :

```svelte
<script lang="ts">
  // 1. LE COMPORTEMENT (TypeScript)
  let waiting = $state(false);          // une valeur qui, si elle change, met l'écran à jour
  async function askRust() { /* ... */ }
</script>

<!-- 2. LA STRUCTURE (HTML) -->
<button class="primary" onclick={askRust} disabled={waiting}>
  Tester le pont avec Rust
</button>

<style>
  /* 3. L'APPARENCE (CSS) : ne s'applique qu'à ce fichier */
  .primary { background: var(--color-accent); }
</style>
```

Au moment de la fabrication, Svelte **traduit** ce fichier en HTML, CSS et JavaScript ordinaires.

### JavaScript et TypeScript

- **JavaScript** est le langage que les navigateurs et les WebViews exécutent.
- **TypeScript**, c'est du JavaScript avec des **types** : des étiquettes qui disent « ceci est un texte », « ceci est un nombre ». Si on se trompe (par exemple, additionner un nom et une date), TypeScript le signale **avant** que l'application ne tourne, comme un correcteur d'orthographe.
- La WebView ne lit pas le TypeScript : l'outil **Vite** le traduit en JavaScript.

Exemple tiré de `App.svelte` : on décrit la forme exacte de la réponse de Rust.

```ts
type AppInfo = {
  appName: string;   // string = du texte
  version: string;
  os: string;
  message: string;
};
```

### Rust

Rust est un langage **compilé** : le code est traduit à l'avance en instructions pour le processeur (section 7). Résultat : il est **rapide**, et son compilateur est très strict, ce qui évite toute une famille de bugs (plantages, corruption de mémoire). Il sert ici à tout ce qui touche au disque et aux calculs lourds.

La même réponse `AppInfo`, côté Rust (`src-tauri/src/lib.rs`) :

```rust
#[derive(Serialize)]                  // « sait se transformer en JSON »
#[serde(rename_all = "camelCase")]    // app_name (Rust) devient appName (TypeScript)
pub struct AppInfo {
    app_name: String,
    version: String,
    os: String,
    message: String,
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
| **SQL** | *(étape 2)* | Le langage pour interroger la base de données |
| **SVG** | les icônes | Un dessin décrit par du texte (des traits, des courbes) |

### Une convention de nommage

Dans le code, les **noms** (variables, fonctions, fichiers) sont **en anglais**, comme dans la quasi-totalité des projets et des bibliothèques. Les **commentaires** et tout ce que l'utilisateur voit sont **en français**. Un lexique des noms (par exemple `garment` = vêtement, `outfit` = tenue) sera ajouté à l'étape 2.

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
| `img-src` | `'self' data: blob:` | Les images de l'application, et celles fabriquées en mémoire (photos de la webcam, plus tard) |
| `font-src` | `'self'` | Les polices : seulement celles embarquées |
| `connect-src` | `ipc: http://ipc.localhost` | Les échanges de données : **uniquement** le pont vers Rust. Aucune adresse internet. |
| `object-src`, `frame-src` | `'none'` | Aucun module externe, aucune page dans la page |
| `base-uri`, `form-action` | `'none'` | Empêche de détourner les liens et les formulaires |

Le bouton **« Vérifier le blocage d'internet »** de l'écran de l'étape 1 tente volontairement une connexion, et montre qu'elle est refusée par la règle `connect-src`. L'adresse utilisée se termine par `.invalid`, un nom réservé qui n'existe nulle part : même si la CSP manquait, rien ne pourrait partir.

**Verrou 2 : les permissions (« capabilities »).** Avec Tauri 2, l'interface n'a **aucun pouvoir** par défaut. On lui en donne au cas par cas dans `src-tauri/capabilities/default.json`. Nous n'accordons que `core:default` (gérer la fenêtre, recevoir des événements). Il n'y a **pas** de module `http` (qui permettrait à Rust de faire des requêtes pour l'interface), **pas** de module d'ouverture de liens, **pas** de mise à jour automatique.

**Verrou 3 : le garde-fou de navigation** (`src-tauri/src/network_guard.rs`). Si un jour un lien vers un site web se glissait dans l'interface, la fenêtre refuserait d'y aller. Ce garde-fou a ses **tests automatiques** (section 7).

**Verrou 4 : côté Rust, aucune bibliothèque réseau.** On n'ajoute aucune « crate » qui sait contacter internet. Pas de télémétrie (statistiques envoyées à un serveur), pas de compte, pas de mise à jour.

> **Honnêteté :** sous Windows, WebView2 est un composant du système, maintenu par Microsoft. Windows le met à jour lui-même, comme Edge : cela ne passe pas par Penderie. Tauri désactive d'ailleurs par défaut la vérification « SmartScreen » des pages dans la WebView (qui enverrait les adresses visitées à Microsoft).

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
| `version` | `0.1.0` | Le numéro de version (on l'augmentera à chaque livraison) |
| `identifier` | `fr.penderie.garderobe` | L'identifiant unique de l'application, utilisé par macOS (sous forme de « nom de domaine à l'envers ») |
| `build.devUrl` | `http://127.0.0.1:1420` | Où trouver l'interface en mode développement |
| `build.frontendDist` | `../dist` | Où trouver l'interface fabriquée par Vite, pour l'embarquer |
| `build.beforeDevCommand` / `beforeBuildCommand` | `npm run dev` / `npm run build` | Ce que Tauri lance avant de démarrer |
| `app.windows` | 1200 × 780, minimum 900 × 600 | La taille de la fenêtre |
| `app.security.csp` / `devCsp` | voir le tableau plus haut | Les règles de sécurité (version finale / développement) |
| `app.security.freezePrototype` | `true` | Une protection de plus contre certaines attaques en JavaScript |
| `bundle.active` | `false` | Pas d'installateur : on livrera un simple zip (étapes 7 et 8) |
| `bundle.icon` | `icons/...` | Les icônes de l'application, à toutes les tailles |

---

## 4. La base de données

*À venir à l'étape 2.* On y verra ce qu'est **SQLite** (une base de données complète rangée dans **un seul fichier**, sans serveur), ce qu'est une **table**, une **requête SQL**, et le schéma réel de Penderie expliqué table par table.

---

## 5. Le détourage

*À venir à l'étape 3.* On y verra ce qu'est un **modèle d'IA**, le format **ONNX**, l'**inférence locale** (faire tourner le modèle sur ton ordinateur, sans internet) et pourquoi c'est un calcul lourd.

Le choix du modèle, déjà étudié (à valider avec toi avant l'étape 3) :

| Modèle | Licence vérifiée | Taille | Remarque |
|---|---|---|---|
| **U²-Net « petit » (u2netp)** | Apache 2.0 : usage et redistribution gratuits, y compris commerciaux | 4,6 Mo | Très léger et rapide, qualité correcte sur fond uni |
| **IS-Net (usage général)** | Apache 2.0 | 179 Mo | Contours plus précis, mais zip bien plus lourd et calcul plus lent |
| BiRefNet | MIT (libre) | plusieurs centaines de Mo | Excellent mais trop lourd pour nous |
| RMBG 1.4 / 2.0 (BRIA) | **Non commercial** | 40 à 900 Mo | Écarté (voir ci-dessous) |

**Que veut dire « non commercial » ?** Le modèle est gratuit **seulement** pour un usage sans but lucratif. Concrètement : interdit de vendre l'application ou de s'en servir dans une activité payante (et une zone grise apparaît vite, par exemple pour détourer des photos de vêtements qu'on revend en ligne). Il faut aussi garder la mention de l'auteur, et certains de ces modèles exigent d'accepter des conditions avant de les télécharger, ce qui complique leur redistribution dans un zip. Les licences **Apache 2.0** et **MIT** n'ont aucune de ces contraintes : il suffit de joindre le texte de la licence.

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
│   ├── App.svelte                 L'écran actuel (accueil de l'étape 1)
│   ├── styles/
│   │   ├── theme.css              Palette, polices, arrondis : TOUTES les couleurs sont ici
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
│   ├── src/
│   │   ├── main.rs                Point d'entrée : lance l'application
│   │   ├── lib.rs                 Assemble l'application et déclare les commandes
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

`assert!` veut dire « je certifie que… ». Si ce n'est pas vrai, le test échoue et `cargo test` le signale en rouge. Les noms des tests sont des phrases en français, pour être lisibles dans le résultat :

```text
test network_guard::tests::accepte_les_adresses_de_l_application ... ok
test network_guard::tests::refuse_internet ... ok
test network_guard::tests::serveur_de_dev_seulement_sur_le_port_1420 ... ok
```

### Bon à savoir

- **La première compilation est longue** (3 à 10 minutes) : Cargo compile environ 400 bibliothèques. Les suivantes ne recompilent que ce qui a changé.
- Le dossier `src-tauri/target/` peut peser **plusieurs Go**. Pour le vider : `cargo clean` dans `src-tauri` (il sera recréé à la prochaine compilation).
- **Debug ou release ?** En mode développement, Rust compile vite mais produit un programme plus lent (« debug »). La version finale est compilée avec toutes les optimisations (« release ») : plus long à fabriquer, plus rapide à l'usage.

---

## 8. La sécurité

Les quatre verrous anti-internet sont décrits dans la section 3. Le reste de cette section sera complété aux étapes 7 et 8 : **signature de code**, **SmartScreen** (Windows), **Gatekeeper** (macOS), **faux positifs des antivirus**, et pourquoi le script d'installation ne demande **jamais** les droits administrateur.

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
    commit id: "Étape 2 (à venir)"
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
- **Ce que tu dois voir :** le titre de l'étape, l'icône et le bouton deviennent prune **sans relancer** l'application (rechargement à chaud).
- **Ce que tu apprends :** les **variables CSS** centralisent les couleurs ; c'est ce qui rendra le thème sombre facile à ajouter.

### Exercice 2 : changer le message de Rust (cœur, Rust)

- **But :** modifier le cœur et voir la recompilation.
- **Fichier :** `src-tauri/src/lib.rs`
- **À faire :** remplace `"Bonjour depuis Rust !"` par le message de ton choix, puis enregistre.
- **Ce que tu dois voir :** dans le Terminal, Cargo recompile (quelques secondes), puis l'application redémarre. Clique sur « Tester le pont avec Rust » : ton message apparaît.
- **Ce que tu apprends :** l'interface et le cœur sont deux programmes différents ; le cœur doit être **recompilé** à chaque modification.

### Exercices 3 à 5

*À venir avec les étapes suivantes :* ajouter une catégorie de vêtements, ajouter un champ à la fiche vêtement, changer le nombre de sauvegardes conservées.

---

## 12. Glossaire

| Terme | Définition simple |
|---|---|
| **Application de bureau** | Un programme qui s'ouvre dans sa propre fenêtre sur l'ordinateur (par opposition à un site web) |
| **Build Tools (C++)** | Outils de Microsoft nécessaires pour fabriquer un `.exe` sous Windows (dont l'éditeur de liens) |
| **Capability (permission)** | Dans Tauri, un droit précis accordé à l'interface. Sans permission, l'interface ne peut rien demander au système |
| **Cargo** | Le gestionnaire de projets de Rust : il télécharge les bibliothèques, compile, lance les tests |
| **CDN** | Un serveur sur internet qui distribue des fichiers (polices, scripts). Penderie n'en utilise **aucun** |
| **CLAUDE.md** | Un fichier de notes que Claude Code lit automatiquement au début de chaque session : il y retrouve les règles et les décisions du projet |
| **Commande (Tauri)** | Une fonction Rust que l'interface a le droit d'appeler avec `invoke` |
| **Commit** | Une photo du projet enregistrée par Git, avec un message |
| **Compilateur** | Le programme qui traduit le code source en instructions pour le processeur |
| **Crate** | Une bibliothèque Rust (un paquet de code réutilisable) |
| **CSP** | *Content Security Policy* : la liste de ce que la page a le droit de charger. Tout le reste est bloqué |
| **CSS** | Le langage qui décrit l'apparence : couleurs, polices, tailles, placement |
| **Dépendance** | Une bibliothèque écrite par d'autres, utilisée par le projet |
| **Dépôt (repository)** | Un projet suivi par Git, avec tout son historique |
| **Exécutable** | Un fichier qui contient un programme prêt à lancer (`.exe` sous Windows) |
| **Framework** | Une boîte à outils qui impose une façon d'organiser le code (Svelte en est un) |
| **HTML** | Le langage qui décrit la structure d'une page : titres, textes, boutons |
| **IPC (le pont)** | *Inter-Process Communication* : la façon dont l'interface et Rust s'échangent des messages |
| **JavaScript** | Le langage exécuté par les navigateurs et les WebViews |
| **JSON** | Un format texte pour ranger des données : `{"nom": "valeur"}` |
| **Licence** | Le texte qui dit ce qu'on a le droit de faire avec un logiciel, une police ou un modèle |
| **Marque internet** | Étiquette invisible posée par le système sur les fichiers téléchargés (*Mark of the Web* sous Windows, *quarantine* sous macOS) |
| **Markdown** | Un format de texte simple avec mise en forme (`#` titre, `**gras**`) ; ce document en est un |
| **Node.js** | Un programme qui exécute du JavaScript en dehors d'un navigateur ; il fait tourner Vite |
| **npm** | Le gestionnaire de paquets de Node.js : il télécharge les bibliothèques JavaScript |
| **OFL** | *SIL Open Font License* : licence libre des polices Inter et Space Grotesk (usage et redistribution gratuits) |
| **PowerShell** | Le langage de script et le terminal de Windows |
| **Release / debug** | Deux façons de compiler : *debug* (rapide à fabriquer, pour tester) et *release* (optimisée, pour livrer) |
| **Rechargement à chaud** | En mode développement, l'interface se met à jour dès qu'on enregistre un fichier |
| **Rust** | Le langage du cœur de l'application : compilé, rapide et très strict |
| **rustup** | L'installateur et le gestionnaire de versions de Rust |
| **Script** | Un fichier texte contenant une suite de commandes à exécuter |
| **SDK** | *Software Development Kit* : un ensemble d'outils et de bibliothèques pour programmer sur un système |
| **Svelte** | Le framework de l'interface : il permet d'écrire HTML, CSS et TypeScript dans un même fichier `.svelte` |
| **Tauri** | La boîte à outils qui assemble l'interface web et le cœur Rust en application de bureau |
| **Test automatique** | Un petit programme qui vérifie qu'un morceau de code fait ce qu'on attend |
| **TOML** | Un format de fichier de réglages (utilisé par `Cargo.toml`) |
| **TypeScript** | JavaScript avec des types, vérifiés avant l'exécution |
| **UTF-8 / BOM** | UTF-8 est la façon standard d'écrire les lettres (accents compris) dans un fichier ; le BOM est une marque au début du fichier qui l'annonce |
| **Variable CSS** | Une valeur nommée (`--color-accent`) réutilisée partout dans les styles |
| **Vite** | L'outil qui prépare l'interface : il traduit TypeScript et Svelte, et sert l'interface en mode développement |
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
| **Données dans le dossier d'application du compte** (`%LOCALAPPDATA%\Penderie\data` sous Windows, `~/Library/Application Support/Penderie/data` sous macOS) | Pas synchronisé avec le cloud : les photos restent sur l'ordinateur, et la base de données ne risque pas d'être abîmée par une synchronisation. Un bouton de l'application ouvrira ce dossier. *(Choix validé à l'étape 1.)* | Le dossier Documents : souvent synchronisé avec OneDrive ou iCloud |
| **Sauvegarde automatique faite par l'application**, au démarrage | Les données ne changent que quand l'application est ouverte. Rien n'est installé dans le système, donc rien à désinstaller, et pas de soupçon des antivirus. *(Choix validé à l'étape 1.)* | Une tâche planifiée Windows / un agent macOS : plus complexe, et créer une tâche planifiée par script est une technique classique des logiciels malveillants |

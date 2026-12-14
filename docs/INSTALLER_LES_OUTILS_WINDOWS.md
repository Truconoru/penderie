# Préparer ton PC Windows pour développer Penderie

À faire **une seule fois**. Prévois 30 à 60 minutes (ce sont surtout des téléchargements) et environ **15 Go** d'espace libre.

> Ces outils servent à **fabriquer** l'application sur ton PC. La personne à qui tu donneras Penderie n'aura besoin d'**aucun** d'eux : elle recevra l'application déjà fabriquée.

---

## 1. La liste, et à quoi sert chaque outil

| Outil | À quoi il sert dans Penderie | Obligatoire ? |
|---|---|---|
| **Microsoft C++ Build Tools** | Rust s'en sert pour fabriquer le `.exe` final. Il fournit l'« éditeur de liens » (*linker*), qui assemble les morceaux compilés en un seul programme, et le **SDK Windows** (les bibliothèques de Windows : fenêtres, fichiers, etc.). | Oui |
| **WebView2** | Le moteur d'affichage (celui du navigateur Edge) qui dessine l'interface dans la fenêtre. Il est **déjà présent** sur Windows 11 et sur Windows 10 à jour. | Oui (souvent déjà là) |
| **Rust** (installé par *rustup*) | Le compilateur du cœur de l'application (`rustc`) et son gestionnaire de projets (`cargo`). *rustup* sert à installer Rust et à le mettre à jour. | Oui |
| **Node.js LTS** (avec *npm*) | Fait tourner les outils de l'interface (Vite, Svelte, TypeScript). *npm* télécharge ces outils. « LTS » veut dire « version stable, maintenue longtemps ». | Oui |
| **Git** | Garde l'historique du code et l'échange avec GitHub. | Oui |
| **Visual Studio Code** | Un éditeur de code gratuit, avec des extensions pour Svelte, Rust et Tauri. | Conseillé |

---

## 2. Méthode conseillée : copier-coller des commandes `winget`

`winget` est l'installateur de logiciels intégré à Windows 10 et 11. Il télécharge les logiciels depuis leurs sources officielles.

1. Ouvre le menu Démarrer, tape **Terminal** et ouvre-le.
2. Copie une commande ci-dessous, colle-la dans le Terminal (clic droit ou `Ctrl+V`), puis appuie sur **Entrée**.
3. Attends la fin de chaque installation avant de passer à la suivante.

Windows affichera parfois une demande d'autorisation administrateur : c'est normal pour ces **outils de développement**. L'application Penderie, elle, ne demandera jamais ces droits.

### Étape 1 : Microsoft C++ Build Tools (la plus longue : 10 à 20 minutes)

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

La partie `--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended` revient à cocher la case **« Développement Desktop en C++ »** (avec le SDK Windows) dans l'installateur.

### Étape 2 : Rust

```powershell
winget install --id Rustlang.Rustup
```

Ensuite, **ferme le Terminal et rouvre-le** : un Terminal ouvert avant l'installation ne « voit » pas les nouveaux programmes. Puis :

```powershell
rustup default stable-msvc
```

Cette commande choisit la version de Rust qui utilise les outils de Microsoft (« MSVC ») installés à l'étape 1.

### Étape 3 : Node.js (version LTS)

```powershell
winget install --id OpenJS.NodeJS.LTS
```

### Étape 4 : Git

```powershell
winget install --id Git.Git
```

### Étape 5 (conseillée) : Visual Studio Code

```powershell
winget install --id Microsoft.VisualStudioCode
```

Quand tu ouvriras le dossier du projet dans VS Code, il te proposera d'installer les extensions recommandées (Svelte, Rust, Tauri) : accepte.

### Étape 6 (seulement si la vérification dit qu'il manque) : WebView2

```powershell
winget install --id Microsoft.EdgeWebView2Runtime
```

### Étape 7 : autoriser npm dans PowerShell (une fois)

Par défaut, Windows interdit à PowerShell d'exécuter des scripts, y compris le petit script de lancement de `npm`. Sans ce réglage, `npm install` affiche l'erreur *« l'exécution de scripts est désactivée sur ce système »*.

```powershell
Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned
```

Ce que ça change : les scripts **créés sur ton PC** peuvent s'exécuter ; les scripts **téléchargés d'internet** restent bloqués tant qu'ils ne sont pas signés ou « débloqués ». Le réglage ne concerne que ton compte utilisateur et ne demande pas les droits administrateur. C'est le réglage par défaut des versions « serveur » de Windows.

---

## 3. Méthode manuelle (si `winget` ne fonctionne pas)

| Outil | Où le télécharger | Quoi choisir |
|---|---|---|
| C++ Build Tools | <https://visualstudio.microsoft.com/fr/visual-cpp-build-tools/> | Cocher **« Développement Desktop en C++ »**, puis Installer |
| Rust | <https://rustup.rs> | Lancer `rustup-init.exe`, puis Entrée (installation par défaut) |
| Node.js | <https://nodejs.org/fr> | Le bouton **LTS** |
| Git | <https://git-scm.com/download/win> | Garder les options par défaut |
| VS Code | <https://code.visualstudio.com> | Installation par défaut |

---

## 4. Vérifier que tout est prêt

Le projet contient un script qui **vérifie sans rien modifier** : `outils\verifier-environnement-windows.ps1`.

- Fais un clic droit dessus, puis **« Exécuter avec PowerShell »** (sous Windows 11 : clic droit, puis « Afficher d'autres options » d'abord).
- Ou, dans un Terminal ouvert dans le dossier du projet :

```powershell
powershell -ExecutionPolicy Bypass -File .\outils\verifier-environnement-windows.ps1
```

Il affiche `[OK]` en vert ou `[A FAIRE]` en jaune pour chaque outil, puis la liste de ce qu'il reste à faire.

Tu peux aussi vérifier à la main, une commande à la fois :

```powershell
rustc --version
```

```powershell
node --version
```

```powershell
git --version
```

Chaque commande doit répondre par un numéro de version (et pas par « n'est pas reconnu… »).

---

## 5. Où ranger le projet ?

Range le projet dans un dossier **simple et hors OneDrive**, par exemple `C:\dev\penderie`.

Pourquoi pas dans « Documents » ou sur le Bureau ? Sur beaucoup de PC, ces dossiers sont synchronisés avec OneDrive. Or un projet contient des dizaines de milliers de petits fichiers temporaires (`node_modules`, `src-tauri\target`) : OneDrive essaierait de tout envoyer dans le cloud, ce qui ralentit tout et peut bloquer la compilation.

---

## 6. Lancer Penderie en mode développement

Dans un Terminal, place-toi dans le dossier du projet :

```powershell
cd C:\dev\penderie
```

Installe les dépendances de l'interface (à refaire seulement quand `package.json` change) :

```powershell
npm install
```

Lance l'application :

```powershell
npm run tauri dev
```

Ce que fait cette commande :

1. elle démarre **Vite**, qui prépare l'interface et la sert à l'adresse `http://127.0.0.1:1420` (visible uniquement depuis ton PC) ;
2. elle compile le cœur **Rust** (la **première fois : 3 à 10 minutes**, car Rust compile environ 400 bibliothèques ; ensuite, quelques secondes) ;
3. elle ouvre la fenêtre de Penderie.

Pendant que l'application tourne, si tu modifies un fichier de l'interface (`src\...`), la fenêtre se met à jour toute seule. Si tu modifies un fichier Rust (`src-tauri\src\...`), l'application est recompilée puis relancée.

Pour arrêter : ferme la fenêtre, ou appuie sur `Ctrl+C` dans le Terminal.

---

## 7. Problèmes fréquents

| Message | Cause probable | Solution |
|---|---|---|
| `linker 'link.exe' not found` | Build Tools absents, ou case C++ non cochée | Refaire l'étape 1 |
| `npm.ps1 ne peut pas être chargé` / `l'exécution de scripts est désactivée` | Réglage de sécurité de PowerShell | Étape 7 |
| `'cargo' n'est pas reconnu…` (ou `node`, `git`) | Le Terminal a été ouvert avant l'installation | Fermer et rouvrir le Terminal |
| `Port 1420 is already in use` | Un autre `npm run tauri dev` tourne encore | Fermer l'autre Terminal, ou `Ctrl+C` dedans |
| La première compilation est très lente | L'antivirus analyse chaque fichier produit par la compilation | C'est normal la première fois ; les suivantes sont bien plus rapides |

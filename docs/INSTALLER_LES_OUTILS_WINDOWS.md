# Préparer ton PC Windows pour développer Penderie

À faire **une seule fois**. Prévois 30 à 60 minutes (ce sont surtout des téléchargements) et environ **15 Go** d'espace libre.

> Ces outils servent à **fabriquer** l'application sur ton PC. La personne à qui tu donneras Penderie n'aura besoin d'**aucun** d'eux : elle recevra l'application déjà fabriquée, dans un zip (section 7).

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

Le projet contient un script qui **vérifie sans rien modifier** : `outils\verifier-environnement-windows.ps1`. Il faut donc d'abord avoir mis le projet sur ton PC (section 5).

- Dans l'Explorateur, ouvre le dossier `outils` du projet et **double-clique sur `verifier-environnement-windows.cmd`** : il lance le script pour toi.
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

### Récupérer le projet depuis GitHub (conseillé depuis l'étape 8)

Le projet est sur GitHub (`https://github.com/Truconoru/penderie`). Le plus simple est de le **cloner** dans `C:\dev` : une seule commande (`git pull`) suffit ensuite pour récupérer les nouveautés, et les fichiers clonés ne portent pas la marque internet. Le pas à pas est dans `docs/GITHUB_PAS_A_PAS.md`, partie 2.

### Ou : mettre dans ce dossier le projet reçu en zip

1. **Avant d'extraire**, fais un clic droit sur le zip du projet (par exemple `penderie-etape7.zip`), puis **Propriétés**. Si une case **« Débloquer »** apparaît en bas de l'onglet Général, coche-la, puis clique sur **OK**. Sinon, chaque fichier extrait garderait la **marque internet** du téléchargement, et Windows afficherait une alerte à chaque double-clic sur un fichier `.cmd` du projet (`docs/COMPRENDRE_LE_PROJET.md`, section 11).
2. Clic droit sur le zip, **Extraire tout…**, choisis le dossier `C:\dev`, puis **Extraire**. Le projet est alors dans `C:\dev\penderie`.

Pour passer à une version plus récente du projet, n'extrais pas le nouveau zip par-dessus l'ancien dossier : les fichiers supprimés entre-temps y resteraient et pourraient provoquer des erreurs. Renomme d'abord l'ancien dossier (par exemple en `penderie-ancien`), extrais le nouveau zip, puis supprime l'ancien dossier quand tout marche. Tes données ne sont pas dans le dossier du projet : elles ne craignent rien. Seul inconvénient : la première compilation sera de nouveau longue.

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
2. elle compile le cœur **Rust** (la **première fois : une dizaine de minutes**, car Rust compile environ 300 bibliothèques, dont le moteur du détourage ; ensuite, quelques secondes) ;
3. elle ouvre la fenêtre de Penderie.

Pendant que l'application tourne, si tu modifies un fichier de l'interface (`src\...`), la fenêtre se met à jour toute seule. Si tu modifies un fichier Rust (`src-tauri\src\...`), l'application est recompilée puis relancée.

Pour arrêter : ferme la fenêtre, ou appuie sur `Ctrl+C` dans le Terminal.

---

## 7. Fabriquer le zip à donner

Le zip contient Penderie prête à installer, avec les scripts d'installation et de désinstallation, le mode d'emploi et les licences (`docs/COMPRENDRE_LE_PROJET.md`, sections 10 et 12).

1. Ferme Penderie si elle est ouverte, et arrête `npm run tauri dev` s'il tourne (`Ctrl+C` dans son Terminal).
2. Dans l'Explorateur, ouvre le dossier du projet, puis le dossier `outils`.
3. Double-clique sur **`fabriquer-zip-windows.cmd`**. Une fenêtre noire s'ouvre et affiche chaque étape. La première fois, la compilation prend **10 minutes ou plus** ; ensuite, quelques minutes.
4. À la fin, elle affiche « Zip prêt. », le chemin du zip (`livraison\Penderie-0.9.0-windows-x64.zip`, dans le dossier du projet), sa taille (17 Mo environ) et son empreinte SHA-256. Appuie sur une touche pour fermer.

Si quelque chose ne va pas, le message en rouge dit quoi faire (voir aussi la section 8). Un avertissement en jaune « Listes de licences : PAS à jour » veut dire qu'une bibliothèque a changé depuis la dernière génération des listes de licences : le zip est fabriqué quand même, mais relance ensuite `node outils/generer-licences.mjs` dans le dossier du projet. Il faut pour cela installer **cargo-about**, une seule fois :

```powershell
cargo install cargo-about --locked --features cli
```

### Essayer l'installation, comme la personne qui recevra le zip

1. Copie le zip dans un autre dossier, par exemple Téléchargements.
2. Clic droit sur le zip, **Extraire tout…**, puis **Extraire**.
3. Dans le dossier extrait, double-clique sur **Installer Penderie**, et suis la fenêtre noire.
4. Vérifie : l'icône Penderie sur le Bureau, Penderie dans le menu Démarrer, Penderie dans Paramètres > Applications.

Un zip que tu as fabriqué toi-même ne porte pas la **marque internet** : tu ne verras donc pas l'alerte SmartScreen (« Windows a protégé votre ordinateur »). Pour la voir comme la personne qui recevra le zip, il faut qu'il ait été **téléchargé** : dépose-le sur un stockage en ligne (OneDrive, Google Drive…) depuis ton navigateur, puis retélécharge-le.

### Donner le zip à quelqu'un

Une clé USB, un stockage en ligne ou un service de transfert de fichiers conviennent. Le courriel, moins : beaucoup de messageries (Gmail, par exemple) refusent les pièces jointes qui contiennent un programme, même rangé dans un zip, et le zip est proche de leur taille maximale.

---

## 8. Problèmes fréquents

| Message | Cause probable | Solution |
|---|---|---|
| `linker 'link.exe' not found` | Build Tools absents, ou case C++ non cochée | Refaire l'étape 1 |
| `npm.ps1 ne peut pas être chargé` / `l'exécution de scripts est désactivée` | Réglage de sécurité de PowerShell | Étape 7 |
| `'cargo' n'est pas reconnu…` (ou `node`, `git`) | Le Terminal a été ouvert avant l'installation | Fermer et rouvrir le Terminal |
| Double-clic sur un `.cmd` du projet : « Windows a protégé votre ordinateur » ou « Voulez-vous exécuter ce fichier ? » | Le zip du projet a été extrait sans être débloqué : ses fichiers portent la marque internet | « Informations complémentaires », puis « Exécuter quand même » (ou « Exécuter ») ; la prochaine fois, débloque le zip avant de l'extraire (section 5) |
| `Port 1420 is already in use` | Un autre `npm run tauri dev` tourne encore | Fermer l'autre Terminal, ou `Ctrl+C` dedans |
| La première compilation est très lente | L'antivirus analyse chaque fichier produit par la compilation | C'est normal la première fois ; les suivantes sont bien plus rapides |
| `Could not find ml64.exe` | Outils C++ incomplets (`ml64.exe`, l'assembleur de Microsoft, sert à compiler le moteur du détourage) | Refaire l'étape 1, case « Développement Desktop en C++ » cochée |
| Fabrication du zip : « … doit être enregistré en « UTF-8 avec BOM » » | Un script a été réenregistré avec un autre encodage | Dans VS Code, en bas à droite : clic sur l'encodage, « Save with Encoding », « UTF-8 with BOM » (exercice 9 de `docs/COMPRENDRE_LE_PROJET.md`) |
| Fabrication du zip : « Le programme compilé indique la version … » | Le programme trouvé n'est pas celui qui vient d'être compilé | Supprimer `src-tauri\target\release\penderie.exe`, puis relancer la fabrication |

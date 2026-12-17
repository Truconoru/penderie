# GitHub pas à pas : fabriquer et donner la version Mac

Tu n'as pas de Mac : c'est un Mac **prêté par GitHub** qui fabrique la version Mac de Penderie. Ce guide explique, clic par clic, comment lui demander de la fabriquer, comment récupérer le zip, et comment le donner à la personne qui a un Mac.

Pour comprendre ce qui se passe derrière (Git, GitHub Actions, Gatekeeper), voir `docs/COMPRENDRE_LE_PROJET.md`, sections 10 à 13.

Sommaire :

1. Le dépôt GitHub de Penderie
2. Mettre le projet de ton PC en lien avec GitHub
3. Fabriquer les zips
4. Récupérer le zip Mac
5. Donner le zip à la personne qui a un Mac
6. Une nouvelle version
7. Si quelque chose ne marche pas
8. Public ou privé ?


## 1. Le dépôt GitHub de Penderie

Le **dépôt** est la copie du projet (code + historique) rangée sur GitHub. Celui de Penderie existe déjà : **https://github.com/Truconoru/penderie**.

Pour mémoire, voici comment on en crée un (tu n'as pas à le refaire) :

1. Se connecter sur https://github.com (un compte gratuit suffit).
2. En haut à droite, bouton **+**, puis **New repository**.
3. **Repository name** : `penderie`. Ne rien cocher d'autre (pas de README, pas de licence : le projet a déjà les siens).
4. Choisir **Public** ou **Private** (voir la partie 8), puis **Create repository**.

Le projet est ensuite « envoyé » dans le dépôt depuis un ordinateur qui a Git, avec la commande `git push` (partie 2).


## 2. Mettre le projet de ton PC en lien avec GitHub

Jusqu'à l'étape 7, tu recevais le projet dans un zip. Désormais, le plus simple est de le **cloner** : Git télécharge le projet et se souvient d'où il vient ; une seule commande suffit ensuite pour le mettre à jour. Autre avantage : les fichiers clonés ne portent pas la « marque internet » (`docs/COMPRENDRE_LE_PROJET.md`, section 11), Windows ne bloque donc pas les fichiers `.cmd` du projet.

### La première fois

1. Ferme Penderie et arrête `npm run tauri dev` s'il tourne (`Ctrl+C` dans son Terminal).
2. Mets l'ancien dossier de côté : dans l'Explorateur, renomme `C:\dev\penderie` en `C:\dev\penderie-ancien` (tu le supprimeras une fois que tout marche). Tes **données** (vêtements, photos, sauvegardes) ne sont pas dans le dossier du projet : elles ne bougent pas.
3. Dans le Terminal Windows, va dans le dossier `C:\dev` :

   ```powershell
   cd C:\dev
   ```

4. Clone le dépôt :

   ```powershell
   git clone https://github.com/Truconoru/penderie.git
   ```

   Un nouveau dossier `C:\dev\penderie` est créé, avec tout le projet et son historique.
5. Va dans ce dossier, puis installe les bibliothèques JavaScript, comme pour un projet reçu en zip :

   ```powershell
   cd C:\dev\penderie
   ```

   ```powershell
   npm install
   ```

   La première compilation (`npm run tauri dev`, ou la fabrication du zip Windows) sera de nouveau longue : le dossier `src-tauri\target`, où Rust garde ce qu'il a déjà compilé, est resté dans l'ancien dossier.
6. Dis à Git qui tu es, pour signer tes commits (une seule fois par PC). Ce nom et cette adresse sont écrits dans chaque commit, et donc **visibles par tous** dans un dépôt public. Plutôt que ta vraie adresse, prends celle que GitHub te réserve : sur github.com, clique sur ta photo en haut à droite, puis **Settings**, puis **Emails** ; coche **Keep my email addresses private** ; l'adresse à utiliser s'affiche sous la case. Elle ressemble à `12345678+Truconoru@users.noreply.github.com`.

   ```powershell
   git config --global user.name "Truconoru"
   ```

   ```powershell
   git config --global user.email "12345678+Truconoru@users.noreply.github.com"
   ```

   (Remplace l'adresse par celle que GitHub t'affiche.)

### Ensuite

Pour récupérer les dernières modifications du dépôt (dans `C:\dev\penderie`) :

```powershell
git pull
```

Pour envoyer tes propres modifications sur GitHub, enregistre-les dans un commit, puis envoie-le :

```powershell
git add -A
```

```powershell
git commit -m "Ce que j'ai changé, en une phrase"
```

```powershell
git push
```

La première fois, `git push` ouvre une fenêtre de connexion à GitHub (« Git Credential Manager », installé avec Git) : choisis la connexion par le navigateur, connecte-toi, puis autorise. Git s'en souvient ensuite.

Après chaque envoi, GitHub lance tout seul les **vérifications** (onglet **Actions** du dépôt, « Vérifications ») : il compile Penderie sous Linux et lance tous les tests. La première fois, cela prend une dizaine de minutes ; ensuite, une à trois minutes (GitHub garde ce qui est déjà compilé, sauf si les bibliothèques changent). Une coche verte veut dire que tout va bien ; une croix rouge, voir la partie 7.


## 3. Fabriquer les zips

La fabrication des zips ne se lance pas toute seule (elle dure une vingtaine de minutes) : il faut la demander.

1. Ouvre https://github.com/Truconoru/penderie et connecte-toi.
2. Clique sur l'onglet **Actions**, en haut de la page.
3. Dans la liste de gauche, clique sur **Fabriquer les zips**.
4. À droite, un bandeau dit « This workflow has a workflow_dispatch event trigger. » : clique sur le bouton **Run workflow**, laisse **Branch: main**, puis clique sur le bouton vert **Run workflow**.
5. Après quelques secondes, une ligne apparaît dans la liste, avec un rond jaune qui tourne : la fabrication a commencé. Clique dessus pour la suivre.

Sur la page de la fabrication, chaque **job** (morceau du travail, chacun sur son ordinateur) a sa ligne :

| Job | Ce qu'il fait | Durée environ |
|---|---|---|
| Zip Mac | Compile Penderie pour les deux sortes de Mac, fabrique le zip, l'essaie | 17 min |
| Essai du zip Mac (macos-15-intel) | Installe, ouvre, ferme et désinstalle Penderie sur un Mac Intel | 1 min |
| Essai du zip Mac (macos-26) | La même chose sur le macOS le plus récent | 1 min |
| Zip Windows (bonus) | Fabrique le zip Windows avec le script de ton PC, et l'essaie | 12 à 16 min |

Les durées sont celles mesurées en décembre 2026 ; les deux essais commencent quand « Zip Mac » a fini. Tu peux fermer la page : la fabrication continue sans toi. Quand tout est fini, chaque job a une **coche verte**. GitHub t'envoie un courriel si quelque chose échoue.


## 4. Récupérer le zip Mac

1. Sur la page de la fabrication (onglet **Actions**, puis la ligne de la fabrication), descends jusqu'à la partie **Artifacts**, sous le schéma des jobs.
2. Clique sur **Penderie-0.9.0-macos.zip** (le numéro est celui de la version ; environ 37 Mo). Le navigateur télécharge le zip **tel quel**, dans ton dossier Téléchargements.
3. **Ne l'ouvre pas** et ne le recompresse pas sous Windows (voir la partie 5).

Tu trouveras au même endroit :

- **Penderie-0.9.0-windows-x64.zip** : le zip Windows, fabriqué par GitHub (bonus ; celui que tu fabriques sur ton PC reste la référence) ;
- **capture-mac-…** et **capture-windows** : des captures d'écran de Penderie ouverte sur les ordinateurs de GitHub, la preuve qu'elle s'est bien lancée. Celles-là sont dans un zip (GitHub range les captures ainsi).

Les artifacts sont gardés **90 jours**, puis effacés. Garde le zip Mac sur ton PC ; s'il a disparu de GitHub, relance simplement une fabrication.

**Pour vérifier le zip** (facultatif) : le job « Zip Mac » affiche son **empreinte SHA-256** (clique sur le job, puis sur l'étape « Fabriquer le zip (outils/fabriquer-zip-macos.sh) » ; c'est la dernière ligne). Calcule celle du fichier téléchargé, dans le Terminal Windows :

```powershell
Get-FileHash $HOME\Downloads\Penderie-0.9.0-macos.zip
```

Les deux empreintes doivent être identiques (sans tenir compte des majuscules).


## 5. Donner le zip à la personne qui a un Mac

**Comment l'envoyer :**

- **Une clé USB** : copie le fichier zip dessus, tel quel.
- **Un service d'envoi de gros fichiers** (WeTransfer, Google Drive, iCloud Drive, OneDrive…) : envoie le fichier zip, et la personne le télécharge sur son Mac.
- **Pas en pièce jointe d'un courriel** : Gmail refuse les zips qui contiennent un programme, et le zip (environ 37 Mo) dépasse la taille permise par la plupart des messageries (25 Mo chez Gmail).

**Deux règles :**

1. **Ne jamais ouvrir puis recompresser le zip Mac sous Windows.** Windows ne connaît pas le « droit d'exécution » des fichiers Mac : le zip recompressé ne marcherait plus (le Mac dirait que la personne ne dispose pas des autorisations nécessaires).
2. **Le donner à une personne de confiance, qui t'attend.** Son Mac va lui demander de faire confiance à un programme que personne n'a vérifié (c'est normal, et le LISEZMOI l'explique) : elle doit savoir qu'il vient de toi.

**Ce qu'il faut lui dire :** « Double-clique sur le zip, puis ouvre le fichier LISEZMOI, partie Sur un Mac. » Le LISEZMOI est dans le zip. Tu peux aussi lui envoyer le lien de sa version en ligne, plus agréable à lire : https://github.com/Truconoru/penderie/blob/main/packaging/LISEZMOI.md

**Ce que tu peux lui demander de vérifier la première fois** (les ordinateurs de GitHub ne savent pas le faire) :

- que « Ouvrir quand même » (Réglages Système > Confidentialité et sécurité) a bien permis de lancer Installer Penderie ;
- que Penderie s'ouvre depuis le Launchpad (« Apps » sur macOS 26), et que les vêtements d'exemple s'affichent ;
- que la webcam marche (écran Numériser), après avoir répondu « Autoriser » au Mac ;
- que glisser une photo du Finder dans l'écran Numériser marche ;
- qu'un look s'exporte en image (Galerie) et que « Exporter mes données… » (écran Tes données) crée bien un zip.


## 6. Une nouvelle version

Après une modification de Penderie :

1. Change le numéro de version dans `src-tauri/tauri.conf.json`, `package.json` et `src-tauri/Cargo.toml` (ligne `version` de `[package]`), puis lance `npm install` et `npm run tauri dev` une fois : ils recopient le numéro dans `package-lock.json` et `src-tauri/Cargo.lock`.
2. Enregistre et envoie (partie 2) : `git add -A`, `git commit -m "…"`, `git push`.
3. Attends la coche verte des vérifications, puis lance **Fabriquer les zips** (partie 3).

**Variante avec une étiquette de version.** Une étiquette marque un commit comme « la version 0.9.0 ». L'envoyer lance la fabrication des zips toute seule :

```powershell
git tag v0.9.0
```

```powershell
git push origin v0.9.0
```

Si tu veux garder les zips plus de 90 jours, sur une page à toi : onglet **Code**, à droite **Releases**, **Create a new release** (ou **Draft a new release**), choisis l'étiquette, écris quelques lignes, glisse les deux zips dans la zone des fichiers, puis **Publish release**. Attention : dans un dépôt public, une release est visible par tout le monde.

La personne qui a un Mac installe la nouvelle version comme la première (LISEZMOI, « Mettre à jour Penderie ») : ses vêtements ne bougent pas.


## 7. Si quelque chose ne marche pas

**Une croix rouge dans l'onglet Actions.** Clique sur la ligne, puis sur le job en rouge : les étapes s'affichent, et celle qui a échoué est ouverte, avec ses messages. Les dernières lignes disent en général ce qui ne va pas (une erreur de compilation, un test qui échoue, un script qui s'arrête avec « La fabrication du zip a échoué : … »).

**Un échec passager** (coupure de réseau sur l'ordinateur de GitHub, téléchargement interrompu, pas de Mac libre chez GitHub : « The job was not acquired by Runner… ») : bouton **Re-run jobs** en haut à droite, puis **Re-run failed jobs**.

**Un job qui reste « Queued » (« Waiting for a runner to pick up this job… ») sans fin, ou un message qui parle d'une image retirée (« deprecated »)** : GitHub a retiré un des ordinateurs nommés dans `.github/workflows/zips.yml` ou `verifications.yml` (par exemple `macos-15`, quand il sera trop ancien). Remplace son nom par un plus récent (la liste est sur https://github.com/actions/runner-images), puis envoie la modification.

**Le bouton « Run workflow » n'apparaît pas** : il faut être connecté avec le compte propriétaire du dépôt, et que le fichier `zips.yml` soit sur la branche `main`.


## 8. Public ou privé ?

Le dépôt a été créé **public**.

| | Public | Privé |
|---|---|---|
| Qui voit le code | Tout le monde | Toi, et les personnes que tu invites |
| Qui peut télécharger les zips (artifacts) | Toute personne connectée à GitHub | Toi, et les personnes que tu invites |
| Qui peut modifier | Toi seul (et les personnes que tu invites) | Pareil |
| GitHub Actions | Gratuit, sans limite | Gratuit dans la limite de 12 dollars de calcul par mois : environ 190 minutes de Mac, soit environ 8 fabrications des zips par mois (une vingtaine de minutes de Mac chacune, plus la partie Windows) |

Le code ne contient aucune donnée personnelle : tes vêtements et tes photos restent sur ton ordinateur. Rendre le dépôt public n'expose donc que le code de Penderie.

Si tu le passes en privé : sans moyen de paiement enregistré, GitHub **arrête** les fabrications une fois la limite du mois atteinte, il ne facture rien. Pour changer : sur la page du dépôt, onglet **Settings**, tout en bas (« Danger Zone »), **Change repository visibility**.

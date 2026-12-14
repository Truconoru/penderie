> **Demande initiale du projet**, telle qu'elle a été écrite au départ (texte non modifié).
> Les décisions prises depuis sont listées dans `CLAUDE.md` et dans l'annexe de `docs/COMPRENDRE_LE_PROJET.md`.

# Projet « Penderie » — application desktop pour numériser sa garde-robe

> Prompt à donner à Claude Code. Travaille **étape par étape** (voir « Plan de travail » en bas), montre-moi le résultat à chaque étape et attends mon accord avant de passer à la suivante. Je débute en programmation : explique ce que tu fais en termes simples, en français.

---

## 1. Contexte

- Je veux une application de bureau pour **photographier, cataloguer et combiner mes vêtements**.
- **Windows** = ma machine de test (je développe dessus).
- **macOS** = la version que je vais **donner à une autre personne** (je n'ai pas de Mac).
- Linux = bonus, si ça ne coûte presque rien.
- Usage personnel, pas de diffusion publique, **pas de certificat de signature payant**.

## 2. Contraintes non négociables

1. **100 % local et hors ligne.** Aucune connexion internet ni réseau local : pas de serveur, pas de compte, pas de télémétrie, pas de mise à jour automatique, pas de police ou de script chargé depuis un CDN. Bloque le réseau dans la config (CSP stricte, aucune permission HTTP dans Tauri).
2. **Pas d'installateur.** On livre **un zip par OS**. On le décompresse, on lance un script de setup, et c'est tout.
3. Le script de setup :
   - crée le raccourci (menu Démarrer sur Windows, dossier Applications ou Launchpad sur Mac, fichier `.desktop` sur Linux) ;
   - retire la « marque internet » des fichiers téléchargés (`Unblock-File` sur Windows, `xattr -dr com.apple.quarantine` sur Mac) ;
   - **ne demande jamais les droits administrateur** ;
   - n'installe **aucun service système**. Si une tâche de fond est utile (sauvegarde auto), c'est une tâche planifiée ou un agent **au niveau utilisateur**, désactivable ;
   - est fourni avec un script de **désinstallation** qui retire tout ce qu'il a créé ;
   - est **lisible et commenté ligne par ligne**.
4. **Éviter les faux positifs antivirus** : pas d'UPX ni de compression d'exécutable, pas d'obfuscation, pas de PowerShell encodé en base64, pas de téléchargement au lancement.
5. **Les données sont séparées de l'app** : un dossier `data/` (base SQLite + photos) dont l'emplacement est clair et documenté. Mettre à jour l'app ne doit jamais effacer les données.
6. **Le partage se fait uniquement par export** : l'app génère un fichier (PNG d'un look, ou zip de données), et je l'envoie moi-même avec l'app de mon choix. L'app ne communique jamais.

## 3. Choix techniques

- **Tauri 2** : interface en **TypeScript** (framework léger au choix, par ex. Svelte ou React, explique ton choix) et logique en **Rust** quand c'est nécessaire.
- **SQLite** pour les données. Les photos sont stockées en fichiers dans `data/photos/`, la base ne garde que les chemins.
- **Détourage automatique** (suppression du fond) avec un modèle **ONNX exécuté en local**, embarqué dans le zip. Choisis un modèle léger dont la **licence autorise l'usage et la redistribution gratuite**. Vérifie-la et indique-la dans la doc. Certains modèles connus sont « non commercial » : précise ce que ça implique.
- **Détection de la couleur dominante** du vêtement après détourage (simple, sans IA lourde).
- **Polices Inter et Space Grotesk embarquées** dans l'app (pas de Google Fonts, on est hors ligne). Vérifie leurs licences (OFL).
- Si un choix ci-dessus te paraît mauvais, dis-le-moi **avant** de coder, avec tes raisons.

## 4. Design (reprendre la maquette)

Palette :

| Rôle | Couleur |
|---|---|
| Fond | `#F4F2EE` |
| Cartes | `#FFFFFF` |
| Bordures | `#DDD8CF` |
| Texte | `#1C1B19` |
| Texte secondaire | `#6B675F` |
| Accent principal (vert) | `#2F5D50` |
| Bouton « Numériser » (jaune) | `#E8B04B` |
| Menu latéral | fond `#1C1B19` |

Typo : titres en Space Grotesk, texte en Inter. Coins arrondis (10 à 18 px), zones cliquables d'au moins 44 px, pas d'emoji dans l'interface (icônes SVG en trait). Thème sombre en option si c'est simple.

Mise en page : menu latéral fixe à gauche (Garde-robe, Tenues, Galerie, Planning, Statistiques, et en bas le gros bouton jaune « Numériser » + la mention « Données stockées sur ce PC »).

## 5. Fonctionnalités, écran par écran

### 5.1 Garde-robe
- Grille de cartes vêtement : photo détourée, pastille de couleur, nom, catégorie et saison.
- Filtres par catégorie : Tout, Hauts, Bas, Vestes, Chaussures, Accessoires.
- Recherche texte (nom, étiquette, couleur, saison).
- Panneau de détail à droite : grande photo, nombre de fois porté, dernière fois porté, étiquettes, boutons « Créer une tenue avec » et « Modifier la fiche ». Suppression avec confirmation.

### 5.2 Numériser un vêtement (assistant en 3 étapes)
1. **Photo** : webcam, glisser-déposer ou choix de fichier. Import en lot de plusieurs photos.
2. **Détourage** : fond retiré automatiquement et affiché sur un damier. Boutons « Reprendre » et « Retoucher le contour » (une gomme / un pinceau simple suffit).
3. **Fiche pré-remplie** : nom, catégorie, marque (optionnelle), couleur détectée avec 2 alternatives proches, saisons (choix multiple), étiquettes libres. Boutons « Enregistrer » et « Enregistrer et en ajouter un autre ».

### 5.3 Composer une tenue
- 4 emplacements (Veste, Haut, Bas, Chaussures) + accessoires optionnels, chacun avec un bouton « Changer ».
- Bouton « Surprends-moi » qui tire une combinaison au hasard, cohérente avec la saison.
- Suggestions **sans météo** (on est hors ligne) : basées sur la saison actuelle et sur les pièces pas portées depuis longtemps.
- « Planifier pour [jour] » : vue de la semaine (lundi à vendredi, extensible au week-end).
- Marquer une tenue « portée aujourd'hui », ce qui met à jour les compteurs de chaque pièce.

### 5.4 Galerie de mode (onglet séparé)
- Les **looks créés**, séparés de la garde-robe, présentés en « mise à plat » façon moodboard.
- Filtres : Tout, Favoris, Bureau, Soirée, Week-end, Sport, Idées.
- Cœur pour mettre en favori. Chaque look indique combien de fois il a été porté (ou « jamais porté »).
- Catégorie **« Idées »** pour les looks imaginés mais pas encore portés.
- Vue **Moodboards** : regrouper des looks par thème (ex. « Automne 2026 »).
- **Exporter un look en PNG** pour le partager.

### 5.5 Planning et Statistiques (version simple)
- Planning : calendrier des tenues portées et prévues.
- Statistiques : pièces les plus et les moins portées, répartition par catégorie et par couleur, pièces jamais portées depuis X mois.

### 5.6 Transverse
- **Export / import** de toute la garde-robe (zip de `data/`) pour sauvegarder ou transférer à quelqu'un.
- Sauvegarde automatique optionnelle (copie datée de `data/`, en gardant les N dernières).
- Interface entièrement en français.

## 6. Compilation et livraison

- **Windows** : je compile sur ma machine. Donne-moi les commandes exactes et la liste des outils à installer (Rust, Node, WebView2…), en expliquant à quoi sert chacun.
- **macOS** : je n'ai pas de Mac, donc mets en place **GitHub Actions** pour compiler la version Mac automatiquement. Je veux un binaire **universel** (Intel + Apple Silicon), avec une signature ad-hoc. Les versions Windows et Linux sont un bonus. Explique-moi comment créer le dépôt GitHub et récupérer le zip, pas à pas.
- Contenu de chaque zip :
  - l'app ;
  - `setup` et `uninstall` (`.ps1` sur Windows, `.command` sur Mac, `.sh` sur Linux) ;
  - `LISEZMOI.md`.
- Le **LISEZMOI** est écrit pour une personne **non technique** qui reçoit le zip sur Mac. Il explique comment installer, comment ouvrir l'app malgré l'alerte de sécurité (sur les macOS récents, il faut passer par Réglages Système > Confidentialité et sécurité > « Ouvrir quand même »), où sont les données, comment sauvegarder et comment désinstaller. Prévois aussi la section Windows (SmartScreen : « Informations complémentaires » puis « Exécuter quand même »).

## 7. Documentation pédagogique (important)

Crée un fichier **`docs/COMPRENDRE_LE_PROJET.md`** pour que **j'apprenne les bases de l'informatique à travers ce projet**. Je suis débutant : vocabulaire simple, analogies, schémas en texte ou Mermaid, et un glossaire. Il doit couvrir :

1. **Vue d'ensemble** : de quoi est faite l'app, qui parle à qui (schéma).
2. **Les langages** : à quoi servent HTML, CSS, TypeScript et Rust ici, et pourquoi on en mélange plusieurs.
3. **Tauri** : ce qu'est une WebView et pourquoi « techno web » ne veut pas dire « internet ».
4. **La base de données** : ce qu'est SQLite, une table, une requête SQL, avec le schéma réel du projet expliqué table par table.
5. **Le détourage** : ce qu'est un modèle d'IA, ONNX, l'inférence locale, et pourquoi c'est lourd.
6. **La structure des dossiers** : un arbre commenté de chaque dossier et fichier important.
7. **La compilation** : code source → exécutable, ce qu'est un compilateur et pourquoi il faut compiler par OS, ce que fait GitHub Actions (la CI).
8. **La sécurité** : signature de code, SmartScreen, Gatekeeper, « marque internet », faux positifs antivirus, et pourquoi le setup ne demande pas les droits admin.
9. **Les scripts de setup** : explication ligne par ligne.
10. **Git et GitHub** : les bases (commit, push, dépôt, release).
11. **« Comment je modifie X ? »** : 5 exercices guidés, par exemple changer une couleur, ajouter une catégorie, ajouter un champ à la fiche vêtement.
12. **Glossaire** de tous les termes techniques utilisés.

Mets ce document à jour à chaque étape. Ajoute aussi des **commentaires en français** dans le code, sur les parties importantes, sans en mettre à chaque ligne triviale.

## 8. Qualité

- Code organisé et lisible, des noms de variables clairs.
- Quelques tests sur la logique importante (base de données, compteurs, suggestions).
- Gestion propre des erreurs (webcam absente, photo illisible, disque plein…) avec des messages compréhensibles.
- Un `git commit` à chaque étape, avec un message clair.

## 9. Plan de travail (attends ma validation entre chaque étape)

1. **Préparation** : vérifie mon environnement Windows et liste ce qu'il faut installer. Crée le projet Tauri vide qui s'ouvre, et le début de `COMPRENDRE_LE_PROJET.md`.
2. **Base de données + écran Garde-robe** avec quelques données d'exemple.
3. **Numérisation** : import de photo, puis détourage, puis fiche.
4. **Composer une tenue + Planning.**
5. **Galerie de mode + export PNG.**
6. **Statistiques + export/import + sauvegarde auto.**
7. **Packaging Windows** : zip, setup, uninstall, LISEZMOI. Je teste sur ma machine.
8. **GitHub Actions + version macOS** : zip Mac et instructions pour la personne qui la reçoit.
9. **Relecture finale** de la doc pédagogique et du LISEZMOI.

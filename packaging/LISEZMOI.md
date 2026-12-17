# Penderie : mode d'emploi

Penderie sert à photographier tes vêtements, à les ranger dans une
garde-robe et à composer des tenues.

Tout se passe sur ton ordinateur : pas de compte à créer, pas d'internet,
pas de publicité. Tes photos et tes tenues ne quittent jamais ton
ordinateur, sauf si tu les envoies toi-même (voir « Partager un look »).

Sommaire :

- Sur un Mac : installer, ouvrir, mettre à jour, désinstaller
- Sur un PC Windows : installer, ouvrir, mettre à jour, désinstaller
- Tes données : où elles sont, comment les sauvegarder
- Si quelque chose ne marche pas


## Sur un Mac

Il faut macOS 11 (Big Sur) ou plus récent, avec ses dernières mises à
jour. Penderie fonctionne sur les Mac à puce Apple (M1, M2…) comme sur les
Mac à processeur Intel.

### Installer Penderie

1. Double-clique sur le fichier zip (Penderie-…-macos.zip). Un dossier du
   même nom apparaît à côté, en général dans Téléchargements. (Si Safari
   l'a déjà ouvert tout seul, le dossier est déjà là.)
2. Ouvre ce dossier et double-clique sur **Installer Penderie** (et pas
   sur Penderie elle-même).
3. La première fois, le Mac refuse de l'ouvrir. Il affiche par exemple
   « Apple n'a pas pu confirmer que « Installer Penderie.command » ne
   contenait pas de logiciel malveillant », ou « … provient d'un
   développeur non identifié ». C'est normal (voir juste en dessous) :
   clique sur **Terminé** (ou **OK**, ou **Annuler**), mais pas sur
   « Placer dans la corbeille ».
4. Ouvre les **Réglages Système** (menu Pomme, tout en haut à gauche de
   l'écran), puis **Confidentialité et sécurité**. Descends jusqu'à la
   partie « Sécurité » : une ligne dit que « Installer Penderie » a été
   bloqué. Clique sur **Ouvrir quand même**. Si le Mac le demande, tape le
   mot de passe de ta session (ou utilise Touch ID), puis confirme avec
   **Ouvrir quand même** (ou **Ouvrir**).
5. Une fenêtre « Terminal » s'ouvre. Si le Mac demande que « Terminal »
   accède aux fichiers de ton dossier Téléchargements, clique sur
   **Autoriser**.
6. Le Terminal installe Penderie en quelques secondes. À la fin, il
   propose de l'ouvrir : appuie sur la touche Entrée. Tu peux ensuite
   fermer la fenêtre du Terminal.
7. C'est fini. Le zip ne sert plus : tu peux le mettre à la corbeille.
   Garde le dossier extrait si tu veux un jour te servir de « Desinstaller
   Penderie » (ce n'est pas obligatoire : voir « Désinstaller Penderie »).

Le bouton « Ouvrir quand même » ne reste affiché qu'une heure environ
après le refus. Si tu ne le trouves pas, double-clique à nouveau sur
Installer Penderie, puis retourne dans les Réglages.

Sur macOS 11 ou 12, ce bouton se trouve dans Préférences Système,
Sécurité et confidentialité, onglet Général.

Le programme d'installation, lui, ne demande jamais de mot de passe :
Penderie s'installe sans droits d'administrateur.

### Pourquoi le Mac bloque l'installation

Le Mac se méfie des programmes téléchargés qu'Apple n'a pas vérifiés.
Pour qu'Apple les vérifie, leur auteur doit payer un abonnement de
développeur (environ 100 euros par an). Penderie est un projet personnel,
sans abonnement. Le message ne veut pas dire que Penderie est dangereuse,
seulement qu'Apple ne la connaît pas.

Règle de prudence : ne clique sur « Ouvrir quand même » que pour un zip
reçu d'une personne de confiance.

Le programme d'installation retire ensuite la « marque internet » des
fichiers : le Mac ne bloque plus Penderie quand tu l'ouvres.

### Ouvrir Penderie

Penderie est dans le dossier **Applications** et dans le **Launchpad**
(remplacé par **Apps** depuis macOS 26).
Tu peux aussi la chercher avec Spotlight (la loupe tout en haut à droite
de l'écran) : tape « Penderie ».

(Si ta session Mac n'est pas administratrice, Penderie s'installe dans le
dossier Applications de ton dossier personnel. Le Terminal te l'indique à
la fin de l'installation.)

Astuce : pour garder Penderie dans le Dock, ouvre-la, fais un clic droit
(ou Ctrl-clic) sur son icône dans le Dock, puis Options, « Garder dans le
Dock ».

La première fois que tu utilises la webcam, le Mac demande si Penderie
peut utiliser la caméra : clique sur **Autoriser**.

### Mettre à jour Penderie

Quand tu reçois une nouvelle version, fais comme la première fois :
ouvre le nouveau zip, double-clique sur **Installer Penderie**, puis
passe par « Ouvrir quand même ». L'ancienne version est remplacée. Tes
vêtements, tes tenues et tes sauvegardes ne bougent pas. Le Mac peut
redemander l'accès à la caméra.

Penderie ne se met jamais à jour toute seule (elle n'utilise pas internet).

### Désinstaller Penderie

Au choix :

- ouvre le dossier Applications et glisse **Penderie** dans la Corbeille ;
- ou double-clique sur **Desinstaller Penderie**, dans le dossier extrait
  du zip. Il retire aussi les fichiers temporaires de Penderie et son
  autorisation d'utiliser la caméra. Le Terminal demande de confirmer :
  tape O, puis Entrée. (Si tu n'as plus ce dossier, rouvre le zip : la
  première fois, le Mac bloque Desinstaller Penderie comme il avait bloqué
  Installer Penderie ; fais comme pour l'installation, points 3 et 4.)

Dans les deux cas, tes données et tes sauvegardes sont **gardées** : si
tu réinstalles Penderie, tu retrouves tout. Pour les effacer elles aussi,
mets toi-même à la corbeille le dossier indiqué dans « Où sont tes
données » (ci-dessous).


## Sur un PC Windows

Il faut Windows 10 ou Windows 11.

### Installer Penderie

1. Fais un clic droit sur le fichier zip (Penderie-…-windows-x64.zip), puis
   choisis « Extraire tout… », puis « Extraire ». Un dossier s'ouvre.
   Important : extrais toujours le zip d'abord. Ne lance rien directement
   depuis l'intérieur du zip.
2. Dans ce dossier, double-clique sur **Installer Penderie** (et pas sur
   Penderie elle-même).
3. Windows affiche peut-être une alerte bleue « Windows a protégé votre
   ordinateur ». Clique sur **Informations complémentaires**, puis sur
   **Exécuter quand même**. S'il demande « Voulez-vous exécuter ce
   fichier ? », clique sur **Exécuter**. (Pourquoi cette alerte ? Voir
   juste en dessous.)
4. Une fenêtre noire s'ouvre et installe Penderie en quelques secondes.
   À la fin, elle propose d'ouvrir Penderie : appuie sur la touche Entrée.
5. C'est fini. Le zip et le dossier extrait ne servent plus : tu peux les
   supprimer.

L'installation ne demande pas de mot de passe administrateur : Penderie
s'installe seulement pour ton compte Windows.

### Pourquoi Windows affiche une alerte

Windows se méfie des programmes téléchargés dont l'auteur n'a pas payé de
« certificat de signature » (plusieurs centaines d'euros par an).
Penderie est un projet personnel, sans certificat. L'alerte ne veut pas
dire que Penderie est dangereuse, seulement que Windows ne connaît pas son
auteur.

Règle de prudence : ne clique sur « Exécuter quand même » que pour un zip
reçu d'une personne de confiance.

Le programme d'installation retire ensuite la « marque internet » des
fichiers : l'alerte ne revient pas quand tu ouvres Penderie.

### Ouvrir Penderie

Double-clique sur l'icône **Penderie** du Bureau, ou tape « Penderie » dans
le menu Démarrer.

Astuce : pour l'avoir toujours sous la main, fais un clic droit sur Penderie
dans le menu Démarrer, puis « Épingler à la barre des tâches ».

### Mettre à jour Penderie

Quand tu reçois une nouvelle version, fais comme la première fois : extrais
le nouveau zip, puis double-clique sur **Installer Penderie**. L'ancienne
version est remplacée. Tes vêtements, tes tenues et tes sauvegardes ne
bougent pas.

Penderie ne se met jamais à jour toute seule (elle n'utilise pas internet).

### Désinstaller Penderie

Au choix :

- ouvre les Paramètres de Windows, puis Applications (Windows 11 :
  « Applications installées » ; Windows 10 : « Applications et
  fonctionnalités »), trouve **Penderie** et choisis **Désinstaller** ;
- ou double-clique sur **Desinstaller Penderie**, dans le dossier du zip.

Une fenêtre noire demande de confirmer : tape O, puis Entrée.

La désinstallation retire le programme et ses raccourcis, mais elle
**garde tes données et tes sauvegardes** : si tu réinstalles Penderie, tu
retrouves tout. Pour les effacer elles aussi, supprime toi-même le dossier
indiqué dans « Où sont tes données » (ci-dessous).

Si tu avais épinglé Penderie à la barre des tâches, retire l'icône : clic
droit dessus, puis « Détacher de la barre des tâches ».


## Tes données

### Où sont tes données

Tout ce que tu ranges dans Penderie (vêtements, photos, tenues, planning,
galerie, réglages) est dans un seul dossier :

- sur un Mac : dans ton dossier personnel, Bibliothèque, Application
  Support, Penderie (le dossier Bibliothèque est caché) ;
- sous Windows : C:\Users\(ton nom)\AppData\Local\Penderie

Pour l'ouvrir, le plus simple : dans Penderie, clique sur « Données
stockées sur ce Mac » (« sur ce PC » sous Windows), en bas du menu, puis
sur « Ouvrir le dossier des données ». Autre façon :

- sur un Mac : dans le Finder, menu Aller, « Aller au dossier… », tape
  ~/Library/Application Support/Penderie puis appuie sur Entrée ;
- sous Windows : appuie sur les touches Windows et R en même temps, tape
  %LOCALAPPDATA%\Penderie puis appuie sur Entrée.

Dans ce dossier :

- **data** contient ta garde-robe : le fichier penderie.db (la base de
  données) et le dossier photos ;
- **sauvegardes** contient les sauvegardes (des fichiers zip).

Ne modifie rien dans ces dossiers pendant que Penderie est ouverte.

Le programme, lui, est installé ailleurs (dans Applications sur un Mac ;
dans C:\Users\(ton nom)\AppData\Local\Programs\Penderie sous Windows) :
installer, mettre à jour ou désinstaller Penderie ne touche jamais à tes
données.

### Les sauvegardes automatiques

Une fois par jour, quelques secondes après l'ouverture, Penderie fait une
copie de toutes tes données dans le dossier « sauvegardes ». Elle garde
les 5 dernières. Tout se règle dans l'écran « Tes données » (« Données
stockées sur ce Mac » ou « sur ce PC », en bas du menu) : combien en
garder (3, 5, 10 ou 20), ou arrêter les sauvegardes automatiques. Le même
écran permet de « Sauvegarder maintenant » et de revenir à une sauvegarde
avec « Restaurer ».

### Sauvegarder sur une clé USB (conseillé)

Les sauvegardes automatiques restent sur le même ordinateur : si
l'ordinateur tombe en panne, elles disparaissent avec lui. De temps en
temps, fais donc une copie ailleurs :

1. Dans Penderie, ouvre « Tes données » (en bas du menu).
2. Clique sur « Exporter mes données… » et enregistre le fichier zip.
3. Copie ce fichier sur une clé USB ou un disque externe, puis débranche-le.

Sur un Mac, si Time Machine est activée, elle sauvegarde aussi le dossier
de tes données.

Pour récupérer tes données (sur cet ordinateur ou sur un autre, Mac ou
PC) : installe Penderie, ouvre « Tes données », puis « Importer un fichier
zip… » et choisis ce fichier. Attention : l'import **remplace** les
données présentes (elles sont d'abord mises de côté dans une sauvegarde
« Avant un import »).

### Partager un look

Dans la Galerie, ouvre un look puis clique sur « Exporter en image » :
Penderie crée une image PNG. Envoie-la avec l'application de ton choix
(courriel, messagerie…). Penderie n'envoie jamais rien elle-même.


## Si quelque chose ne marche pas

### Sur un Mac

**Aucun bouton « Ouvrir quand même » dans les Réglages.** Il ne reste
affiché qu'une heure environ. Double-clique à nouveau sur Installer
Penderie, puis retourne tout de suite dans Réglages Système,
Confidentialité et sécurité.

**Le Mac dit que tu ne disposes pas des autorisations d'accès appropriées
pour ouvrir « Installer Penderie ».** Le zip a sans doute été recompressé
en route (par exemple sur un PC Windows) et a perdu un réglage. Demande le
zip d'origine, sans l'ouvrir ni le recompresser avant de l'envoyer.

**Le Terminal affiche « Operation not permitted ».** Le Mac a refusé au
Terminal l'accès au dossier Téléchargements. Ouvre Réglages Système,
Confidentialité et sécurité, Fichiers et dossiers, puis Terminal, et
active « Dossier Téléchargements ». Recommence ensuite l'installation.

**« Penderie est ouverte. Quitte-la… »** pendant une installation ou une
désinstallation : quitte Penderie (menu Penderie, « Quitter Penderie »),
puis appuie sur Entrée dans le Terminal.

**« Terminal a été empêché de modifier des apps »** pendant une mise à
jour : mets d'abord l'ancienne Penderie à la corbeille (dossier
Applications), puis relance Installer Penderie. Tes données ne craignent
rien.

**« Penderie n'a pas pu être retirée »** pendant une désinstallation : mets
Penderie à la corbeille toi-même (dossier Applications). Si le Mac demande
un mot de passe d'administrateur, c'est qu'une autre session l'avait
installée.

**Penderie n'a pas le droit d'utiliser la caméra.** Ouvre Réglages
Système, Confidentialité et sécurité, Caméra, et active Penderie.

### Sous Windows

**La fenêtre noire dit « Le fichier setup.ps1 manque dans ce dossier »,
ou se ferme aussitôt.** Tu as sans doute lancé « Installer Penderie »
depuis l'intérieur du zip. Extrais d'abord le zip (clic droit, « Extraire
tout… »), puis recommence depuis le dossier extrait.

**« Penderie est ouverte. Ferme sa fenêtre… »** pendant une installation
ou une désinstallation : ferme Penderie, puis appuie sur Entrée dans la
fenêtre noire.

**L'antivirus bloque ou supprime Penderie.exe.** C'est probablement une
fausse alerte (un « faux positif ») : les antivirus se méfient des
programmes récents et sans certificat. Si le zip vient d'une personne de
confiance, récupère le fichier : Sécurité Windows, « Protection contre les
virus et menaces », « Historique de protection », choisis l'alerte, puis
« Restaurer » ou « Autoriser ». Relance ensuite l'installation.

**Windows 11 affiche « Le Contrôle intelligent des applications a bloqué
une application ».** Cette protection bloque les programmes sans
certificat, sans bouton pour passer outre. La seule solution est de la
désactiver (Sécurité Windows, « Contrôle des applications et du
navigateur », « Paramètres du Contrôle intelligent des applications »).
Attention : selon la version de Windows 11, elle ne peut parfois plus être
réactivée ensuite. C'est à toi de décider si tu le veux.

**La fenêtre de Penderie reste blanche, ou ne s'ouvre pas.** Penderie
utilise « Microsoft Edge WebView2 Runtime », un composant de Windows
présent sur presque tous les Windows 10 et 11. S'il manque, le programme
d'installation l'a signalé (en jaune). Installe-le depuis le site de
Microsoft (cherche « WebView2 Runtime » dans ton navigateur), puis rouvre
Penderie.

**La fenêtre noire dit « PowerShell n'a pas pu lancer… ».** Lis le message
juste au-dessus. Sur un ordinateur d'entreprise ou d'école, les scripts
sont parfois interdits par l'administrateur : installe Penderie sur un
ordinateur personnel.

### Sur les deux

**Penderie affiche une erreur à l'ouverture.** Si tes données sont
abîmées, l'écran propose de repartir d'une sauvegarde (« Restaurer ») ou
d'un fichier exporté (« Importer un fichier zip… »). Tes données ne sont
jamais effacées sans que tu le demandes.


## Licences

Penderie est construite avec des bibliothèques libres écrites par d'autres
personnes, ainsi que les polices Inter et Space Grotesk et le modèle de
détourage u2netp. Leurs licences sont dans le dossier « licences ».

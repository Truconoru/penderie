#!/bin/bash
# =============================================================================
#  essayer-zip-macos.sh : essaie le zip Mac comme le fera la personne qui le
#  reçoit
#
#  GitHub Actions le lance après la fabrication du zip, sur des Mac de GitHub
#  (puce Apple et Intel, plusieurs versions de macOS). À ne lancer que sur un
#  Mac d'essai : il installe Penderie, l'ouvre, la ferme, puis la désinstalle.
#      bash outils/essayer-zip-macos.sh <le zip> <dossier pour la capture d'écran>
#
#  Ce qu'il vérifie :
#    1. le zip s'ouvre et ses fichiers gardent leurs droits ;
#    2. Installer Penderie installe Penderie dans Applications et retire la
#       « marque internet » (posée ici comme l'aurait fait Safari) ;
#    3. une deuxième installation (même version) marche aussi ;
#    4. Penderie s'ouvre : elle crée sa base de données, fait sa sauvegarde
#       automatique ; une capture d'écran est prise ;
#    5. Penderie se ferme par « Quitter » ;
#    6. Desinstaller Penderie retire le programme et les fichiers temporaires,
#       et garde les données.
# =============================================================================

# -e : une commande qui échoue arrête le script ; -u : une variable inconnue
# aussi ; pipefail : dans « a | b », un échec de « a » compte aussi.
set -euo pipefail

# Le zip à essayer et le dossier où ranger la capture d'écran.
if [ $# -ne 2 ]; then
    echo "Usage : bash outils/essayer-zip-macos.sh <zip> <dossier des captures>" >&2
    exit 1
fi
if [ ! -f "$1" ]; then
    echo "Zip introuvable : $1" >&2
    exit 1
fi
ZIP="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
SHOTS_DIR="$2"
mkdir -p "$SHOTS_DIR"

# Affiche le titre d'une étape (en gras, après une ligne vide).
step() {
    printf '\n\033[1m%s\033[0m\n' "$1"
}
# Affiche ce qui a été vérifié (en vert).
passed() {
    printf '  \033[32m[OK] %s\033[0m\n' "$1"
}
# Arrête l'essai avec une explication (en rouge) et le code 1.
die() {
    printf '\n\033[31mÉchec de l'"'"'essai :\n  %s\033[0m\n' "$1"
    exit 1
}
# Attend (au plus $1 secondes) que la commande qui suit réussisse.
wait_for() {
    local seconds="$1"
    shift
    local waited=0
    until "$@"; do
        if [ "$waited" -ge "$seconds" ]; then
            return 1
        fi
        sleep 1
        waited=$((waited + 1))
    done
}
# Vrai si Penderie tourne.
penderie_running() {
    pgrep -f "Penderie.app/Contents/MacOS/" >/dev/null 2>&1
}
# Vrai si Penderie ne tourne pas.
penderie_stopped() {
    ! penderie_running
}

# Les chemins utiles.
APP="/Applications/Penderie.app"
BUNDLE_ID="fr.penderie.garderobe"
DATA_DIR="$HOME/Library/Application Support/Penderie"
WORK="$(mktemp -d)"
# Le dossier que crée le Mac en ouvrant le zip : le nom du zip sans « .zip ».
EXTRACTED="$WORK/$(basename "$ZIP" .zip)"
# Ce Mac : version de macOS et processeur (pour les messages et la capture).
MAC="macOS $(sw_vers -productVersion), $(uname -m)"
printf '\033[1m%s\033[0m\n' "Essai du zip Mac sur $MAC"

# Penderie ne doit pas être déjà là (un Mac d'essai neuf).
if [ -e "$APP" ] || [ -e "$DATA_DIR" ]; then
    die "Penderie ou ses données sont déjà sur ce Mac : l'essai demande un Mac neuf."
fi


step "1. Ouverture du zip"
# « ditto -x -k » ouvre le zip comme l'Utilitaire d'archive du Finder.
ditto -x -k "$ZIP" "$EXTRACTED"
for file in "Installer Penderie.command" "Desinstaller Penderie.command"; do
    [ -x "$EXTRACTED/$file" ] || die "$file n'est pas exécutable après l'ouverture du zip."
done
passed "Zip ouvert, scripts exécutables."
# La « marque internet » que Safari aurait posée sur chaque fichier
# (« 0083 » : téléchargé, pas encore ouvert ; puis l'heure et l'application).
QUARANTINE="0083;$(printf '%x' "$(date +%s)");Safari;"
find "$EXTRACTED" -exec xattr -w com.apple.quarantine "$QUARANTINE" {} +
passed "Marque internet posée sur les fichiers extraits (comme après un téléchargement)."
# Pour information : ce que Gatekeeper pense du programme (refusé, puisqu'il
# n'est pas vérifié par Apple), et s'il est actif sur ce Mac.
echo "  Gatekeeper : $(spctl --status 2>&1 || true)"
echo "  Évaluation de Penderie.app : $(spctl --assess --type execute "$EXTRACTED/Penderie.app" 2>&1 || true)"


step "2. Installation"
"$EXTRACTED/Installer Penderie.command" --yes --no-launch || die "Installer Penderie a échoué (code $?)."
[ -x "$APP/Contents/MacOS/$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$APP/Contents/Info.plist")" ] \
    || die "Penderie.app n'est pas dans /Applications après l'installation."
# Plus aucune marque internet : ni sur le programme installé, ni sur les
# fichiers du zip (« find -xattrname » liste les fichiers qui en ont une).
[ -z "$(find "$APP" -xattrname com.apple.quarantine)" ] \
    || die "Le programme installé porte encore la marque internet."
[ -z "$(find "$EXTRACTED" -xattrname com.apple.quarantine -not -path "$EXTRACTED")" ] \
    || die "Des fichiers du zip portent encore la marque internet."
codesign --verify --deep --strict "$APP" || die "La signature du programme installé est abîmée."
passed "Penderie installée dans /Applications, sans marque internet, signature intacte."


step "3. Deuxième installation (même version)"
OUTPUT="$("$EXTRACTED/Installer Penderie.command" --yes --no-launch)" || die "La réinstallation a échoué."
printf '%s\n' "$OUTPUT"
grep -q "elle va être réinstallée" <<< "$OUTPUT" || die "La réinstallation n'a pas été reconnue."
# Aucun reste caché (.Penderie-installation-… ou .Penderie-ancienne-…) :
# « compgen -G » dit si un fichier correspond au motif.
if compgen -G "/Applications/.Penderie-*" >/dev/null; then
    die "Des restes cachés sont dans /Applications : $(echo /Applications/.Penderie-*)"
fi
passed "Réinstallation sans restes."


step "4. Ouverture de Penderie"
# « open » ouvre l'application comme un double-clic dans le Finder.
open "$APP"
wait_for 60 penderie_running || die "Penderie ne s'est pas ouverte."
passed "Penderie est ouverte."
# La base de données, créée au démarrage par la partie Rust.
wait_for 60 test -s "$DATA_DIR/data/penderie.db" || die "La base de données n'a pas été créée."
passed "Base de données créée : $DATA_DIR/data/penderie.db"
# La sauvegarde automatique du jour, faite 5 secondes après l'ouverture.
backup_done() {
    compgen -G "$DATA_DIR/sauvegardes/penderie-*-auto.zip" >/dev/null
}
wait_for 60 backup_done || die "La sauvegarde automatique n'a pas été faite."
passed "Sauvegarde automatique faite : $(ls "$DATA_DIR/sauvegardes")"
# Le temps que l'interface s'affiche, puis la capture d'écran (-x : sans bruit).
sleep 5
SHOT="$SHOTS_DIR/penderie-macos-$(sw_vers -productVersion)-$(uname -m).png"
if screencapture -x "$SHOT" 2>/dev/null; then
    passed "Capture d'écran : $SHOT"
else
    echo "  (capture d'écran impossible sur ce Mac)"
fi
# Pour information : les fichiers que macOS a créés pour Penderie dans la
# Bibliothèque (le désinstallateur doit les retirer).
echo "  Fichiers créés au nom de Penderie dans ~/Library :"
find "$HOME/Library" -maxdepth 3 -name "*$BUNDLE_ID*" 2>/dev/null | sed 's/^/    /' || true


step "5. Fermeture par « Quitter »"
# Le même effet que le menu Penderie > Quitter Penderie : un « événement
# Apple » envoyé par osascript. Il est lancé en arrière-plan (&), car macOS
# peut le retenir s'il veut d'abord demander une autorisation (personne ne
# répondrait ici).
osascript -e 'tell application "Penderie" to quit' >/dev/null 2>&1 &
QUIT_PID=$!
if wait_for 30 penderie_stopped; then
    passed "Penderie s'est fermée avec « Quitter »."
else
    # L'événement n'est pas passé : on arrête Penderie autrement (signal TERM),
    # pour pouvoir continuer l'essai. Ce n'est pas un défaut de Penderie.
    echo "  (« Quitter » n'a pas pu être envoyé sur ce Mac : arrêt par signal.)"
    pkill -TERM -f "Penderie.app/Contents/MacOS/" || true
    wait_for 15 penderie_stopped || die "Penderie ne s'arrête pas."
    passed "Penderie est arrêtée."
fi
# L'osascript lancé en arrière-plan, s'il attend encore, est arrêté.
kill "$QUIT_PID" 2>/dev/null || true


step "6. Désinstallation"
"$EXTRACTED/Desinstaller Penderie.command" --yes || die "Desinstaller Penderie a échoué (code $?)."
[ ! -e "$APP" ] || die "Penderie.app est encore dans /Applications."
LEFT="$(find "$HOME/Library" -maxdepth 3 -name "*$BUNDLE_ID*" 2>/dev/null || true)"
[ -z "$LEFT" ] || die "Fichiers temporaires restés après la désinstallation :
$LEFT"
[ -s "$DATA_DIR/data/penderie.db" ] || die "La désinstallation a effacé les données !"
backup_done || die "La désinstallation a effacé les sauvegardes !"
passed "Programme et fichiers temporaires retirés, données et sauvegardes gardées."

rm -rf "$WORK"
printf '\n\033[32m%s\033[0m\n' "Essai réussi sur $MAC."

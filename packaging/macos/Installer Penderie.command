#!/bin/bash
# =============================================================================
#  Installer Penderie.command : installe Penderie sur ce Mac
#
#  Un double-clic sur ce fichier, dans le Finder, l'ouvre avec l'application
#  Terminal, qui exécute les commandes ci-dessous les unes après les autres.
#  (Un fichier « .command » est un script : une liste de commandes écrites en
#  « bash », le langage des commandes du Terminal.)
#
#  Ce que fait ce script, dans l'ordre :
#    1. vérifie que tout est prêt : macOS 11 ou plus récent, Penderie.app
#       présent à côté du script et en bon état ;
#    2. retire la « marque internet » des fichiers du zip ;
#    3. copie Penderie.app dans le dossier Applications (ou dans le dossier
#       Applications de ton dossier personnel, si ta session n'a pas le droit
#       d'écrire dans le premier), en remplaçant une ancienne version ;
#    4. propose d'ouvrir Penderie.
#
#  Ce qu'il ne fait jamais : demander un mot de passe (pas de « sudo »),
#  installer un service ou une tâche de fond, lancer Penderie au démarrage du
#  Mac, utiliser internet, toucher à tes données (dossier
#  ~/Library/Application Support/Penderie).
#
#  Écrit pour la version de bash fournie avec macOS (la 3.2) : pas de
#  commande récente.
# =============================================================================

# Deux options, utiles seulement pour les essais automatiques :
#   --yes       : répondre « oui » à toutes les questions, sans jamais attendre ;
#   --no-launch : ne pas proposer d'ouvrir Penderie à la fin.
ASSUME_YES=0
LAUNCH_AT_END=1
# On regarde chaque option donnée au script.
for option in "$@"; do
    case "$option" in
        # --yes : le mode sans questions.
        --yes) ASSUME_YES=1 ;;
        # --no-launch : pas d'ouverture à la fin.
        --no-launch) LAUNCH_AT_END=0 ;;
    esac
done

# Une variable inconnue (faute de frappe) arrête le script au lieu de valoir
# « rien » en silence.
set -u

# Le nom du programme : sur Mac, une application est un dossier « .app ».
APP_NAME="Penderie.app"
# L'identifiant de Penderie, écrit dans son fichier Info.plist : il permet de
# vérifier qu'un « Penderie.app » trouvé sur le Mac est bien le nôtre.
BUNDLE_ID="fr.penderie.garderobe"
# La plus ancienne version de macOS acceptée : macOS 11 (Big Sur).
MIN_MACOS_MAJOR=11
# Le dossier de tes données (cité dans les messages ; ce script n'y touche pas).
DATA_DIR="$HOME/Library/Application Support/Penderie"
# L'outil de macOS qui présente une application au Launchpad (appelé « Apps »
# depuis macOS 26) et à Spotlight.
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"


# -----------------------------------------------------------------------------
#  Petites fonctions utilisées plus bas
# -----------------------------------------------------------------------------
# Les suites de caractères « \033[…m » changent l'aspect du texte dans le
# Terminal : 1 = gras, 31 = rouge, 32 = vert, 33 = jaune, 0 = normal.

# Affiche le titre d'une étape, en gras, après une ligne vide.
step() {
    printf '\n\033[1m%s\033[0m\n' "$1"
}

# Affiche une information, décalée de deux espaces sous le titre de l'étape.
info() {
    printf '  %s\n' "$1"
}

# Affiche ce qui vient d'être fait, en vert, précédé de « [OK] ».
done_msg() {
    printf '  \033[32m[OK] %s\033[0m\n' "$1"
}

# Affiche un avertissement, en jaune, précédé de « [!] ».
caution() {
    printf '  \033[33m[!] %s\033[0m\n' "$1"
}

# Attend la touche Entrée avant de finir, pour laisser le temps de lire.
pause_before_exit() {
    # En mode essai (--yes), on n'attend jamais.
    if [ "$ASSUME_YES" -eq 0 ]; then
        # Le message, sans retour à la ligne…
        printf '\n  %s' "Appuie sur Entrée, puis ferme cette fenêtre."
        # … puis on attend Entrée (la réponse n'est pas utilisée).
        read -r _
    fi
}

# Arrête l'installation : explique le problème ($1, en rouge), puis ce qu'il
# faut faire ($2), et sort avec le code 2 (« problème expliqué »).
fail() {
    # Le problème, en rouge.
    printf '\n  \033[31m%s\033[0m\n' "$1"
    # Ce qu'il faut faire, s'il a été donné.
    if [ $# -ge 2 ]; then
        printf '  %s\n' "$2"
    fi
    # Le bilan.
    printf '\n  %s\n' "L'installation est arrêtée."
    # On laisse le temps de lire.
    pause_before_exit
    # Code de sortie 2 : un problème expliqué ci-dessus.
    exit 2
}

# Pose une question à laquelle on répond par oui ou par non.
# $1 = la question ; $2 = la réponse donnée par la touche Entrée seule (o ou n).
# Renvoie 0 pour « oui » et 1 pour « non » (c'est la règle des scripts).
ask_yes_no() {
    # En mode essai (--yes), la réponse est toujours oui.
    if [ "$ASSUME_YES" -eq 1 ]; then
        return 0
    fi
    # Comment répondre : la majuscule montre la réponse par défaut.
    local hint="[o/N]"
    if [ "$2" = "o" ]; then
        hint="[O/n]"
    fi
    # La réponse tapée.
    local answer
    # On repose la question tant que la réponse n'est pas comprise.
    while true; do
        # La question, suivie de l'indication.
        printf '  %s %s ' "$1" "$hint"
        # On lit la réponse (Entrée termine la ligne).
        read -r answer
        case "$answer" in
            # Entrée seule : la réponse par défaut.
            "") [ "$2" = "o" ]; return $? ;;
            # o, oui, y, yes (en majuscules ou non) : oui.
            [oOyY]*) return 0 ;;
            # n, non, no : non.
            [nN]*) return 1 ;;
        esac
        # Autre chose : on explique, puis on repose la question.
        info "Réponds par o (oui) ou par n (non)."
    done
}

# Lit une information du fichier Info.plist d'une application.
# $1 = le dossier .app ; $2 = le nom de l'information (ex. CFBundleIdentifier).
plist_value() {
    # « defaults read » lit un fichier .plist (donné sans son extension).
    # Les erreurs (fichier absent…) sont cachées : on obtient alors du vide.
    defaults read "$1/Contents/Info" "$2" 2>/dev/null
}

# Vrai (code 0) si la version $1 est plus ancienne que la version $2.
# Exemple : 0.7.0 est plus ancienne que 0.8.0, et 0.9.0 que 0.10.0.
version_is_older() {
    # On découpe les versions aux points (IFS=.) : « 0.10.2 » devient la
    # liste (0 10 2) ; « read -a » range les morceaux dans une liste.
    local -a first second
    IFS=. read -r -a first <<< "$1"
    IFS=. read -r -a second <<< "$2"
    # Le morceau comparé (0, puis 1, puis 2).
    local index
    for index in 0 1 2; do
        # Le morceau de chaque version (0 s'il manque)…
        local a="${first[index]:-0}" b="${second[index]:-0}"
        # … réduit à ses chiffres de tête (« 3-beta » devient 3).
        a="${a%%[!0-9]*}"
        b="${b%%[!0-9]*}"
        # Le premier morceau différent décide.
        if [ "${a:-0}" -lt "${b:-0}" ]; then
            return 0
        fi
        if [ "${a:-0}" -gt "${b:-0}" ]; then
            return 1
        fi
    done
    # Versions identiques : pas plus ancienne.
    return 1
}

# Vrai si Penderie est ouverte : on cherche son programme parmi ceux qui
# tournent sur le Mac (pgrep -f regarde la ligne de commande complète).
penderie_is_running() {
    pgrep -f "$APP_NAME/Contents/MacOS/" >/dev/null 2>&1
}

# Attend que Penderie soit fermée : on ne remplace pas un programme ouvert.
wait_until_closed() {
    # Tant que Penderie tourne…
    while penderie_is_running; do
        # … en mode essai, personne ne peut la fermer : on s'arrête.
        if [ "$ASSUME_YES" -eq 1 ]; then
            fail "Penderie est ouverte." "Quitte Penderie, puis relance l'installation."
        fi
        # … sinon, on demande de la quitter, puis on vérifie à nouveau.
        caution "Penderie est ouverte. Quitte-la (menu Penderie, « Quitter Penderie »),"
        printf '  %s' "puis appuie sur Entrée ici."
        # Si le clavier ne répond pas (cas imprévu), on s'arrête au lieu
        # d'attendre sans fin.
        if ! read -r _; then
            fail "Penderie est ouverte." "Quitte Penderie, puis relance l'installation."
        fi
    done
}


# -----------------------------------------------------------------------------
#  L'installation
# -----------------------------------------------------------------------------

# Le titre.
printf '\033[1m%s\033[0m\n' "Installation de Penderie"

# Le dossier où se trouve ce script : le dossier extrait du zip. « dirname »
# donne le dossier du chemin du script ($0) ; « cd » puis « pwd » l'écrivent
# en entier.
SOURCE_DIR="$(cd "$(dirname "$0")" && pwd)"
# Le programme à installer, à côté du script.
SOURCE_APP="$SOURCE_DIR/$APP_NAME"


# --- 1. Vérifications --------------------------------------------------------
step "1. Vérifications"

# Jamais avec les droits d'administrateur : le compte « root » a le numéro 0.
if [ "$(id -u)" -eq 0 ]; then
    fail "Ce script ne doit pas être lancé avec « sudo »." \
        "Ferme cette fenêtre, puis double-clique simplement sur Installer Penderie."
fi

# La version de macOS, par exemple « 14.5 » ; on garde le premier nombre (14).
MACOS_VERSION="$(sw_vers -productVersion 2>/dev/null)"
MACOS_MAJOR="${MACOS_VERSION%%.*}"
case "$MACOS_MAJOR" in
    # Pas un nombre (cas imprévu) : on prévient, sans bloquer.
    "" | *[!0-9]*)
        caution "La version de macOS n'a pas pu être lue : on continue quand même." ;;
    # Un nombre : on le compare au minimum.
    *)
        if [ "$MACOS_MAJOR" -lt "$MIN_MACOS_MAJOR" ]; then
            fail "Penderie demande macOS 11 (Big Sur) ou plus récent ; ce Mac a macOS $MACOS_VERSION." \
                "Si ton Mac le permet, mets macOS à jour (menu Pomme, « Mise à jour de logiciels »)."
        fi
        done_msg "macOS $MACOS_VERSION." ;;
esac

# Penderie.app doit être à côté du script (le zip a-t-il bien été ouvert ?).
if [ ! -d "$SOURCE_APP" ]; then
    fail "Le programme Penderie.app manque à côté de ce script." \
        "Ouvre le zip complet (double-clic dessus), puis relance Installer Penderie depuis le dossier obtenu."
fi

# Et ce doit être Penderie : on lit son identifiant.
if [ "$(plist_value "$SOURCE_APP" CFBundleIdentifier)" != "$BUNDLE_ID" ]; then
    fail "Le dossier Penderie.app à côté de ce script n'est pas Penderie, ou il est abîmé." \
        "Demande le zip d'origine, puis recommence."
fi

# Le nom du programme à l'intérieur du .app (dans Contents/MacOS).
EXECUTABLE="$(plist_value "$SOURCE_APP" CFBundleExecutable)"
# Il doit pouvoir être lancé (« -x ») : un zip recompressé en route, par
# exemple sous Windows, perd cette autorisation, et Penderie ne s'ouvrirait pas.
if [ -z "$EXECUTABLE" ] || [ ! -x "$SOURCE_APP/Contents/MacOS/$EXECUTABLE" ]; then
    fail "Le programme Penderie.app est abîmé : il ne pourrait pas s'ouvrir." \
        "Le zip a sans doute été recompressé en route. Demande le zip d'origine, sans l'ouvrir ni le recompresser avant de l'envoyer."
fi

# La version à installer, lue dans son Info.plist.
NEW_VERSION="$(plist_value "$SOURCE_APP" CFBundleShortVersionString)"
done_msg "Penderie ${NEW_VERSION:-(version inconnue)} est prête à être installée."


# --- 2. La marque internet ---------------------------------------------------
step "2. Retrait de la « marque internet »"

# macOS a marqué chaque fichier venu d'internet (une étiquette cachée nommée
# « com.apple.quarantine »), et il bloque les programmes marqués qu'Apple n'a
# pas vérifiés. On retire l'étiquette (-d) des seuls fichiers du zip, un par
# un (-r : un dossier avec tout ce qu'il contient) : jamais des autres
# fichiers du dossier où le zip a été ouvert.
for item in "$APP_NAME" "Installer Penderie.command" "Desinstaller Penderie.command" \
    "LISEZMOI.md" "licences"; do
    # Seulement s'il est là (-e : le fichier ou le dossier existe).
    if [ -e "$SOURCE_DIR/$item" ]; then
        # Les fichiers sans étiquette provoquent des messages sans
        # importance : ils sont cachés (2>/dev/null).
        xattr -dr com.apple.quarantine "$SOURCE_DIR/$item" 2>/dev/null
    fi
done
done_msg "Fait (seulement pour les fichiers de Penderie)."


# --- 3. La copie -------------------------------------------------------------
step "3. Copie dans le dossier Applications"

# Où installer ? Là où Penderie est déjà, pour la remplacer ; sinon dans
# Applications si ta session a le droit d'y écrire (-w) ; sinon dans le
# dossier Applications de ton dossier personnel (~/Applications).
if [ -d "/Applications/$APP_NAME" ]; then
    TARGET_DIR="/Applications"
elif [ -d "$HOME/Applications/$APP_NAME" ]; then
    TARGET_DIR="$HOME/Applications"
elif [ -w "/Applications" ]; then
    TARGET_DIR="/Applications"
else
    TARGET_DIR="$HOME/Applications"
fi
# Le chemin complet du programme installé.
TARGET_APP="$TARGET_DIR/$APP_NAME"

# Une version est déjà là : on vérifie que c'est Penderie, puis on compare.
if [ -d "$TARGET_APP" ]; then
    # Ce n'est pas notre Penderie : on n'y touche surtout pas.
    if [ "$(plist_value "$TARGET_APP" CFBundleIdentifier)" != "$BUNDLE_ID" ]; then
        fail "Un autre programme nommé Penderie.app se trouve déjà dans $TARGET_DIR." \
            "Renomme-le ou déplace-le, puis recommence."
    fi
    # Installée par une autre session (administratrice) : on ne peut pas la remplacer.
    if [ ! -w "$TARGET_DIR" ]; then
        fail "Penderie a été installée dans $TARGET_DIR par une session administratrice de ce Mac." \
            "Demande à cette personne de faire l'installation, ou de mettre l'ancienne Penderie à la corbeille."
    fi
    # La version installée.
    OLD_VERSION="$(plist_value "$TARGET_APP" CFBundleShortVersionString)"
    if version_is_older "$NEW_VERSION" "$OLD_VERSION"; then
        # Une version plus récente est installée : on demande (réponse par défaut : non).
        caution "Une version plus récente de Penderie est déjà installée ($OLD_VERSION)."
        if ! ask_yes_no "La remplacer quand même par la version $NEW_VERSION ?" n; then
            info "Installation annulée : Penderie $OLD_VERSION reste installée."
            pause_before_exit
            exit 0
        fi
    elif [ "$NEW_VERSION" = "$OLD_VERSION" ]; then
        # La même version : on la réinstalle (utile si elle a été abîmée).
        info "Penderie $OLD_VERSION est déjà installée : elle va être réinstallée."
    else
        # Une version plus ancienne : c'est une mise à jour.
        info "Mise à jour de Penderie $OLD_VERSION vers la version $NEW_VERSION."
    fi
    # On ne remplace pas un programme ouvert.
    wait_until_closed
fi

# Le dossier ~/Applications peut ne pas encore exister : on le crée (-p :
# sans erreur s'il existe déjà).
if ! mkdir -p "$TARGET_DIR"; then
    fail "Le dossier $TARGET_DIR n'a pas pu être créé."
fi

# Les restes d'une installation interrompue (s'il y en a) sont retirés : les
# noms provisoires ci-dessous, quelle que soit leur fin (« * »). Un échec ne
# gêne pas : les nouveaux noms sont différents.
rm -rf "$TARGET_DIR"/.Penderie-installation-*.app "$TARGET_DIR"/.Penderie-ancienne-*.app 2>/dev/null
# Une fin de nom propre à cette installation : la date, l'heure et le numéro
# du script ($$).
STAMP="$(date +%Y%m%d-%H%M%S)-$$"
# On copie d'abord sous un nom provisoire (caché par le point du début) :
# si la copie échoue, l'ancienne version reste intacte.
TEMP_APP="$TARGET_DIR/.Penderie-installation-$STAMP.app"
# L'ancienne version sera mise de côté sous ce nom, le temps de l'échange.
OLD_APP="$TARGET_DIR/.Penderie-ancienne-$STAMP.app"

# « ditto » est l'outil de copie de macOS conseillé pour les applications :
# il garde tout (droits, liens, signature).
if ! ditto "$SOURCE_APP" "$TEMP_APP"; then
    # On retire la copie incomplète.
    rm -rf "$TEMP_APP"
    fail "La copie de Penderie a échoué." \
        "Vérifie qu'il reste de la place sur le disque, puis recommence."
fi
# La copie a gardé la marque internet de l'original : on la retire aussi.
xattr -dr com.apple.quarantine "$TEMP_APP" 2>/dev/null

# L'échange : l'ancienne version est mise de côté (un simple renommage)…
if [ -d "$TARGET_APP" ] && ! mv "$TARGET_APP" "$OLD_APP"; then
    # … refusé (macOS protège parfois les applications installées) : on
    # retire la copie et on explique.
    rm -rf "$TEMP_APP"
    fail "macOS a empêché de remplacer l'ancienne version de Penderie." \
        "Mets l'ancienne Penderie à la corbeille (dossier $TARGET_DIR), puis recommence. Tes données ne craignent rien."
fi
# … puis la nouvelle prend son nom définitif.
if ! mv "$TEMP_APP" "$TARGET_APP"; then
    # Échec (très rare) : on remet l'ancienne version en place.
    if [ -d "$OLD_APP" ]; then
        mv "$OLD_APP" "$TARGET_APP"
    fi
    rm -rf "$TEMP_APP"
    fail "La nouvelle version n'a pas pu être mise en place."
fi
# L'ancienne version n'est plus utile.
if [ -d "$OLD_APP" ] && ! rm -rf "$OLD_APP" 2>/dev/null; then
    # Pas grave : Penderie est installée ; il reste juste un dossier caché,
    # que la prochaine installation (ou la désinstallation) retirera.
    caution "L'ancienne version n'a pas pu être effacée ; elle ne gêne pas."
fi

# On présente Penderie au Launchpad et à Spotlight tout de suite (sinon,
# macOS la trouve tout seul un peu plus tard). Un échec n'est pas grave.
if [ -x "$LSREGISTER" ]; then
    "$LSREGISTER" -f "$TARGET_APP" >/dev/null 2>&1
fi
done_msg "Penderie est installée dans $TARGET_DIR."


# --- Fin ---------------------------------------------------------------------
step "C'est fini."
# Où est quoi. Depuis macOS 26, le Launchpad a laissé la place à « Apps ».
LAUNCHER="le Launchpad"
case "$MACOS_MAJOR" in
    # Version illisible (pas un nombre) : on garde « le Launchpad ».
    "" | *[!0-9]*) ;;
    # macOS 26 ou plus récent : « Apps ».
    *) if [ "$MACOS_MAJOR" -ge 26 ]; then LAUNCHER="Apps"; fi ;;
esac
info "Penderie est dans le dossier Applications et dans $LAUNCHER."
if [ "$TARGET_DIR" != "/Applications" ]; then
    # Le dossier Applications personnel n'est pas celui du Finder : on le précise.
    info "(Dans le dossier Applications de ton dossier personnel : $TARGET_DIR.)"
fi
info "Tes données sont (ou seront) dans : $DATA_DIR"
info "Installer, mettre à jour ou désinstaller Penderie n'y touche jamais."

# On propose d'ouvrir Penderie (réponse par défaut : oui), sauf en essai.
if [ "$LAUNCH_AT_END" -eq 1 ]; then
    echo ""
    if ask_yes_no "Ouvrir Penderie maintenant ?" o; then
        # « open » ouvre l'application comme un double-clic dans le Finder.
        open "$TARGET_APP"
    fi
fi

# On laisse le temps de lire, puis on termine (code 0 : tout s'est bien passé).
pause_before_exit
exit 0

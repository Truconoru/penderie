#!/bin/bash
# =============================================================================
#  Desinstaller Penderie.command : retire Penderie de ce Mac
#
#  Un double-clic sur ce fichier, dans le Finder, l'ouvre avec l'application
#  Terminal, qui exécute les commandes ci-dessous les unes après les autres.
#
#  Ce que fait ce script, dans l'ordre :
#    1. montre ce qui va être retiré et ce qui sera gardé, puis demande de
#       confirmer (sans réponse claire, rien n'est fait) ;
#    2. attend que Penderie soit fermée ;
#    3. retire les fichiers temporaires que macOS a créés pour Penderie, et
#       l'autorisation d'utiliser la caméra ;
#    4. retire le programme Penderie.app (du dossier Applications et du
#       dossier Applications de ton dossier personnel).
#
#  Ce qu'il garde toujours : tes données et tes sauvegardes, dans
#  ~/Library/Application Support/Penderie. Si tu réinstalles Penderie, tu
#  retrouves tout. Pour les effacer aussi, mets toi-même ce dossier à la
#  corbeille (voir le LISEZMOI).
#
#  Ce qu'il ne fait jamais : demander un mot de passe (pas de « sudo »),
#  effacer un fichier qui n'est pas à Penderie, utiliser internet.
#
#  Écrit pour la version de bash fournie avec macOS (la 3.2).
# =============================================================================

# Une option, utile seulement pour les essais automatiques :
#   --yes : répondre « oui » à la question, sans jamais attendre.
ASSUME_YES=0
# On regarde chaque option donnée au script.
for option in "$@"; do
    case "$option" in
        # --yes : le mode sans questions.
        --yes) ASSUME_YES=1 ;;
    esac
done

# Une variable inconnue (faute de frappe) arrête le script au lieu de valoir
# « rien » en silence.
set -u

# Le nom du programme : sur Mac, une application est un dossier « .app ».
APP_NAME="Penderie.app"
# L'identifiant de Penderie : on ne retire un « Penderie.app » que s'il le
# porte, et les fichiers temporaires de macOS sont rangés sous ce nom.
BUNDLE_ID="fr.penderie.garderobe"
# Le dossier Bibliothèque (Library) de ton dossier personnel.
LIBRARY="$HOME/Library"
# Le dossier de tes données : ce script n'y touche jamais.
DATA_DIR="$LIBRARY/Application Support/Penderie"
# L'outil de macOS qui présente une application au Launchpad (appelé « Apps »
# depuis macOS 26) et à Spotlight.
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"


# -----------------------------------------------------------------------------
#  Petites fonctions utilisées plus bas (les mêmes que dans Installer Penderie)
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

# Arrête la désinstallation : explique le problème ($1, en rouge), puis ce
# qu'il faut faire ($2), et sort avec le code 2 (« problème expliqué »).
fail() {
    # Le problème, en rouge.
    printf '\n  \033[31m%s\033[0m\n' "$1"
    # Ce qu'il faut faire, s'il a été donné.
    if [ $# -ge 2 ]; then
        printf '  %s\n' "$2"
    fi
    # Le bilan.
    printf '\n  %s\n' "La désinstallation est arrêtée."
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

# Vrai (code 0) si $1 est un dossier qui porte l'identifiant de Penderie.
is_our_app() {
    [ -d "$1" ] && [ "$(plist_value "$1" CFBundleIdentifier)" = "$BUNDLE_ID" ]
}

# Vrai si Penderie est ouverte : on cherche son programme parmi ceux qui
# tournent sur le Mac (pgrep -f regarde la ligne de commande complète).
penderie_is_running() {
    pgrep -f "$APP_NAME/Contents/MacOS/" >/dev/null 2>&1
}

# Attend que Penderie soit fermée : on ne retire pas un programme ouvert.
wait_until_closed() {
    # Tant que Penderie tourne…
    while penderie_is_running; do
        # … en mode essai, personne ne peut la fermer : on s'arrête.
        if [ "$ASSUME_YES" -eq 1 ]; then
            fail "Penderie est ouverte." "Quitte Penderie, puis relance la désinstallation."
        fi
        # … sinon, on demande de la quitter, puis on vérifie à nouveau.
        caution "Penderie est ouverte. Quitte-la (menu Penderie, « Quitter Penderie »),"
        printf '  %s' "puis appuie sur Entrée ici."
        # Si le clavier ne répond pas (cas imprévu), on s'arrête au lieu
        # d'attendre sans fin.
        if ! read -r _; then
            fail "Penderie est ouverte." "Quitte Penderie, puis relance la désinstallation."
        fi
    done
}

# Retire un fichier ou un dossier temporaire de Penderie, s'il existe.
# $1 = son chemin ; $2 = ce que c'est, pour le message.
# Par prudence, un chemin qui ne contient pas l'identifiant de Penderie est
# refusé : cette fonction ne peut rien effacer d'autre.
remove_temporary() {
    case "$1" in
        # Le chemin contient « /fr.penderie.garderobe » : on continue.
        *"/$BUNDLE_ID"*) ;;
        # Sinon, on ne fait rien.
        *) return ;;
    esac
    # Absent (-e : existe) : rien à faire.
    if [ ! -e "$1" ]; then
        return
    fi
    # On l'efface (-r : un dossier avec tout ce qu'il contient ; -f : sans
    # question), puis on vérifie qu'il n'est plus là.
    if rm -rf "$1" 2>/dev/null && [ ! -e "$1" ]; then
        done_msg "Retiré : $2."
        REMOVED_TEMPORARY=$((REMOVED_TEMPORARY + 1))
    else
        # Pas grave : ce n'est qu'un fichier temporaire.
        caution "Pas pu retirer : $2 ($1)."
    fi
}


# -----------------------------------------------------------------------------
#  La désinstallation
# -----------------------------------------------------------------------------

# Le titre.
printf '\033[1m%s\033[0m\n' "Désinstallation de Penderie"

# Jamais avec les droits d'administrateur : le compte « root » a le numéro 0.
if [ "$(id -u)" -eq 0 ]; then
    fail "Ce script ne doit pas être lancé avec « sudo »." \
        "Ferme cette fenêtre, puis double-clique simplement sur Desinstaller Penderie."
fi


# --- 1. Ce qui va se passer --------------------------------------------------
step "1. Ce qui va se passer"

# Les deux endroits où Installer Penderie a pu copier le programme.
SYSTEM_APP="/Applications/$APP_NAME"
USER_APP="$HOME/Applications/$APP_NAME"
# Combien de « Penderie.app » à nous ont été trouvés (0, 1 ou 2).
FOUND=0
# On regarde les deux endroits, l'un après l'autre.
for app in "$SYSTEM_APP" "$USER_APP"; do
    if is_our_app "$app"; then
        # C'est Penderie : elle sera retirée.
        info "Le programme sera retiré : $app"
        FOUND=$((FOUND + 1))
    elif [ -e "$app" ]; then
        # Un autre programme porte le même nom : on n'y touche pas.
        caution "Pas touché : $app n'est pas Penderie (un autre programme du même nom)."
    fi
done
# Rien trouvé : on le dit (les fichiers temporaires seront quand même retirés).
if [ "$FOUND" -eq 0 ]; then
    info "Penderie n'est pas installée dans le dossier Applications."
fi
info "Seront retirés aussi : les fichiers temporaires de Penderie (cache, état"
info "de la fenêtre…) et son autorisation d'utiliser la caméra."
info "Seront gardées : tes données et tes sauvegardes, dans"
info "$DATA_DIR"
echo ""

# La question (réponse par défaut : non).
if ! ask_yes_no "Désinstaller Penderie ?" n; then
    info "Désinstallation annulée : rien n'a été changé."
    pause_before_exit
    exit 0
fi


# --- 2. Fermeture ------------------------------------------------------------
step "2. Fermeture de Penderie"

# On ne retire pas un programme ouvert.
wait_until_closed
done_msg "Penderie est fermée."


# --- 3. Les fichiers temporaires ---------------------------------------------
step "3. Les fichiers temporaires"

# Le nombre de fichiers ou dossiers retirés (compté par remove_temporary).
REMOVED_TEMPORARY=0

# L'autorisation d'utiliser la caméra, demandée par macOS à la première
# photo prise avec la webcam. « tccutil reset » l'oublie (on le fait avant de
# retirer le programme : macOS doit encore le connaître). Les messages de
# l'outil sont cachés : s'il n'y avait pas d'autorisation, il n'y a rien à faire.
if tccutil reset Camera "$BUNDLE_ID" >/dev/null 2>&1; then
    done_msg "Oubliée : l'autorisation d'utiliser la caméra."
fi

# Ce que la partie « page » de Penderie (WebKit, le moteur de Safari) range
# pour elle : cache, stockage, réglages réseau (jamais utilisés : Penderie
# n'utilise pas internet, mais macOS crée parfois ces dossiers quand même).
remove_temporary "$LIBRARY/Caches/$BUNDLE_ID" "le cache"
remove_temporary "$LIBRARY/WebKit/$BUNDLE_ID" "le stockage de la page"
remove_temporary "$LIBRARY/HTTPStorages/$BUNDLE_ID" "les réglages réseau de la page"
remove_temporary "$LIBRARY/HTTPStorages/$BUNDLE_ID.binarycookies" "les cookies de la page (vides)"
# L'état de la fenêtre (taille, position), gardé par macOS d'une ouverture
# à l'autre.
remove_temporary "$LIBRARY/Saved Application State/$BUNDLE_ID.savedState" "l'état de la fenêtre"
# Un dossier que macOS peut créer au nom de l'identifiant (différent du
# dossier « Penderie » de tes données, qui n'est jamais touché).
remove_temporary "$LIBRARY/Application Support/$BUNDLE_ID" "le dossier de travail de la page"

# Les préférences que macOS enregistre pour Penderie. « defaults delete »
# prévient macOS (qui les garde aussi en mémoire) avant de les effacer.
PREFERENCES="$LIBRARY/Preferences/$BUNDLE_ID.plist"
if [ -e "$PREFERENCES" ]; then
    defaults delete "$BUNDLE_ID" >/dev/null 2>&1
    # Si le fichier est encore là, on le retire directement.
    if [ -e "$PREFERENCES" ]; then
        rm -f "$PREFERENCES" 2>/dev/null
    fi
    if [ -e "$PREFERENCES" ]; then
        caution "Pas pu retirer : les préférences ($PREFERENCES)."
    else
        done_msg "Retiré : les préférences enregistrées par macOS."
        REMOVED_TEMPORARY=$((REMOVED_TEMPORARY + 1))
    fi
fi

# Rien n'a été trouvé : on le dit.
if [ "$REMOVED_TEMPORARY" -eq 0 ]; then
    info "Aucun fichier temporaire à retirer."
fi


# --- 4. Le programme ---------------------------------------------------------
step "4. Le programme"

# Vaut 1 si un programme n'a pas pu être retiré.
FAILED=0
# Les deux endroits possibles, l'un après l'autre.
for app in "$SYSTEM_APP" "$USER_APP"; do
    # Le dossier qui contient ce Penderie.app (/Applications ou ~/Applications).
    folder="$(dirname "$app")"
    # Les restes d'une installation interrompue (noms provisoires et cachés
    # de Installer Penderie) : on les retire aussi. Sans reste, le motif
    # « * » est gardé tel quel, et « rm -f » ne dit rien.
    rm -rf "$folder"/.Penderie-installation-*.app "$folder"/.Penderie-ancienne-*.app 2>/dev/null
    # Pas de Penderie ici : rien d'autre à faire.
    if ! is_our_app "$app"; then
        continue
    fi
    # On retire Penderie du Launchpad et de Spotlight (un échec n'est pas grave).
    if [ -x "$LSREGISTER" ]; then
        "$LSREGISTER" -u "$app" >/dev/null 2>&1
    fi
    # On efface le programme, puis on vérifie qu'il n'est plus là.
    if rm -rf "$app" 2>/dev/null && [ ! -e "$app" ]; then
        done_msg "Retiré : $app"
    else
        # Refusé : installée par une autre session (administratrice), ou
        # protégée par macOS. Le Finder, lui, saura la mettre à la corbeille.
        caution "Penderie n'a pas pu être retirée de $folder."
        info "Mets-la à la corbeille toi-même : dans le Finder, ouvre ce dossier et"
        info "glisse Penderie dans la Corbeille (le Mac peut demander un mot de passe)."
        FAILED=1
    fi
done
# Rien n'était installé : on le rappelle.
if [ "$FOUND" -eq 0 ]; then
    info "Aucun programme à retirer : Penderie n'était pas installée."
fi


# --- Fin ---------------------------------------------------------------------
if [ "$FAILED" -eq 1 ]; then
    step "Penderie n'a pas pu être entièrement retirée (voir en jaune ci-dessus)."
else
    step "C'est fini."
fi
info "Tes données et tes sauvegardes sont gardées, dans :"
info "$DATA_DIR"
info "Si tu réinstalles Penderie, tu retrouves tout. Pour les effacer aussi,"
info "mets ce dossier à la corbeille (voir le LISEZMOI)."
info "Si Penderie était gardée dans le Dock, fais glisser son icône hors du Dock."

# On laisse le temps de lire, puis on termine : code 0 si tout s'est bien
# passé, 2 s'il reste quelque chose à faire (expliqué ci-dessus).
pause_before_exit
if [ "$FAILED" -eq 1 ]; then
    exit 2
fi
exit 0

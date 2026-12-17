#!/bin/bash
# =============================================================================
#  fabriquer-zip-macos.sh : fabrique le zip Mac de Penderie
#
#  Il tourne sur un Mac : celui que GitHub prête à chaque fabrication (voir
#  .github/workflows/zips.yml et docs/COMPRENDRE_LE_PROJET.md). Sur un Mac
#  équipé des outils (Xcode Command Line Tools, Node.js, Rust), on peut aussi
#  le lancer soi-même, depuis le dossier du projet :
#      bash outils/fabriquer-zip-macos.sh
#
#  Ce qu'il fait :
#    1. vérifie les outils, les numéros de version, les scripts et les licences ;
#    2. installe les bibliothèques JavaScript si elles manquent (npm ci) et
#       prépare Rust pour les deux sortes de Mac (puce Apple et Intel) ;
#    3. compile Penderie.app en programme « universel » (il contient les deux
#       versions), signé « ad hoc » (une signature sans certificat) ;
#    4. vérifie le programme : les deux processeurs, la signature, macOS 11
#       au minimum, le texte qui demande l'accès à la caméra ;
#    5. rassemble les fichiers du zip dans livraison/Penderie-<version>-macos/ ;
#    6. fabrique livraison/Penderie-<version>-macos.zip, le vérifie et
#       affiche son empreinte SHA-256.
#
#  Pas de compression d'exécutable, pas d'obfuscation : le programme est livré
#  tel que le compilateur le produit, avec sa signature ad hoc.
# =============================================================================

# -e : une commande qui échoue arrête le script ; -u : une variable inconnue
# aussi ; pipefail : dans « a | b », un échec de « a » compte aussi.
set -euo pipefail

# Affiche le titre d'une étape (en gras, après une ligne vide).
step() {
    printf '\n\033[1m%s\033[0m\n' "$1"
}

# Affiche une information, décalée de deux espaces.
info() {
    printf '  %s\n' "$1"
}

# Affiche un avertissement (en jaune), sans arrêter le script.
caution() {
    printf '  \033[33m[!] %s\033[0m\n' "$1"
}

# Arrête le script avec une explication (en rouge) et le code 1 (« échec »).
die() {
    printf '\n\033[31mLa fabrication du zip a échoué :\n  %s\033[0m\n' "$1"
    exit 1
}

# Lit une information du fichier Info.plist d'une application.
# $1 = le dossier .app ; $2 = le nom de l'information. PlistBuddy est l'outil
# de macOS qui lit et écrit les fichiers .plist.
plist_value() {
    /usr/libexec/PlistBuddy -c "Print :$2" "$1/Contents/Info.plist" 2>/dev/null
}

# Le dossier du projet : celui au-dessus du dossier « outils » où est ce script.
PROJECT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
# On travaille depuis ce dossier (npm et tauri y cherchent leurs fichiers).
cd "$PROJECT_DIR"

printf '\033[1m%s\033[0m\n' "Fabrication du zip Mac de Penderie"


# --- 1. Vérifications --------------------------------------------------------
step "1. Vérifications"

# Ce script ne sert que sur un Mac (« Darwin » est le nom du système de macOS).
if [ "$(uname -s)" != "Darwin" ]; then
    die "Ce script est fait pour macOS."
fi
# Les outils indispensables : Node.js, npm, Rust (cargo, rustup) et ceux
# d'Apple (ditto copie et zippe, codesign signe, lipo assemble, otool inspecte).
for tool in node npm cargo rustup ditto codesign lipo otool shasum zipinfo; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        die "L'outil « $tool » est introuvable."
    fi
done

# La version de Penderie, lue dans src-tauri/tauri.conf.json (Tauri l'écrit
# dans le Info.plist du programme).
VERSION="$(node -p "require('./src-tauri/tauri.conf.json').version")"
info "Version : $VERSION"
# La même version doit être écrite dans package.json et dans Cargo.toml.
PACKAGE_VERSION="$(node -p "require('./package.json').version")"
if [ "$PACKAGE_VERSION" != "$VERSION" ]; then
    caution "package.json indique la version $PACKAGE_VERSION (tauri.conf.json : $VERSION)."
fi
# Dans Cargo.toml, la première ligne « version = "x.y.z" » (celle de
# [package]) : awk découpe la ligne aux guillemets (-F'"') et garde le
# deuxième morceau ($2), puis s'arrête (exit).
CARGO_VERSION="$(awk -F'"' '/^version = "/ { print $2; exit }' src-tauri/Cargo.toml)"
if [ "$CARGO_VERSION" != "$VERSION" ]; then
    caution "src-tauri/Cargo.toml indique la version $CARGO_VERSION (tauri.conf.json : $VERSION)."
fi

# Les deux scripts livrés : fins de ligne Unix (un retour chariot « \r »,
# ajouté par un éditeur Windows, les empêcherait de marcher) et droit
# d'exécution (sinon le Mac refuse de les ouvrir).
for script in "packaging/macos/Installer Penderie.command" "packaging/macos/Desinstaller Penderie.command"; do
    if grep -q $'\r' "$script"; then
        die "$script contient des fins de ligne Windows (CRLF) : il doit être en LF."
    fi
    if [ ! -x "$script" ]; then
        die "$script n'est pas exécutable (git update-index --chmod=+x « $script »)."
    fi
done

# Les listes de licences sont-elles à jour ? (le script répond par son code)
if ! node outils/generer-licences.mjs --check; then
    caution "Le zip contiendra les listes de licences actuelles, peut-être incomplètes."
fi


# --- 2. Préparation ----------------------------------------------------------
step "2. Bibliothèques JavaScript et cibles Rust"

if [ -d node_modules ]; then
    info "Bibliothèques JavaScript déjà installées (dossier node_modules)."
else
    # « npm ci » installe exactement les versions de package-lock.json.
    npm ci
fi
# Les deux « cibles » de Rust : Mac à puce Apple (aarch64) et Mac Intel
# (x86_64). Rien n'est retéléchargé si elles sont déjà là.
rustup target add aarch64-apple-darwin x86_64-apple-darwin


# --- 3. Compilation ----------------------------------------------------------
step "3. Compilation (15 minutes environ : deux programmes à compiler)"

# « tauri build » prépare l'interface (npm run build), compile le Rust pour
# les deux processeurs, les réunit en un programme « universel », fabrique
# Penderie.app (--bundles app : pas d'image disque .dmg) et le signe « ad
# hoc » (réglage signingIdentity "-" de tauri.conf.json). macOS 11 minimum :
# Tauri le transmet au compilateur (réglage minimumSystemVersion).
node_modules/.bin/tauri build --target universal-apple-darwin --bundles app

# Le dossier où Cargo range ce qu'il compile (CARGO_TARGET_DIR s'il est réglé).
TARGET_DIR="${CARGO_TARGET_DIR:-$PROJECT_DIR/src-tauri/target}"
# Le programme fabriqué.
BUILT_APP="$TARGET_DIR/universal-apple-darwin/release/bundle/macos/Penderie.app"
if [ ! -d "$BUILT_APP" ]; then
    die "Programme compilé introuvable : $BUILT_APP"
fi
info "Programme : $BUILT_APP"


# --- 4. Vérification du programme -------------------------------------------
step "4. Vérification du programme"

# L'identifiant, la version, le minimum de macOS et le texte de la caméra,
# lus dans le Info.plist que Tauri a écrit (src-tauri/Info.plist y est ajouté).
[ "$(plist_value "$BUILT_APP" CFBundleIdentifier)" = "fr.penderie.garderobe" ] \
    || die "Identifiant inattendu : $(plist_value "$BUILT_APP" CFBundleIdentifier)"
[ "$(plist_value "$BUILT_APP" CFBundleShortVersionString)" = "$VERSION" ] \
    || die "Le programme indique la version « $(plist_value "$BUILT_APP" CFBundleShortVersionString) » au lieu de $VERSION."
[ "$(plist_value "$BUILT_APP" LSMinimumSystemVersion)" = "11.0" ] \
    || die "LSMinimumSystemVersion vaut « $(plist_value "$BUILT_APP" LSMinimumSystemVersion) » au lieu de 11.0."
[ "$(plist_value "$BUILT_APP" CFBundleDevelopmentRegion)" = "fr" ] \
    || die "CFBundleDevelopmentRegion vaut « $(plist_value "$BUILT_APP" CFBundleDevelopmentRegion) » au lieu de fr."
# Le texte de la caméra est gardé pour être affiché (« || true » : s'il manque,
# PlistBuddy échoue, et c'est la ligne suivante qui l'explique).
CAMERA_TEXT="$(plist_value "$BUILT_APP" NSCameraUsageDescription || true)"
[ -n "$CAMERA_TEXT" ] \
    || die "NSCameraUsageDescription manque (src-tauri/Info.plist) : le Mac fermerait Penderie à l'ouverture de la caméra."
info "Info.plist : identifiant, version $VERSION, macOS 11, langue française."
info "Texte de la demande d'accès à la caméra : « $CAMERA_TEXT »"

# Le programme lui-même, dans Contents/MacOS.
EXECUTABLE="$BUILT_APP/Contents/MacOS/$(plist_value "$BUILT_APP" CFBundleExecutable)"
[ -x "$EXECUTABLE" ] || die "Programme introuvable ou non exécutable : $EXECUTABLE"
# « lipo -archs » liste les processeurs : il faut les deux.
ARCHS="$(lipo -archs "$EXECUTABLE")"
case " $ARCHS " in
    *" x86_64 "*) ;;
    *) die "Le programme n'a pas de version Intel (x86_64) : $ARCHS" ;;
esac
case " $ARCHS " in
    *" arm64 "*) ;;
    *) die "Le programme n'a pas de version puce Apple (arm64) : $ARCHS" ;;
esac
info "Processeurs : $ARCHS (programme universel)."
# La version minimale de macOS inscrite dans chaque moitié du programme
# (ligne « minos » de LC_BUILD_VERSION, dans la liste que donne otool -l).
for arch in x86_64 arm64; do
    LOAD_COMMANDS="$(otool -arch "$arch" -l "$EXECUTABLE")"
    MINOS="$(awk '$1 == "minos" { print $2; exit }' <<< "$LOAD_COMMANDS")"
    [ "$MINOS" = "11.0" ] || die "La version $arch demande macOS « $MINOS » au lieu de 11.0."
done
info "macOS minimum inscrit dans le programme : 11.0 (Intel et puce Apple)."
# La signature : intacte (--verify --strict) et « ad hoc » (sans certificat).
codesign --verify --deep --strict "$BUILT_APP" || die "La signature de Penderie.app est abîmée."
# (« codesign -dv » écrit ses informations sur la sortie d'erreur : 2>&1.)
SIGNATURE_INFO="$(codesign -dv "$BUILT_APP" 2>&1)"
grep -q "Signature=adhoc" <<< "$SIGNATURE_INFO" \
    || die "Penderie.app n'est pas signé « ad hoc »."
info "Signature : ad hoc, vérifiée."


# --- 5. Contenu du zip -------------------------------------------------------
step "5. Contenu du zip"

# Le nom du zip et du dossier qui le prépare.
NAME="Penderie-$VERSION-macos"
OUT_DIR="$PROJECT_DIR/livraison"
STAGE="$OUT_DIR/$NAME"
ZIP="$OUT_DIR/$NAME.zip"
# Repart d'un dossier vide (seulement dans livraison/, jamais ailleurs).
rm -rf "$STAGE"
mkdir -p "$STAGE/licences"

# Le programme, copié par « ditto » (l'outil d'Apple qui garde tout :
# droits, liens, signature).
ditto "$BUILT_APP" "$STAGE/Penderie.app"
info "Penderie.app"
# Les fichiers à copier : chaque ligne donne « source|nom dans le zip ».
while IFS='|' read -r source destination; do
    # « cp -p » garde les droits (le droit d'exécution des scripts).
    cp -p "$source" "$STAGE/$destination"
    info "$destination"
done <<'FILES'
packaging/macos/Installer Penderie.command|Installer Penderie.command
packaging/macos/Desinstaller Penderie.command|Desinstaller Penderie.command
packaging/LISEZMOI.md|LISEZMOI.md
packaging/licences/bibliotheques-rust-macos.txt|licences/bibliotheques-rust.txt
packaging/licences/bibliotheques-javascript.txt|licences/bibliotheques-javascript.txt
src/assets/fonts/inter/OFL.txt|licences/police-inter-OFL.txt
src/assets/fonts/space-grotesk/OFL.txt|licences/police-space-grotesk-OFL.txt
src-tauri/models/LICENCE-u2netp-Apache-2.0.txt|licences/modele-u2netp-Apache-2.0.txt
src-tauri/models/LISEZMOI.md|licences/modele-u2netp-LISEZMOI.md
FILES
# Les deux scripts doivent pouvoir être lancés par un double-clic.
chmod 755 "$STAGE/Installer Penderie.command" "$STAGE/Desinstaller Penderie.command"


# --- 6. Zip ------------------------------------------------------------------
step "6. Zip"

# Remplace un zip précédent de la même version.
rm -f "$ZIP"
# « ditto -c -k » fabrique un zip (-c : créer, -k : format zip) qui garde les
# droits d'exécution. Le contenu du dossier préparé est mis à la racine du
# zip : en l'ouvrant, le Mac crée un dossier du nom du zip. --norsrc,
# --noextattr, --noacl : pas d'informations propres au Mac (ni dossier
# « __MACOSX » dans le zip).
ditto -c -k --norsrc --noextattr --noacl "$STAGE" "$ZIP"

# Vérification 1 : le zip contient ce qu'il faut, avec les bons droits
# (zipinfo affiche les droits comme « ls -l » : -rwxr-xr-x = exécutable).
LISTING="$(zipinfo "$ZIP")"
for entry in "Penderie.app/Contents/MacOS/$(basename "$EXECUTABLE")" \
    "Installer Penderie.command" "Desinstaller Penderie.command"; do
    grep -q -- "^-rwxr-xr-x .* $entry\$" <<< "$LISTING" \
        || die "Dans le zip, « $entry » manque ou n'est pas exécutable."
done
if grep -q "__MACOSX" <<< "$LISTING"; then
    die "Le zip contient un dossier __MACOSX."
fi
# Vérification 2 : on l'ouvre ailleurs, comme le fera le Mac qui le recevra,
# et le programme extrait doit garder sa signature et ses droits.
CHECK_DIR="$(mktemp -d)"
ditto -x -k "$ZIP" "$CHECK_DIR"
codesign --verify --deep --strict "$CHECK_DIR/Penderie.app" \
    || die "Après extraction du zip, la signature de Penderie.app est abîmée."
[ -x "$CHECK_DIR/Installer Penderie.command" ] \
    || die "Après extraction du zip, Installer Penderie n'est plus exécutable."
rm -rf "$CHECK_DIR"
info "Zip vérifié : droits, signature et contenu."

# Taille (en Mo) et empreinte SHA-256 du zip.
SIZE_MB="$(du -m "$ZIP" | cut -f1)"
HASH="$(shasum -a 256 "$ZIP" | cut -d ' ' -f1)"

printf '\n\033[32m%s\033[0m\n' "Zip prêt."
info "Fichier : $ZIP (environ $SIZE_MB Mo)"
info "SHA-256 : $HASH"
exit 0

#!/bin/bash
# TEMPORAIRE (branche essai-safari) : ouvre l'interface de Penderie (avec de
# fausses données) dans Safari par WebDriver et mesure les photos des cartes,
# avant et après la correction.
#     bash essai-safari/safari.sh <dossier avec avant/ et apres/> <dossier des captures>
set -euo pipefail
PAGES="$1"
SHOTS="$2"
mkdir -p "$SHOTS"

echo "macOS $(sw_vers -productVersion), $(uname -m)"
echo "Safari $(defaults read /Applications/Safari.app/Contents/Info.plist CFBundleShortVersionString)"

sudo safaridriver --enable
safaridriver -p 4444 > "$SHOTS/safaridriver.log" 2>&1 &
DRIVER=$!
python3 -m http.server 8000 --directory "$PAGES" > /dev/null 2>&1 &
SERVER=$!
trap 'kill "$DRIVER" "$SERVER" 2> /dev/null || true' EXIT
sleep 3

# Une requête WebDriver : méthode, chemin, corps JSON (facultatif).
wd() {
    if [ $# -ge 3 ]; then
        curl -sS -X "$1" "http://127.0.0.1:4444$2" -H 'Content-Type: application/json' --data "$3"
    else
        curl -sS -X "$1" "http://127.0.0.1:4444$2"
    fi
}
# La « value » d'une réponse WebDriver, transformée par l'expression Python $1.
value() {
    python3 -c "import json, sys; v = json.load(sys.stdin)['value']; print($1)"
}
# Capture de la page -> $1.png
shot() {
    wd GET "/session/$SESSION/screenshot" |
        python3 -c "import base64, json, sys; open(sys.argv[1], 'wb').write(base64.b64decode(json.load(sys.stdin)['value']))" \
            "$SHOTS/$1.png"
}
MEASURE='const size = (e) => { const b = e.getBoundingClientRect(); return Math.round(b.width) + " x " + Math.round(b.height); };
const bare = document.createElement("button");
document.body.append(bare);
const card = document.querySelector(".grid .card");
const result = JSON.stringify({
  fenetre: innerWidth + " x " + innerHeight,
  bouton_nu: getComputedStyle(bare).alignItems,
  carte: card ? getComputedStyle(card).alignItems : null,
  photos_des_cartes: [...document.querySelectorAll(".grid .photo")].slice(0, 3).map(size),
  erreurs: window.__errors || [],
});
bare.remove();
return result;'
measure() {
    local body
    body="$(python3 -c 'import json, sys; print(json.dumps({"script": sys.argv[1], "args": []}))' "$MEASURE")"
    wd POST "/session/$SESSION/execute/sync" "$body" | value "v"
}

SESSION="$(wd POST /session '{"capabilities":{"alwaysMatch":{"browserName":"safari"}}}' | value "v['sessionId']")"
# La taille de la fenêtre de Penderie sur l'écran du Mac de GitHub.
wd POST "/session/$SESSION/window/rect" '{"x":0,"y":0,"width":1024,"height":768}' > /dev/null

for variant in avant apres; do
    wd POST "/session/$SESSION/url" "{\"url\":\"http://localhost:8000/$variant/app.html?latence=1\"}" > /dev/null
    sleep 4
    echo "Safari, $variant : $(measure)"
    shot "safari-$variant"
done
wd DELETE "/session/$SESSION" > /dev/null || true

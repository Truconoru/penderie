#!/bin/bash
# TEMPORAIRE (branche essai-safari) : ouvre la page d'essai dans Safari
# (WebDriver), affiche les mesures des cartes et garde des captures.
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

SESSION="$(wd POST /session '{"capabilities":{"alwaysMatch":{"browserName":"safari"}}}' | value "v['sessionId']")"
wd POST "/session/$SESSION/window/rect" '{"width":1280,"height":900}' > /dev/null

for variant in avant apres; do
    for view in cartes choix; do
        wd POST "/session/$SESSION/url" "{\"url\":\"http://localhost:8000/$variant/index.html?vue=$view\"}" > /dev/null
        result=""
        for _ in $(seq 1 30); do
            result="$(wd POST "/session/$SESSION/execute/sync" \
                '{"script":"return window.__results ? JSON.stringify(window.__results, null, 1) : \"\"","args":[]}' |
                value "v")"
            if [ -n "$result" ]; then
                break
            fi
            sleep 1
        done
        echo "===== $variant, $view"
        echo "${result:-(pas de résultat)}"
        wd GET "/session/$SESSION/screenshot" |
            python3 -c "import base64, json, sys; open(sys.argv[1], 'wb').write(base64.b64decode(json.load(sys.stdin)['value']))" \
                "$SHOTS/$variant-$view.png"
    done
done
wd DELETE "/session/$SESSION" > /dev/null || true

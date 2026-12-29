#!/bin/bash
set -eu
app=${VOZ_BIN:-../VozCapital.app/Contents/MacOS/VozCapital}
sandbox=$(mktemp -d)
export VOZ_DATA="$sandbox"
trap 'if [[ -n ${pid:-} ]]; then kill "$pid" 2>/dev/null || true; fi; rm -rf "$sandbox"' EXIT
"$app" --import "${VOZ_TEST:-../Exemplo.wav}" &
pid=$!
for i in {1..900}; do
    kill -0 "$pid"
    if test -s "$sandbox/dados.json"; then break; fi
    sleep 0.2
done
plutil -extract entries.0.text raw "$sandbox/dados.json" | grep -i 'hoje.*cidade'
kill "$pid"
wait "$pid" || true
unset pid
"$app" &
pid=$!
sleep 2
kill -0 "$pid"
plutil -extract entries.0.source raw "$sandbox/dados.json" | grep 'Arquivo'
"$app" show --allow-window
for i in {1..50}; do
    if ! test -e "$sandbox/.show"; then break; fi
    sleep 0.1
done
test ! -e "$sandbox/.show"
if "$app" vocab add "ConflitoSintetico" --allow-private; then
    echo "Escrita concorrente aceita" >&2
    exit 1
fi
kill "$pid"
wait "$pid" || true
unset pid
"$app" vocab add "TermoSintetico" --allow-private
"$app" vocab --allow-private | grep TermoSintetico
plutil -extract entries.0.source raw "$sandbox/dados.json" | grep 'Arquivo'

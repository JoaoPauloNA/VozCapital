#!/bin/bash
set -eu
export VOZ_DATA="$(mktemp -d)"
trap 'rm -rf "$VOZ_DATA"' EXIT
app=../VozCapital.app
codesign --verify --strict --deep "$app"
test -x "$app/Contents/MacOS/VozCapital"
plutil -extract NSMicrophoneUsageDescription raw "$app/Contents/Info.plist"
test -s "$app/Contents/Resources/model/model.safetensors"
"$app/Contents/MacOS/VozCapital" --check
for asset in model/config.json model/tokenizer.json llm/model.gguf llm/tokenizer.json; do
    test -s "$app/Contents/Resources/$asset"
done
"$app/Contents/MacOS/VozCapital" doctor | grep '"qwen":true'

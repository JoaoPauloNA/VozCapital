#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
bundle_model=../VozCapital.app/Contents/Resources/model
model=${VOZ_MODEL:-$bundle_model}
for file in config.json model.safetensors tokenizer.json; do
    test -s "$model/$file" || { echo "Falta $model/$file. Defina VOZ_MODEL."; exit 1; }
done
"$HOME/.cargo/bin/cargo" build --release --locked
out=../VozCapital.app
pkg="$out/Contents"
mkdir -p "$pkg/MacOS" "$pkg/Resources/model"
cp Info.plist "$pkg/"
cp VozCapital.icns "$pkg/Resources/"
if test -d ../Referencias; then cp ../Referencias/*.txt "$pkg/Resources/"; fi
cp "${CARGO_TARGET_DIR:-target}/release/vozcapital" "$pkg/MacOS/VozCapital"
for file in config.json model.safetensors tokenizer.json; do
    if ! [[ "$model/$file" -ef "$bundle_model/$file" ]]; then
        cp "$model/$file" "$bundle_model/"
    fi
done
llm="${VOZ_LLM:-$pkg/Resources/llm}"
mkdir -p "$pkg/Resources/llm"
for file in model.gguf tokenizer.json; do
    test -s "$llm/$file" || { echo "Falta $file. Defina VOZ_LLM para o diretório Qwen local."; exit 1; }
    if ! [[ "$llm/$file" -ef "$pkg/Resources/llm/$file" ]]; then
        cp "$llm/$file" "$pkg/Resources/llm/"
    fi
done
cp ../Exemplo.wav "$pkg/Resources/Exemplo.wav"
codesign --force --sign - "$out"
bash tests/app.sh

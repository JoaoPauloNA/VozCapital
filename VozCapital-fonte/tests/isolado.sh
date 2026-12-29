#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export VOZ_DATA="$tmp/dados" CARGO_TARGET_DIR="$tmp/target"
export VOZ_MODEL="$PWD/../VozCapital.app/Contents/Resources/model"
export VOZ_LLM="$PWD/../VozCapital.app/Contents/Resources/llm"
export VOZ_TEST="$PWD/../Exemplo.wav"
export CARGO_NET_OFFLINE=true
bash tests/app.sh
bash tests/acabamento.sh
bash tests/integracao.sh
bash tests/regressao7.sh
"$HOME/.cargo/bin/cargo" test --release --workspace --locked

#!/bin/bash
set -eu
# Todas as saídas de captura passam pela proteção de descarte longo.
test "$(grep -c 'self.cancel()' src/main.rs)" -eq 2
# Verificar o foco antes de publicar dados em outro aplicativo.
grep -q 'front() == pid' src/mac.rs
# O atalho pode ser entregue quando a janela está oculta.
grep -q 'request_repaint_of' src/mac.rs
grep -q 'CARGO_TARGET_DIR' empacotar.sh

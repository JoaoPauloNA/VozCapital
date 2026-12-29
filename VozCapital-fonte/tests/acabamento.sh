#!/bin/bash
set -eu
status=0
grep -q 'Stroke::new(1.55_f32,' src/main.rs || { echo QA11-B; status=1; }
grep -q 'VozCapital.app/Contents/Resources/model' empacotar.sh || { echo QA11-C; status=1; }
if grep -q 'work/model' empacotar.sh; then echo QA11-C-path; status=1; fi
if grep -q '\.weak(' src/main.rs; then echo QA11-A; status=1; fi
exit "$status"

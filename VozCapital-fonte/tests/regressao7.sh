#!/bin/bash
set -eu
grep -q 'cancel.store(true' src/main.rs
grep -q 'transcribe_cancelable' src/studio.rs
grep -q 'job.cancel.load' src/main.rs
grep -q 'Recorder::start_for' src/main.rs
grep -q 'mp3' src/main.rs
grep -q 'CFBundleDocumentTypes' Info.plist
grep -q 'keyReleased' src/mac.rs

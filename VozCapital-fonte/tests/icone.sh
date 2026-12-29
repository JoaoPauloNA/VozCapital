#!/bin/bash
set -eu
app=../VozCapital.app/Contents
test "$(plutil -extract CFBundleIconFile raw "$app/Info.plist")" = VozCapital.icns
test -s "$app/Resources/VozCapital.icns"
sips -g pixelWidth "$app/Resources/VozCapital.icns" | grep -E 'pixelWidth: (512|1024)'

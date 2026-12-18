#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
source scripts/build/host.sh
mkdir -p build dist
work=$(mktemp -d "$PWD/build/release.XXXXXXXX")
out=$(mktemp -d "$PWD/dist/arm64.XXXXXXXX")
stage="$work/Install"
mount="$work/Volume"
app="$stage/Converter.app"
dmg="$out/Converter-arm64.dmg"
identity="${DEVELOPER_ID:--}"
profile="${NOTARY_PROFILE:-}"
if [[ -n "$profile" && "$identity" == "-" ]]; then
  echo 'Developer ID signing is required for notarization.' >&2
  exit 2
fi
mkdir "$stage" "$mount"
sign() {
  if [[ "$identity" == "-" ]]; then
    codesign --force --sign - --timestamp=none "$1"
  else
    codesign --force --options runtime --timestamp --sign "$identity" "$1"
  fi
  codesign --verify --strict --verbose=2 "$1"
}
verify_app() {
  local bundle="$1"
  local main="$bundle/Contents/MacOS/Converter"
  local template="$bundle/Contents/Resources/LauncherTemplate"
  plutil -lint "$bundle/Contents/Info.plist"
  test -s "$bundle/Contents/Resources/AppIcon.icns"
  test -x "$main" && test -x "$template" || return 1
  for file in "$main" "$template"; do
    file "$file"
    [[ "$(lipo -archs "$file")" == arm64 ]] || return 1
  done
  codesign --verify --strict --verbose=2 "$template"
  codesign --verify --strict --verbose=2 "$bundle"
}
notarize() {
  xcrun notarytool submit "$1" --keychain-profile "$profile" --wait --output-format json > "$2"
  python3 -c 'import json,sys;sys.exit(0 if json.load(open(sys.argv[1]))["status"]=="Accepted" else 1)' "$2"
  xcrun stapler staple "$3"
  xcrun stapler validate "$3"
}
detach() { hdiutil detach "$mount"; }
{
  uname -ms
  sw_vers
  xcodebuild -version
  rustc -vV
  scripts/test/check.sh
  xcodebuild -project macOS/Converter.xcodeproj -scheme Converter -configuration Release \
      -destination 'platform=macOS,arch=arm64' -derivedDataPath "$work/DerivedData" \
      CODE_SIGNING_ALLOWED=NO ARCHS=arm64 build
  ditto "$work/DerivedData/Build/Products/Release/Converter.app" "$app"
  sign "$app/Contents/Resources/LauncherTemplate"
  sign "$app"
  if [[ -n "$profile" ]]; then
    ditto -c -k --keepParent --sequesterRsrc "$app" "$work/submit.zip"
    notarize "$work/submit.zip" "$out/app-notary.json" "$app"
    spctl --assess --type execute --verbose "$app"
  fi
  verify_app "$app"
  scripts/test/native-bridge.sh
  ditto -c -k --keepParent --sequesterRsrc "$app" "$out/Converter-arm64.app.zip"
  ln -s /Applications "$stage/Applications"
  if [[ -n "$profile" ]]; then
    echo 'Developer ID. The app passed notarization and stapling.' > "$stage/Install.txt"
  elif [[ "$identity" == "-" ]]; then
    echo 'DEVELOPMENT BUILD. Ad hoc signature. Not notarized.' > "$stage/Install.txt"
  else
    echo 'DEVELOPMENT BUILD. Signed locally. Not notarized.' > "$stage/Install.txt"
  fi
  echo 'Drag Converter to Applications. Keep macOS security enabled.' >> "$stage/Install.txt"
  hdiutil create -volname Converter -srcfolder "$stage" -fs HFS+ -format UDZO "$dmg"
  if [[ "$identity" != "-" ]]; then
    codesign --force --timestamp --sign "$identity" "$dmg"
    codesign --verify --verbose=2 "$dmg"
  fi
  if [[ -n "$profile" ]]; then notarize "$dmg" "$out/dmg-notary.json" "$dmg"; fi
  hdiutil verify "$dmg"
  hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$mount" "$dmg"
  trap detach EXIT
  verify_app "$mount/Converter.app"
  [[ "$(readlink "$mount/Applications")" == /Applications ]]
  detach
  trap - EXIT
  python3 scripts/release/source.py "$out/Converter-Source.zip"
  cp "$stage/Install.txt" "$out/BUILD-STATUS.txt"
  if [[ -n "$profile" ]]; then echo 'Disk image notarization and stapling passed.' >> "$out/BUILD-STATUS.txt"; fi
  echo 'DMG integrity, mount, mounted app signature and arm64 checks passed. Windows execution requires separate testing.' >> "$out/BUILD-STATUS.txt"
  (cd "$out" && shasum -a 256 Converter* > SHA256SUMS && shasum -a 256 -c SHA256SUMS)
  echo "Artifacts in $out"
} 2>&1 | tee "$out/Build-Test-Report.txt"

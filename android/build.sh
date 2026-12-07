#!/bin/sh
# Builds Kubushka for Android: one APK, made with the tools of the Android SDK alone
# (no Gradle, no libraries - the app is the system's own WebView and a few files of Java).
#
#   ./android/build.sh              a build to try out: android/out/kubushka-debug.apk
#   ./android/build.sh --release    the one that is published: android/out/Kubushka-<version>-android.apk
#
# Needs: a JDK (17 or later), zip, and an Android SDK with build-tools and a platform -
# found in $ANDROID_HOME, $ANDROID_SDK_ROOT or ~/Android/Sdk. And the notebook itself,
# built (./build.sh): the app brings it along, for new notebooks and to update old ones.
#
# A release is signed with a key of your own, named by
#   KUBUSHKA_KEYSTORE (the file), KUBUSHKA_KEYSTORE_PASS, KUBUSHKA_KEY_ALIAS (default: kubushka)
# - always the same one: a phone takes a later version only from whoever signed the earlier.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(dirname "$here")
mode=debug
[ "${1:-}" = "--release" ] && mode=release

SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
BT=$(ls -d "$SDK"/build-tools/* 2>/dev/null | sort -V | tail -1)
PLATFORM=$(ls -d "$SDK"/platforms/android-* 2>/dev/null | sort -V | tail -1)
[ -n "$BT" ] && [ -f "$PLATFORM/android.jar" ] || { echo "no Android SDK with build-tools and a platform in $SDK" >&2; exit 1; }
JAR=$PLATFORM/android.jar
[ -f "$root/kubushka.html" ] || { echo "kubushka.html is not built yet: run ./build.sh first" >&2; exit 1; }

version=$(sed -n 's/^version *= *"\([0-9]*\.[0-9]*\.[0-9]*\)".*/\1/p' "$root/Cargo.toml" | head -1)
code=$(echo "$version" | awk -F. '{ print $1 * 1000000 + $2 * 1000 + $3 }')

out=$here/out
rm -rf "$out/gen" "$out/classes" "$out/dex" "$out/assets" "$out/res.zip" "$out/base.apk" "$out/unaligned.apk" "$out/aligned.apk"
mkdir -p "$out/gen" "$out/classes" "$out/dex" "$out/assets"

# what the app shows: the launcher's own overview (one and the same on a computer and
# on a phone), what joins it to the app, and the notebook new notebooks begin as
cp "$root/launcher/shell.css" "$root/launcher/shell.js" "$root/launcher/words.js" "$here/web/bridge.js" "$here/web/book.js" "$out/assets/"
sed 's|<script src="words.js"></script>|<script src="bridge.js"></script>\n<script src="words.js"></script>|; s|<meta charset="utf-8">|<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">|' "$root/launcher/shell.html" > "$out/assets/shell.html"
grep -q 'bridge.js' "$out/assets/shell.html" && grep -q 'viewport' "$out/assets/shell.html" || { echo "launcher/shell.html is not what this script expects" >&2; exit 1; }
cp "$root/kubushka.html" "$out/assets/kubushka.html"

debug=""
[ "$mode" = debug ] && debug="--debug-mode"
"$BT/aapt2" compile --dir "$here/res" -o "$out/res.zip"
"$BT/aapt2" link -o "$out/base.apk" -I "$JAR" --manifest "$here/AndroidManifest.xml" -A "$out/assets" --java "$out/gen" \
  --min-sdk-version 29 --target-sdk-version 36 --version-code "$code" --version-name "$version" $debug "$out/res.zip"
# shellcheck disable=SC2046
javac --release 11 -Xlint:-options -Xlint:deprecation -cp "$JAR" -d "$out/classes" $(find "$here/src" "$out/gen" -name '*.java')
# shellcheck disable=SC2046
"$BT/d8" $([ "$mode" = release ] && echo --release || echo --debug) --min-api 29 --lib "$JAR" --output "$out/dex" $(find "$out/classes" -name '*.class')
cp "$out/base.apk" "$out/unaligned.apk"
(cd "$out/dex" && zip -q -X "$out/unaligned.apk" classes.dex)
"$BT/zipalign" -f 4 "$out/unaligned.apk" "$out/aligned.apk"

if [ "$mode" = release ]; then
  [ -n "${KUBUSHKA_KEYSTORE:-}" ] && [ -f "$KUBUSHKA_KEYSTORE" ] || { echo "a release needs its key: KUBUSHKA_KEYSTORE names no file" >&2; exit 1; }
  apk=$out/Kubushka-$version-android.apk
  KUBUSHKA_KEYSTORE_PASS=${KUBUSHKA_KEYSTORE_PASS:-} "$BT/apksigner" sign --ks "$KUBUSHKA_KEYSTORE" --ks-pass env:KUBUSHKA_KEYSTORE_PASS --ks-key-alias "${KUBUSHKA_KEY_ALIAS:-kubushka}" --out "$apk" "$out/aligned.apk"
else
  # (a key of no worth, made here: what is signed with it is for trying out, on one's own phone)
  key=$out/debug.keystore
  [ -f "$key" ] || keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias debug -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Kubushka debug" > /dev/null 2>&1
  apk=$out/kubushka-debug.apk
  "$BT/apksigner" sign --ks "$key" --ks-pass pass:android --key-pass pass:android --out "$apk" "$out/aligned.apk"
fi
rm -f "$out/unaligned.apk" "$out/aligned.apk" "$apk.idsig"
"$BT/apksigner" verify "$apk"
ls -l "$apk"

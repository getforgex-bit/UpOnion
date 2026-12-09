#!/usr/bin/env bash
# Genera un APK firmado de Proyecto Cebolla sin Gradle: web/dist dentro de un WebView mínimo.
#   scripts/build-apk.sh            # compila WASM + web y empaqueta
#   scripts/build-apk.sh --skip-web # reutiliza web/dist
# Requisitos: JDK 17+, SDK mínimo (scripts/setup-android-sdk.sh).
# Firma: keystore de pruebas en $CEBOLLA_KEYSTORE (por defecto ~/.android/cebolla-debug.keystore);
# se crea si no existe. NO es una firma de publicación.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SDK="${ANDROID_HOME:-$HOME/android-sdk}"
BT="$SDK/build-tools/35.0.0"
PLATFORM="$SDK/platforms/android-35/android.jar"
OUT="$ROOT/target/android"
MIN_SDK=24
TARGET_SDK=35
VERSION_NAME="$(node -p "require('$ROOT/web/package.json').version")"
# versionCode creciente: número de commits del repo (cada APK nuevo puede instalarse encima del anterior).
VERSION_CODE="$(git -C "$ROOT" rev-list --count HEAD 2>/dev/null || echo 1)"
KEYSTORE="${CEBOLLA_KEYSTORE:-$HOME/.android/cebolla-debug.keystore}"
KS_PASS="${CEBOLLA_KS_PASS:-android}"
KEY_ALIAS="${CEBOLLA_KEY_ALIAS:-cebolla}"

[[ -x "$BT/aapt2" && -f "$PLATFORM" ]] || { echo "Falta el SDK: ejecuta scripts/setup-android-sdk.sh" >&2; exit 1; }

if [[ "${1:-}" != "--skip-web" ]]; then
  "$ROOT/scripts/build-wasm.sh"
  (cd "$ROOT/web" && npm run build)
fi
[[ -f "$ROOT/web/dist/index.html" ]] || { echo "Falta web/dist: compila la web" >&2; exit 1; }

rm -rf "$OUT"
mkdir -p "$OUT/assets/www" "$OUT/gen/com/forgex/cebolla" "$OUT/classes" "$OUT/dex"
# Assets: la build web completa salvo el service worker (innecesario dentro de la app).
cp -R "$ROOT/web/dist/." "$OUT/assets/www/"
rm -f "$OUT/assets/www/sw.js"

cat > "$OUT/gen/com/forgex/cebolla/BuildInfo.java" <<JAVA
package com.forgex.cebolla;
/** Generado por scripts/build-apk.sh. */
final class BuildInfo {
    static final String VERSION_NAME = "$VERSION_NAME";
    static final int VERSION_CODE = $VERSION_CODE;
    private BuildInfo() {}
}
JAVA

echo "· recursos (aapt2)"
"$BT/aapt2" compile --dir "$ROOT/android/res" -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/base.apk" -I "$PLATFORM" \
  --manifest "$ROOT/android/AndroidManifest.xml" \
  --min-sdk-version "$MIN_SDK" --target-sdk-version "$TARGET_SDK" \
  --version-code "$VERSION_CODE" --version-name "$VERSION_NAME" \
  -A "$OUT/assets" "$OUT/res.zip"

echo "· código (javac + d8)"
javac -Xlint:-options -source 11 -target 11 -encoding UTF-8 -classpath "$PLATFORM" -d "$OUT/classes" \
  "$ROOT"/android/src/com/forgex/cebolla/*.java "$OUT"/gen/com/forgex/cebolla/*.java
"$BT/d8" --release --min-api "$MIN_SDK" --lib "$PLATFORM" --output "$OUT/dex" $(find "$OUT/classes" -name '*.class')

echo "· empaquetado (zip + zipalign + apksigner)"
cp "$OUT/base.apk" "$OUT/unsigned.apk"
(cd "$OUT/dex" && zip -q -X "$OUT/unsigned.apk" classes.dex)
"$BT/zipalign" -P 16 -f 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"

if [[ ! -f "$KEYSTORE" ]]; then
  mkdir -p "$(dirname "$KEYSTORE")"
  keytool -genkeypair -keystore "$KEYSTORE" -storepass "$KS_PASS" -keypass "$KS_PASS" -alias "$KEY_ALIAS" \
    -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Proyecto Cebolla (pruebas)" >/dev/null 2>&1
  echo "  keystore de pruebas creado en $KEYSTORE (consérvalo para poder actualizar el APK instalado)"
fi
APK="$OUT/cebolla-$VERSION_NAME-$VERSION_CODE.apk"
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass "pass:$KS_PASS" --ks-key-alias "$KEY_ALIAS" \
  --out "$APK" "$OUT/aligned.apk"
"$BT/apksigner" verify "$APK"
echo "APK listo: $APK ($(du -h "$APK" | cut -f1))"

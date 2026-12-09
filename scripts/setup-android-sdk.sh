#!/usr/bin/env bash
# Descarga las piezas mínimas del SDK de Android (plataforma 35 + build-tools 35.0.0)
# desde dl.google.com, verificando el SHA-1 publicado en repository2-3.xml.
# No usa Gradle ni sdkmanager. Uso sujeto a la licencia del SDK de Android.
set -euo pipefail
SDK="${ANDROID_HOME:-$HOME/android-sdk}"
BASE="https://dl.google.com/android/repository"
fetch() { # <zip> <sha1> <destino relativo> <carpeta dentro del zip>
  local zip="$1" sha="$2" dest="$SDK/$3" inner="$4"
  if [[ -f "$dest/.ok" ]]; then return; fi
  local tmp; tmp="$(mktemp -d)"
  curl -fsSL --retry 3 -o "$tmp/$zip" "$BASE/$zip"
  echo "$sha  $tmp/$zip" | sha1sum -c --quiet -
  unzip -q "$tmp/$zip" -d "$tmp/x"
  rm -rf "$dest"; mkdir -p "$(dirname "$dest")"
  mv "$tmp/x/$inner" "$dest"
  touch "$dest/.ok"; rm -rf "$tmp"
  echo "instalado $3"
}
fetch platform-35_r02.zip 0bb560a90a7a2cbd0dd8348224d518b638fe7949 platforms/android-35 android-35
fetch build-tools_r35_linux.zip 2cfaa0bbb2336e9ec18ed3ecea84fa2e2af607bc build-tools/35.0.0 android-15
echo "SDK listo en $SDK"

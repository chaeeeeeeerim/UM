#!/bin/sh
# Compila o APK do Univerdroid sem Gradle:
# aapt2 -> javac -> d8 -> zipalign -> apksigner
# Reutiliza a toolchain e a chave de debug existentes em kaname-apk-space
# (nenhum keystore novo e criado neste projeto).
set -eu
cd "$(dirname "$0")"

TOOLS="$HOME/workspace/kaname-apk-space/tools"
JAVA_HOME="$TOOLS/jdk-17.0.21.1+2"
export JAVA_HOME
PATH="$JAVA_HOME/bin:$PATH"
BT="$TOOLS/android-sdk/build-tools/34.0.0"
ANDROID_JAR="$TOOLS/android-sdk/platforms/android-34/android.jar"
OUT="$PWD/build"
VERSION_CODE=2
VERSION_NAME=1.0.1

python3 tools/gerar-bundled.py

rm -rf "$OUT"
mkdir -p "$OUT/classes" "$OUT/dex"
"$BT/aapt2" compile --dir android/res -o "$OUT/compiled.zip"
"$BT/aapt2" link \
  -o "$OUT/unsigned.apk" \
  -I "$ANDROID_JAR" \
  --manifest android/AndroidManifest.xml \
  --version-code "$VERSION_CODE" \
  --version-name "$VERSION_NAME" \
  --min-sdk-version 26 \
  --target-sdk-version 34 \
  -A assets \
  "$OUT/compiled.zip"

javac -encoding UTF-8 -source 17 -target 17 -cp "$ANDROID_JAR" -d "$OUT/classes" \
  android/java/com/chaeeeeeeerim/univerdroid/MainActivity.java \
  android/java/com/chaeeeeeeerim/univerdroid/ApkProvider.java
"$BT/d8" --lib "$ANDROID_JAR" --min-api 26 --output "$OUT/dex" \
  "$OUT"/classes/com/chaeeeeeeerim/univerdroid/*.class

cp "$OUT/unsigned.apk" "$OUT/with-dex.apk"
cd "$OUT/dex" && zip -q "$OUT/with-dex.apk" classes.dex && cd - >/dev/null

"$BT/zipalign" -f 4 "$OUT/with-dex.apk" "$OUT/aligned.apk"
"$BT/apksigner" sign \
  --ks "$TOOLS/debug.keystore" \
  --ks-pass pass:android \
  --key-pass pass:android \
  --out "$OUT/Univerdroid.apk" \
  "$OUT/aligned.apk"

DEST="$HOME/workspace/your_files/univerdroid"
mkdir -p "$DEST"
cp "$OUT/Univerdroid.apk" "$DEST/Univerdroid.apk"
echo "APK pronto: $OUT/Univerdroid.apk (copia em $DEST/Univerdroid.apk)"
ls -l "$OUT/Univerdroid.apk"

#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")" && pwd)"
ANDROID_SDK="$HOME/android-sdk"
NDK_HOME="$ANDROID_SDK/ndk/27.0.12077973"
BUILD_TOOLS="$ANDROID_SDK/build-tools/34.0.0"
PLATFORM_JAR="$ANDROID_SDK/platforms/android-34/android.jar"

AAPT2="$BUILD_TOOLS/aapt2"
AAPT="$BUILD_TOOLS/aapt"
ZIPALIGN="$BUILD_TOOLS/zipalign"
APKSIGNER="$BUILD_TOOLS/apksigner"

OUT_DIR="$PROJECT_DIR/target/apk-build"
APK_NAME="harness-dashboard"

echo "==> Building Rust library for arm64..."
ANDROID_NDK_HOME="$NDK_HOME" cargo ndk -t arm64-v8a --platform 34 build --release --lib --features android

echo "==> Preparing APK structure..."
rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/lib/arm64-v8a"

# Copy the .so
cp "$PROJECT_DIR/target/aarch64-linux-android/release/libharness_dashboard.so" \
   "$OUT_DIR/lib/arm64-v8a/"

echo "==> Creating unaligned APK..."
# Use aapt to create the APK with manifest
cd "$OUT_DIR"
"$AAPT" package -f \
    -M "$PROJECT_DIR/android/AndroidManifest.xml" \
    -I "$PLATFORM_JAR" \
    -F "$OUT_DIR/${APK_NAME}-unaligned.apk"

# Add the native library
cd "$OUT_DIR"
# aapt add needs paths relative to current dir
"$AAPT" add "$OUT_DIR/${APK_NAME}-unaligned.apk" lib/arm64-v8a/libharness_dashboard.so

echo "==> Aligning APK..."
"$ZIPALIGN" -f 4 "$OUT_DIR/${APK_NAME}-unaligned.apk" "$OUT_DIR/${APK_NAME}-aligned.apk"

echo "==> Generating debug signing key..."
KEYSTORE="$OUT_DIR/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
    keytool -genkeypair \
        -keystore "$KEYSTORE" \
        -alias debug \
        -keyalg RSA \
        -keysize 2048 \
        -validity 10000 \
        -storepass android \
        -keypass android \
        -dname "CN=Debug,O=Harness,C=US"
fi

echo "==> Signing APK..."
"$APKSIGNER" sign \
    --ks "$KEYSTORE" \
    --ks-key-alias debug \
    --ks-pass pass:android \
    --key-pass pass:android \
    --out "$OUT_DIR/${APK_NAME}.apk" \
    "$OUT_DIR/${APK_NAME}-aligned.apk"

# Copy final APK to project root
cp "$OUT_DIR/${APK_NAME}.apk" "$PROJECT_DIR/${APK_NAME}.apk"

echo ""
echo "==> APK built: $PROJECT_DIR/${APK_NAME}.apk"
ls -lh "$PROJECT_DIR/${APK_NAME}.apk"

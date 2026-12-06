#!/usr/bin/env bash
# 用 repo secret 裡的 keystore 重新簽 APK。
# Flutter 預設的 release 設定是用 debug key 簽，這裡統一換成開發者自己的 key，
# 所以使用者不需要改 build.gradle。
#
# 需要的環境變數：ANDROID_KEYSTORE_BASE64、ANDROID_KEYSTORE_PASSWORD、ANDROID_KEY_ALIAS，
# 選填 ANDROID_KEY_PASSWORD（沒填就跟 keystore 密碼一樣）。
#
# 用法：sign-apk.sh <apk>
set -euo pipefail

apk=$1

if [[ -z "${ANDROID_KEYSTORE_BASE64:-}" ]]; then
  echo "::warning title=APK 用 debug key 簽名::沒有設定 ANDROID_KEYSTORE_BASE64。這個 APK 可以安裝，但之後換成正式 key 時用戶必須先移除舊版。設定方式見 docs 的「Android 簽名」。"
  exit 0
fi
: "${ANDROID_KEYSTORE_PASSWORD:?缺少 ANDROID_KEYSTORE_PASSWORD}"
: "${ANDROID_KEY_ALIAS:?缺少 ANDROID_KEY_ALIAS}"
export ANDROID_KEY_PASSWORD="${ANDROID_KEY_PASSWORD:-$ANDROID_KEYSTORE_PASSWORD}"

build_tools=$(ls -d "${ANDROID_HOME:-$ANDROID_SDK_ROOT}"/build-tools/* | sort -V | tail -n 1)
keystore="${RUNNER_TEMP:-/tmp}/release.jks"
printf '%s' "$ANDROID_KEYSTORE_BASE64" | base64 --decode > "$keystore"
trap 'rm -f "$keystore"' EXIT

"$build_tools/apksigner" sign \
  --ks "$keystore" \
  --ks-pass env:ANDROID_KEYSTORE_PASSWORD \
  --ks-key-alias "$ANDROID_KEY_ALIAS" \
  --key-pass env:ANDROID_KEY_PASSWORD \
  "$apk"
"$build_tools/apksigner" verify --print-certs "$apk" | head -n 3

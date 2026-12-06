#!/usr/bin/env bash
# 組出「Use this template」用的 repo：新建一個乾淨的 Flutter 專案，
# 放進範例 app 的程式碼與 template-repo/ 底下的 OpenShip 設定。
# 產出的資料夾推到 GitHub 的 openship-template repo，並在設定裡勾選 Template repository。
#
# 用法：build-template.sh <輸出資料夾>
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
out=${1:?請指定輸出資料夾}

if [[ -e "$out" && -n "$(ls -A "$out" 2>/dev/null)" ]]; then
  echo "$out 不是空的，為了避免覆蓋請換一個資料夾" >&2
  exit 1
fi
mkdir -p "$out"

flutter create --org com.example --project-name myapp --platforms android,ios,web "$out" >/dev/null

# 範例 app 的程式碼與測試（不含原生專案設定，那些由 flutter create 產生，bundle id 才會一致）
rm -rf "$out/lib" "$out/test"
cp -R "$here/examples/flutter-hello/lib" "$out/lib"
cp -R "$here/examples/flutter-hello/test" "$out/test"
sed -i.bak 's#package:flutter_hello/#package:myapp/#g' "$out"/test/*.dart && rm -f "$out"/test/*.bak

# OpenShip 設定、workflow 與說明
cp -R "$here/template-repo/." "$out/"

(cd "$out" && flutter pub get >/dev/null && flutter test)
echo "已產生 template：$out"

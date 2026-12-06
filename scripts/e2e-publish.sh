#!/usr/bin/env bash
# 在本機模擬 release.yml 的 publish 步驟（不需要真的編譯 app）：
# 用假的 APK／IPA 連續發布兩版，檢查 apps.json 的歷史紀錄、site.json 與下載頁輸出。
# CI 也跑這支，確保 CLI 與下載頁範本對得上。
#
# 用法：e2e-publish.sh [openship 執行檔]
set -euo pipefail

here=$(cd "$(dirname "$0")/.." && pwd)
bin=${1:-$here/target/debug/openship}
[[ -f "$bin" || ! -f "$bin.exe" ]] || bin="$bin.exe"
bin=$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$here/examples/flutter-hello"
site_url="https://example.github.io/hello"
repo_url="https://github.com/example/hello"

fail() { echo "✘ $*" >&2; exit 1; }
json() { node -e "const d=require(process.argv[1]); console.log($2)" "$1"; }

publish() {
  local tag=$1 version build
  read -r version build < <(cd "$app" && "$bin" version --tag "$tag" | tr '+' ' ')
  head -c 2048 /dev/urandom > "$work/app.ipa"
  echo "- $tag 的更新" > "$work/notes.md"
  local dl="$repo_url/releases/download/$tag"
  (cd "$app" && "$bin" source --version "$version" --build "$build" \
    --ipa "$work/app.ipa" --ipa-url "$dl/hello-$version.ipa" \
    --site-url "$site_url" --previous "$work/site/apps.json" \
    --notes-file "$work/notes.md" --out "$work/site/apps.json")
  (cd "$app" && "$bin" site --version "$version" --site-url "$site_url" --repo-url "$repo_url" \
    --commit 0123456789abcdef --apk-url "$dl/hello-$version.apk" --ipa-url "$dl/hello-$version.ipa" \
    --source "$work/site/apps.json" --notes-file "$work/notes.md" \
    --assets-out "$work/site/assets" --out "$work/site.json")
}

publish v1.0.0
publish v1.1.0

[[ $(json "$work/site/apps.json" 'd.apps[0].versions.map(v=>v.version).join(",")') == "1.1.0,1.0.0" ]] || fail "apps.json 歷史版本不對"
[[ $(json "$work/site/apps.json" 'd.apps[0].size') == 2048 ]] || fail "IPA 大小不對"
[[ $(json "$work/site/apps.json" 'd.apps[0].bundleIdentifier') == "dev.openship.flutterHello" ]] || fail "bundle id 不對"
[[ $(json "$work/site.json" 'd.history.length') == 2 ]] || fail "site.json 歷史版本不對"
[[ -f "$work/site/assets/web-icons-Icon-512.png" ]] || fail "圖示沒有複製"

cd "$here/site-template"
[[ -d node_modules ]] || npm ci
OPENSHIP_SITE_JSON="$work/site.json" OPENSHIP_SITE_URL="$site_url" OPENSHIP_BASE=/hello/ npm run build >/dev/null
grep -q 'v1.1.0' dist/index.html || fail "下載頁沒有最新版本"
grep -q 'sidestore://source?url=https%3A%2F%2Fexample.github.io%2Fhello%2Fapps.json' dist/index.html || fail "下載頁沒有 SideStore 連結"

echo "✔ 模擬發布兩版成功：apps.json、site.json、下載頁都正確"

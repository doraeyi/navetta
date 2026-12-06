#!/usr/bin/env bash
# 算出下載頁（GitHub Pages）的網址與路徑前綴，寫進 $GITHUB_OUTPUT。
#
# 用法：site-paths.sh <owner/repo> [自訂網址]
#   doraeyi/hello              → https://doraeyi.github.io/hello，前綴 /hello/
#   doraeyi/doraeyi.github.io  → https://doraeyi.github.io，前綴 /
#   自訂網址 https://app.example.com → 前綴 /
set -euo pipefail

repository=$1
custom=${2:-}
owner=${repository%%/*}
name=${repository#*/}
owner_lc=$(printf '%s' "$owner" | tr '[:upper:]' '[:lower:]')
name_lc=$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')

if [[ -n "$custom" ]]; then
  site_url=${custom%/}
  path=$(printf '%s' "$site_url" | sed -E 's#^[a-z]+://[^/]+##')
  prefix="${path%/}/"
elif [[ "$name_lc" == "$owner_lc.github.io" ]]; then
  site_url="https://$owner_lc.github.io"
  prefix="/"
else
  site_url="https://$owner_lc.github.io/$name"
  prefix="/$name/"
fi

echo "site_url=$site_url"
echo "prefix=$prefix"
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
  {
    echo "site_url=$site_url"
    echo "prefix=$prefix"
  } >> "$GITHUB_OUTPUT"
fi

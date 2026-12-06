#!/usr/bin/env bash
# 在 GitHub Actions runner 上準備 openship CLI。
# 先試著下載 openship release 裡預先編好的執行檔；沒有的話從原始碼編譯。
#
# 用法：install-cli.sh <openship 原始碼目錄> <owner/repo> <ref>
set -euo pipefail

src_dir=$1
repo=$2
ref=$3
bin_dir="${RUNNER_TEMP:-/tmp}/openship-bin"
mkdir -p "$bin_dir"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) asset=openship-x86_64-unknown-linux-gnu.tar.gz ;;
  Darwin-arm64) asset=openship-aarch64-apple-darwin.tar.gz ;;
  Darwin-x86_64) asset=openship-x86_64-apple-darwin.tar.gz ;;
  *) asset="" ;;
esac

downloaded=false
release_tag=$ref
# @v0 這種主版本 tag 沒有自己的 release，找同一主版最新的 release（v0 永遠指向它）
if [[ "$ref" =~ ^v[0-9]+$ ]] && command -v gh >/dev/null; then
  release_tag=$(gh release list --repo "$repo" --exclude-drafts --json tagName \
    --jq "[.[] | select(.tagName | startswith(\"$ref.\"))][0].tagName // \"\"" 2>/dev/null || true)
fi
if [[ -n "$asset" && "$release_tag" == v* ]] && command -v gh >/dev/null; then
  if gh release download "$release_tag" --repo "$repo" --pattern "$asset" --dir "${RUNNER_TEMP:-/tmp}" --clobber 2>/dev/null; then
    tar -xzf "${RUNNER_TEMP:-/tmp}/$asset" -C "$bin_dir"
    downloaded=true
  fi
fi

if [[ "$downloaded" != true ]]; then
  echo "沒有預先編好的 openship（${ref}），改從原始碼編譯"
  cargo build --release --locked -p openship --manifest-path "$src_dir/Cargo.toml"
  cp "$src_dir/target/release/openship" "$bin_dir/"
fi

chmod +x "$bin_dir/openship"
if [[ -n "${GITHUB_PATH:-}" ]]; then
  echo "$bin_dir" >> "$GITHUB_PATH"
fi
"$bin_dir/openship" --version

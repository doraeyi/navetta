# OpenShip

**用 Windows 寫一份 Flutter 程式碼，推一次 tag，同時發布 Android、iOS 與網頁版。**
不需要 Mac，也不需要先付 Apple 每年 99 美元。

```bash
git tag v1.0.0 && git push origin v1.0.0
```

約 15 分鐘後你會得到：

| | 產出 |
| --- | --- |
| Android | 簽好名的 APK（GitHub Release） |
| iOS | 未簽名 IPA ＋ SideStore／AltStore 來源（`apps.json`），用戶用自己的 Apple ID 在手機上簽名 |
| Web | PWA，給不想側載的 iPhone 用戶 |
| 下載頁 | 依手機自動顯示下載方式，桌機顯示 QR code（GitHub Pages） |

## 怎麼運作

```
開發者推 tag
  └─ GitHub Actions（公開 repo 免費）
       ├─ ubuntu：flutter build apk → apksigner 簽名
       ├─ macOS ：flutter build ios --no-codesign → 打包 IPA
       ├─ ubuntu：flutter build web → PWA
       └─ publish：GitHub Release ＋ apps.json ＋ 下載頁 → GitHub Pages
用戶
  ├─ Android：下載頁 → 安裝 APK
  ├─ iPhone：OpenShip 安裝精靈（只要第一次）→ SideStore 加入來源 → 自動收到更新
  └─ 其他：開網頁版
```

簽名是 iOS 唯一的硬限制：沒有 Apple 簽過的 IPA 無法執行。OpenShip 讓簽名變簡單，但不讓它消失。它把簽名交給每位用戶手機上的 [SideStore](https://github.com/SideStore/SideStore)，自己只做串接。

## 開始使用

- **開發者**：[第一次發布](docs/src/pages/zh-TW/dev/getting-started.md)
- **iPhone 用戶**：[安裝 SideStore](docs/src/pages/zh-TW/user/install-sidestore.md)
- English: [documentation](docs/src/pages/en/index.md)

在自己的 repo 引用可重用 workflow：

```yaml
on:
  push:
    tags: ["v*"]
permissions:
  contents: write
  pages: write
  id-token: write
jobs:
  release:
    uses: doraeyi/openship/.github/workflows/release.yml@v0
    secrets: inherit
```

## Repo 結構

```
openship/
├─ .github/workflows/      # release.yml（給使用者引用）、ci、docs、release-tools
├─ crates/openship-core/   # 共用核心：設定檔、版本同步、source 產生器、usbmuxd、配對檔
├─ cli/                    # openship CLI：validate / version / source / site / devices / pair / dev / doctor
├─ installer/              # Tauri Windows 安裝精靈
├─ site-template/          # 下載頁範本（Astro）
├─ docs/                   # 中英文文件站（Astro）
├─ examples/flutter-hello/ # 範例 app，CI 用它跑完整發布流程
├─ template-repo/          # 「Use this template」的 OpenShip 設定
└─ scripts/                # workflow 用的腳本、組 template、本機模擬發布
```

## CLI

```
openship init        建立 openship.yaml
openship validate    檢查設定檔、圖示，以及 bundle id 是否跟原生專案一致
openship version     從 tag 算出版本與 build number，--sync 寫進 Flutter 專案
openship source      產生 SideStore／AltStore source（保留歷史版本）
openship site        產生下載頁資料並複製圖示、截圖
openship devices     列出 USB 連接的 iPhone
openship pair        產生 SideStore 配對檔
openship dev ios     （實驗性）在 Windows 上編譯並裝到 iPhone，包裝 xcross／xtool
openship doctor      檢查本機開發環境
```

## 開發

```bash
cargo test --workspace                 # Rust（core、CLI、安裝精靈）
(cd site-template && npm ci && npm test)
(cd installer && npm ci && npm test)
(cd examples/flutter-hello && flutter test)
bash scripts/e2e-publish.sh            # 用假的 IPA 模擬發布兩版，檢查 apps.json 與下載頁
```

安裝精靈：`cd installer && npm run tauri dev`。

## 原則

只用 Apple 與 Google 允許的機制，不碰帳密，不散佈別人的檔案。

- 不保存、代理或轉送任何人的 Apple ID 帳密
- 不使用企業憑證、系統漏洞或越獄
- 不在 repo 或安裝程式中打包 Xcode、iOS SDK、Apple 韌體
- 不提供集中式「商店」：每個 app 由它的開發者負責，下載頁會顯示原始碼與 commit

## 參與

歡迎貢獻。適合第一次參與的題目會標記 `good first issue`，例如文件翻譯、下載頁樣式。

## 授權

[Apache License 2.0](LICENSE)

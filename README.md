# OpenShip

[![CI](https://github.com/doraeyi/openship/actions/workflows/ci.yml/badge.svg)](https://github.com/doraeyi/openship/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/doraeyi/openship)](https://github.com/doraeyi/openship/releases/latest)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Docs](https://img.shields.io/badge/docs-zh--TW%20%7C%20en-informational)](https://doraeyi.github.io/openship/zh-TW/)

OpenShip 讓你在 Windows 上用一份 Flutter 程式碼，推一個 Git tag，就同時發布 Android、iOS 與網頁版，並自動產生一個下載頁。過程中不需要 Mac，也不需要 Apple Developer Program（每年 99 美元）。

> **狀態：v0.1，早期版本。** 發布流程已在 CI 上用範例 app 完整編譯過，但還沒有在大量真實專案與裝置上驗證。歡迎試用並回報問題。

文件：[繁體中文](https://doraeyi.github.io/openship/zh-TW/) · [English](https://doraeyi.github.io/openship/en/)

---

## 功能

推一個 tag（例如 `v1.0.0`）後，GitHub Actions 會在約 15 分鐘內產出：

| 平台 | 產出 | 用戶怎麼安裝 |
| --- | --- | --- |
| Android | 簽好名的 APK | 從下載頁直接安裝 |
| iOS | 未簽名 IPA，加上 app 來源（`apps.json`，SideStore／AltStore 也能讀） | 用 OpenShip 安裝精靈以自己的 Apple ID 簽名安裝，到期前自動續簽並更新 |
| Web | PWA | 瀏覽器開啟，或加到主畫面 |
| 下載頁 | 架在 GitHub Pages 的靜態網站 | 依裝置自動顯示對應的下載方式，桌機顯示 QR code |

其他特色：

- **版本號自動同步**：tag 的版本會寫進 `pubspec.yaml`、`Info.plist` 與 `build.gradle`，build number 由版本號推算。
- **保留歷史版本**：`apps.json` 與下載頁會列出過去的版本與更新說明。
- **發布前檢查**：`openship validate` 會比對設定檔與原生專案的 bundle id，避免用戶收不到更新。
- **iPhone 用戶的安裝精靈**：接上 iPhone、登入 Apple ID、貼上下載頁網址，就把 app 直接裝進手機。手機上不必裝 SideStore 或 VPN。
- **自動續簽**：精靈常駐在 Windows 右下角，iPhone 跟電腦連同一個 Wi‑Fi 時，在 7 天到期前自動重新簽名，開發者發新版也會一起更新。
- **簽名到期提醒**：範例 app 內建簽名到期前的提醒畫面。

## 運作方式

```
開發者推 tag
  └─ GitHub Actions（公開 repo 免費）
       ├─ ubuntu：flutter build apk → apksigner 簽名
       ├─ macOS ：flutter build ios --no-codesign → 打包 IPA
       ├─ ubuntu：flutter build web → PWA
       └─ publish：GitHub Release ＋ apps.json ＋ 下載頁 → GitHub Pages

用戶
  ├─ Android：下載頁 → 安裝 APK
  ├─ iPhone ：OpenShip 安裝精靈接線安裝一次 → 之後同一個 Wi‑Fi 下自動續簽、自動更新
  └─ 其他   ：開啟網頁版
```

沒有經過 Apple 簽名的 IPA 無法在 iPhone 上執行，這是 iOS 唯一無法繞過的限制。OpenShip 讓每位用戶在自己的 Windows 電腦上，用自己的免費 Apple ID 簽名，並由安裝精靈在到期前自動續簽。已經在用 [SideStore](https://github.com/SideStore/SideStore) 的人，也可以直接加入同一個來源。

## 快速開始

### 需要準備

- Windows（macOS、Linux 也可以），裝好 [Flutter](https://docs.flutter.dev/get-started/install) 與 Git
- **公開**的 GitHub repo：公開 repo 才能免費使用 macOS runner 編譯 iOS
- repo 的 **Settings → Pages → Source** 設為 **GitHub Actions**，並在 **Settings → Environments → github-pages** 允許 `v*` tag 部署（GitHub 預設只允許預設分支，詳見[第一次發布](https://doraeyi.github.io/openship/zh-TW/dev/getting-started/)）

### 1. 加入 workflow

在你的 Flutter 專案新增 `.github/workflows/release.yml`：

```yaml
name: Release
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

`@v0` 會自動使用 0.x 的最新版本。想固定版本可以改成 `@v0.1.2`。

### 2. 建立設定檔

在專案根目錄建立 `openship.yaml`，可以用 `openship init` 產生，或參考 [`template-repo/openship.yaml`](template-repo/openship.yaml)：

```yaml
app:
  name: My App
  bundle_id: com.example.myapp        # 必須跟 iOS 專案一致
  android_package: com.example.myapp  # 必須跟 Android applicationId 一致
  developer: Your Name
  description: |
    這個 app 在做什麼。
  icon: web/icons/Icon-512.png

platforms: [android, ios, web]
```

完整欄位說明見 [openship.yaml 設定](https://doraeyi.github.io/openship/zh-TW/dev/configuration/)。

### 3. 發布

```bash
git tag v1.0.0
git push origin v1.0.0
```

完成後：

| 產出 | 位置 |
| --- | --- |
| APK、IPA | GitHub Release `v1.0.0` |
| 下載頁 | `https://<帳號>.github.io/<repo>/` |
| SideStore 來源 | `https://<帳號>.github.io/<repo>/apps.json` |
| 網頁版 | `https://<帳號>.github.io/<repo>/app/` |

詳細步驟見 [開發者：第一次發布](https://doraeyi.github.io/openship/zh-TW/dev/getting-started/)。

### Android 簽名（建議）

在 repo 的 **Settings → Secrets and variables → Actions** 加入下列 secrets，APK 就會用你的正式 key 簽名：

| Secret | 內容 |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | keystore 檔案的 base64 |
| `ANDROID_KEYSTORE_PASSWORD` | keystore 密碼 |
| `ANDROID_KEY_ALIAS` | key 的別名 |
| `ANDROID_KEY_PASSWORD` | key 密碼（與 keystore 密碼相同時可省略） |

沒有設定也能發布，但會使用 debug key。之後改用正式 key 時，用戶必須先移除舊版才能安裝。做法見 [Android 簽名](https://doraeyi.github.io/openship/zh-TW/dev/android-signing/)。

## 下載

到 [Releases](https://github.com/doraeyi/openship/releases/latest) 下載：

| 檔案 | 用途 |
| --- | --- |
| `OpenShip.Installer_<版本>_x64-setup.exe` | Windows 安裝精靈，給 iPhone 用戶安裝 app 並自動續簽（0.1.5 起會自動更新） |
| `latest.json` | 安裝精靈檢查自動更新用的版本資訊 |
| `openship-x86_64-pc-windows-msvc.zip` | Windows 版 CLI |
| `openship-aarch64-apple-darwin.tar.gz` | macOS（Apple Silicon）版 CLI |
| `openship-x86_64-apple-darwin.tar.gz` | macOS（Intel）版 CLI |
| `openship-x86_64-unknown-linux-gnu.tar.gz` | Linux 版 CLI |

CLI 是單一執行檔，解壓後放到 `PATH` 中的資料夾即可。發布流程在 CI 上會自動下載 CLI，開發者只在本機檢查時才需要安裝。

## CLI

| 指令 | 說明 |
| --- | --- |
| `openship init` | 建立 `openship.yaml` |
| `openship validate` | 檢查設定檔、圖示，以及 bundle id 是否與原生專案一致 |
| `openship version` | 從 tag 算出版本與 build number；`--sync` 寫進 Flutter 專案 |
| `openship source` | 產生 SideStore／AltStore 來源，保留歷史版本 |
| `openship site` | 產生下載頁資料，並複製圖示與截圖 |
| `openship devices` | 列出以 USB 連接的 iPhone |
| `openship pair` | 產生 SideStore 配對檔 |
| `openship dev ios` | （實驗性）在 Windows 上編譯並安裝到 iPhone，包裝 [xcross](https://github.com/arxdeus/xcross) 或 [xtool](https://github.com/xtool-org/xtool) |
| `openship doctor` | 檢查本機開發環境 |

## 限制

以下是 iOS 側載本身的限制，不是 OpenShip 能解除的：

- 免費 Apple ID 簽名的 app **7 天後到期**。安裝精靈會自動續簽，但需要電腦開著、iPhone 在 7 天內至少有一次跟電腦連同一個 Wi‑Fi（或接上 USB）。
- 免費 Apple ID 同時最多裝 **3 個**自簽 app。
- 需要一台 Windows 電腦。沒有的用戶可以改用網頁版。
- 發布 iOS 需要 macOS runner，因此 repo 必須公開才能免費使用。

## Repo 結構

```
openship/
├─ .github/workflows/      # release.yml（給使用者引用）、ci、docs、release-tools
├─ crates/openship-core/   # 共用核心：設定檔、版本同步、source 產生、usbmuxd、配對檔
├─ cli/                    # openship CLI
├─ installer/              # Windows 安裝精靈（Tauri 2）
├─ site-template/          # 下載頁範本（Astro）
├─ docs/                   # 中英文文件站（Astro）
├─ examples/flutter-hello/ # 範例 app，CI 用它跑完整發布流程
├─ template-repo/          # 新專案範本的 OpenShip 設定
└─ scripts/                # workflow 用的腳本、組範本、本機模擬發布
```

## 開發

需要 Rust（stable）、Node.js 22 與 Flutter。

```bash
cargo test --workspace                     # Rust：core、CLI、安裝精靈
(cd site-template && npm ci && npm test)   # 下載頁
(cd installer && npm ci && npm test)       # 安裝精靈前端
(cd examples/flutter-hello && flutter test)
bash scripts/e2e-publish.sh                # 用假的 IPA 模擬連續發布兩版，檢查 apps.json 與下載頁
```

啟動安裝精靈：`cd installer && npm run tauri dev`。

安裝精靈的自動更新檔用 `TAURI_SIGNING_PRIVATE_KEY` 簽章，私鑰只放在 GitHub Secrets；本機執行 `npm run tauri build` 時要先設定這兩個環境變數（`TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`），平常開發用 `tauri dev` 不需要。

發布 OpenShip 本身：先改 `Cargo.toml` 的 `version`，再推同名的 tag（例如 `v0.1.3`）。CI 會檢查兩者是否一致，編譯各平台的 CLI 與安裝精靈，並更新 `v0` tag。

## 原則

OpenShip 只使用 Apple 與 Google 允許的機制：

- 不保存、代理或轉送任何人的 Apple ID 帳號密碼：安裝精靈在用戶自己的電腦上直接向 Apple 登入，不經過任何 OpenShip 伺服器
- 不使用企業憑證、系統漏洞或越獄
- 不在 repo 或安裝程式中打包 Xcode、iOS SDK 或 Apple 韌體
- 不提供集中式的商店：每個 app 由它的開發者負責，下載頁會顯示原始碼與 commit

## 致謝

安裝精靈的簽名與安裝流程參考 [iloader](https://github.com/nab138/iloader)，並使用 [isideload](https://github.com/nab138/isideload) 與 [idevice](https://github.com/jkcoxson/idevice)，皆為 MIT 授權。

## 參與貢獻

歡迎提出 issue 與 pull request。適合第一次參與的題目會標記 `good first issue`，例如文件翻譯與下載頁樣式。送出 PR 前請先跑過上面的測試。

## 授權

[Apache License 2.0](LICENSE)

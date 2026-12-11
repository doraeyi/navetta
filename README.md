<p align="center">
  <img src="installer/icon.svg" alt="Navetta" width="112" />
</p>

<h1 align="center">Navetta</h1>

<p align="center">
  <strong>寫完就上架。iPhone、Android、網頁一次發布，簽名憑證只留在你自己手上。</strong><br />
  沒有 Mac、不付 Apple 年費，推一個 Git tag，App 就送到每個使用者手上，之後自動續簽、自動更新。
</p>

<p align="center">
  <a href="https://github.com/doraeyi/navetta/actions/workflows/ci.yml"><img src="https://github.com/doraeyi/navetta/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/doraeyi/navetta/releases/latest"><img src="https://img.shields.io/github/v/release/doraeyi/navetta" alt="Release" /></a>
  <a href="https://pub.dev/packages/navetta_update"><img src="https://img.shields.io/pub/v/navetta_update?label=navetta_update" alt="pub.dev" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue" alt="License" /></a>
  <a href="https://doraeyi.github.io/navetta/zh-TW/"><img src="https://img.shields.io/badge/docs-zh--TW%20%7C%20en-informational" alt="Docs" /></a>
</p>

<p align="center">
  <strong>繁體中文</strong> · <a href="README.en.md">English</a> · 文件：<a href="https://doraeyi.github.io/navetta/zh-TW/">繁體中文</a> · <a href="https://doraeyi.github.io/navetta/en/">English</a>
</p>

> **狀態：v0.4，早期版本。** 發布流程已在 CI 上用範例 app 完整編譯過，iPhone 安裝、開發者簽名與網頁更新都已在真機上實測。歡迎試用並回報問題。

---

## 寫 App 變快了，上架還是很慢

有了 AI，一個人幾天就能寫出一個 App。卡住的變成後面那段：Android 要簽名、iOS 要 Mac 和每年 99 美元、IPA 要簽名、要做下載頁、免費簽名 7 天就過期、使用者不知道怎麼更新。

Navetta 把這一段整個接起來：從推一個 tag，到 App 出現在使用者的手機上，再到每週自動續簽和更新。

## 名字的由來

**Navetta** 唸作「娜薇塔」（na-VET-ta），是義大利文，有兩個意思：

- **接駁船**：在威尼斯，運河就是街道。沒有人需要自己會開船，水上接駁船照著時刻表，每天準時把人和貨送到對岸。
- **織布機的梭子**：在經線之間來回穿梭，把一根根線織成一塊布。

這兩個意思就是 Navetta 在做的事。你不用自己學會簽名、憑證、打包這一整套開船的本事，推一個 tag，Navetta 就照固定的航線把每一版送到 iPhone、Android 和瀏覽器上；之後每 7 天再來回一趟續簽，像梭子一樣在你和使用者之間來回，把兩邊接在一起。

## 為什麼用 Navetta

### 🚀 從部署到上架，一個 tag

推一個 `v1.0.0`，約 15 分鐘後就有簽好名的 Android APK、iOS IPA、網頁版（PWA），以及一個依手機自動切換下載方式的下載頁。全部跑在 GitHub Actions 上，公開 repo 免費，不用架伺服器，也不用 Mac。

### 🔐 簽名憑證和帳號只留在你的電腦

簽名是發布 App 最敏感的一環，Navetta 的做法是**不讓任何東西離開你的電腦**：

- **Apple ID 直接向 Apple 登入**，不經過任何 Navetta 伺服器；勾選「記住帳號」時，密碼只存在 Windows 認證管理員。
- **唯一用到的外部服務是登入輔助伺服器（anisette）**：Apple 登入時要一份裝置識別資料，安裝精靈向 SideStore 等社群架設的公開伺服器取得。這些伺服器拿不到 Apple ID 和密碼，但它們全部連不上時會暫時無法登入。
- **iOS 簽名憑證在你自己的電腦上產生和使用**，私鑰不會上傳到雲端或任何第三方。
- **Android 簽名金鑰放在你自己 repo 的 GitHub Secrets**，只在你的 Actions 裡使用。
- **安裝精靈的自動更新有數位簽章**，安裝前用內建公鑰驗證，確認真的是 Navetta 發的。
- 不使用企業憑證、系統漏洞或越獄，只用 Apple 與 Google 允許的機制。
- 不打包 Xcode、iOS SDK 或 Apple 韌體，也沒有集中式的商店：每個 App 由它的開發者負責，下載頁會連到原始碼與 commit。

### ✍️ iOS IPA 簽名，兩種方式任選

- **使用者自己簽**：Windows 安裝精靈讓每位使用者用**自己的免費 Apple ID** 簽名，接上 USB、登入、按安裝，大約 5 分鐘。手機上只有你的 App，不必另外裝 SideStore、AltStore 或 VPN。
- **開發者簽名站**：由你的電腦每週簽好。每支 iPhone 第一次接線安裝一次，之後使用者在下載頁按一下就更新，**不需要自己的電腦和 Apple ID**。這是用免費 Apple ID 幫別人簽名，不是 Apple 設計的用途，適合同學、社團、小團隊這種小範圍使用；人多或要長期穩定，請改用付費帳號的 TestFlight。做法見[開發者簽名模式](https://doraeyi.github.io/navetta/zh-TW/dev/developer-signing/)。

### 🔄 到期前自動續簽、自動更新

免費簽名每 7 天過期，這是大多數人放棄側載的原因。Navetta 會在背景處理：

- iPhone 跟電腦連同一個 Wi‑Fi 時，**到期前自動重新簽名**；開發者發新版時，續簽順便更新
- 簽名站在第 5 天自動重簽，發新版時也自動重簽
- 「我的 App」頁面顯示每個 App 還剩幾天，快到期會跳通知

### ❓ 常見誤解

- **「只能裝在自己的手機上？」** 看用哪種方式。使用者自己簽時，每個人用自己的 Apple ID 裝在自己的 iPhone；用開發者簽名站，你可以幫同學、朋友簽，他們不需要電腦和 Apple ID。
- **「離開家裡的網路，App 就不能用？」** 不會。App 簽好之後在哪裡都能開，跟網路無關，只有續簽時才需要連線：
  - 使用者自己簽：7 天內回到跟電腦同一個 Wi‑Fi（或接 USB）一次就好，簽名滿 5 天就會開始自動續簽。
  - 開發者簽名站：使用者在任何網路都能從下載頁更新，只要你的電腦每 7 天至少開機連網一次。
- **「超過 7 天沒續簽，資料就沒了？」** 不會。App 只是暫時打不開，資料還在，續簽之後就恢復。

### 📦 App 內更新套件 `navetta_update`

Flutter App 加一行就能在 App 裡提醒更新：簽名站重簽好或有新版時跳出卡片，使用者按「更新」直接安裝，不用再回下載頁。

```sh
flutter pub add navetta_update
```

做法見 [App 內更新提醒](https://doraeyi.github.io/navetta/zh-TW/dev/in-app-update/)。不想接也沒關係，下載頁和簽名站照常運作。

### 和其他做法比較

| | App Store／TestFlight | SideStore／AltStore | **Navetta** |
| --- | --- | --- | --- |
| 開發者費用 | 每年 99 美元 | 免費 | **免費** |
| 開發者需要 Mac | 要 | 看情況 | **不用** |
| 手機上要裝的東西 | 只有 App | SideStore＋VPN App | **只有 App** |
| 7 天續簽 | 不需要 | 使用者自己開 SideStore 重新整理 | **電腦自動續簽** |
| 簽名憑證放在哪 | Apple | 使用者手機 | **你自己的電腦** |
| App 內提醒更新 | 系統處理 | 沒有 | **`navetta_update` 套件** |
| Android、網頁版、下載頁 | 要另外處理 | 不包含 | **一起產生** |

## 功能

推一個 tag（例如 `v1.0.0`）後，GitHub Actions 會在約 15 分鐘內產出：

| 平台 | 產出 | 用戶怎麼安裝 |
| --- | --- | --- |
| Android | 簽好名的 APK | 從下載頁直接安裝 |
| iOS | 未簽名 IPA，加上 app 來源（`apps.json`，SideStore／AltStore 也能讀） | 用 Navetta 安裝精靈以自己的 Apple ID 簽名安裝，到期前自動續簽並更新 |
| Web | PWA | 瀏覽器開啟，或加到主畫面 |
| 下載頁 | 架在 GitHub Pages 的靜態網站 | 依裝置自動顯示對應的下載方式，桌機顯示 QR code |

其他特色：

- **版本號自動同步**：tag 的版本會寫進 `pubspec.yaml`、`Info.plist` 與 `build.gradle`，build number 由版本號推算。
- **保留歷史版本**：`apps.json` 與下載頁會列出過去的版本與更新說明。
- **發布前檢查**：`navetta validate` 會比對設定檔與原生專案的 bundle id，避免用戶收不到更新。
- **簽名到期提醒**：範例 app 內建簽名到期前的提醒畫面。
- **中英雙語**：下載頁依 `navetta.yaml` 的語言顯示繁體中文或英文，文件站兩種語言都有，安裝精靈跟著 Windows 的顯示語言（可以在「設定」切換）。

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
  ├─ iPhone ：Navetta 安裝精靈接線安裝一次 → 之後同一個 Wi‑Fi 下自動續簽、自動更新
  └─ 其他   ：開啟網頁版
```

沒有經過 Apple 簽名的 IPA 無法在 iPhone 上執行，這是 iOS 唯一無法繞過的限制。Navetta 讓每位用戶在自己的 Windows 電腦上，用自己的免費 Apple ID 簽名，並由安裝精靈在到期前自動續簽。已經在用 [SideStore](https://github.com/SideStore/SideStore) 的人，也可以直接加入同一個來源。

## 快速開始

### 需要準備

- Windows（macOS、Linux 也可以），裝好 [Flutter](https://docs.flutter.dev/get-started/install) 與 Git
- **公開**的 GitHub repo：公開 repo 才能免費使用 macOS runner 編譯 iOS
- repo 的 **Settings → Pages → Source** 設為 **GitHub Actions**，並在 **Settings → Environments → github-pages** 允許 `v*` tag 部署（GitHub 預設只允許預設分支，詳見[第一次發布](https://doraeyi.github.io/navetta/zh-TW/dev/getting-started/)）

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
    uses: doraeyi/navetta/.github/workflows/release.yml@v0
    secrets: inherit
```

`@v0` 會自動使用 0.x 的最新版本。想固定版本可以改成 `@v0.1.2`。

### 2. 建立設定檔

在專案根目錄建立 `navetta.yaml`，可以用 `navetta init` 產生，或參考 [`template-repo/navetta.yaml`](template-repo/navetta.yaml)：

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

完整欄位說明見 [navetta.yaml 設定](https://doraeyi.github.io/navetta/zh-TW/dev/configuration/)。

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
| app 來源 | `https://<帳號>.github.io/<repo>/apps.json` |
| 網頁版 | `https://<帳號>.github.io/<repo>/app/` |

詳細步驟見 [開發者：第一次發布](https://doraeyi.github.io/navetta/zh-TW/dev/getting-started/)。

### Android 簽名（建議）

在 repo 的 **Settings → Secrets and variables → Actions** 加入下列 secrets，APK 就會用你的正式 key 簽名：

| Secret | 內容 |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | keystore 檔案的 base64 |
| `ANDROID_KEYSTORE_PASSWORD` | keystore 密碼 |
| `ANDROID_KEY_ALIAS` | key 的別名 |
| `ANDROID_KEY_PASSWORD` | key 密碼（與 keystore 密碼相同時可省略） |

沒有設定也能發布，但會使用 debug key。之後改用正式 key 時，用戶必須先移除舊版才能安裝。做法見 [Android 簽名](https://doraeyi.github.io/navetta/zh-TW/dev/android-signing/)。

## 下載

到 [Releases](https://github.com/doraeyi/navetta/releases/latest) 下載：

| 檔案 | 用途 |
| --- | --- |
| `Navetta_<版本>_x64-setup.exe` | Windows 安裝精靈，給 iPhone 用戶安裝 app 並自動續簽（0.1.5 起會自動更新）。第一次執行若出現「Windows 已保護您的電腦」，按「其他資訊」→「仍要執行」 |
| `latest.json` | 安裝精靈檢查自動更新用的版本資訊 |
| `navetta-x86_64-pc-windows-msvc.zip` | Windows 版 CLI |
| `navetta-aarch64-apple-darwin.tar.gz` | macOS（Apple Silicon）版 CLI |
| `navetta-x86_64-apple-darwin.tar.gz` | macOS（Intel）版 CLI |
| `navetta-x86_64-unknown-linux-gnu.tar.gz` | Linux 版 CLI |

CLI 是單一執行檔，解壓後放到 `PATH` 中的資料夾即可。發布流程在 CI 上會自動下載 CLI，開發者只在本機檢查時才需要安裝。

## CLI

| 指令 | 說明 |
| --- | --- |
| `navetta init` | 建立 `navetta.yaml` |
| `navetta validate` | 檢查設定檔、圖示，以及 bundle id 是否與原生專案一致 |
| `navetta version` | 從 tag 算出版本與 build number；`--sync` 寫進 Flutter 專案 |
| `navetta source` | 產生 SideStore／AltStore 來源，保留歷史版本 |
| `navetta site` | 產生下載頁資料，並複製圖示與截圖 |
| `navetta devices` | 列出以 USB 連接的 iPhone |
| `navetta pair` | 產生 SideStore 配對檔 |
| `navetta dev ios` | （實驗性）在 Windows 上編譯並安裝到 iPhone，包裝 [xcross](https://github.com/arxdeus/xcross) 或 [xtool](https://github.com/xtool-org/xtool) |
| `navetta doctor` | 檢查本機開發環境 |

## 限制

以下是 iOS 側載本身的限制，不是 Navetta 能解除的：

- 免費 Apple ID 簽名的 app **7 天後到期**。安裝精靈會自動續簽，但需要電腦開著、iPhone 在 7 天內至少有一次跟電腦連同一個 Wi‑Fi（或接上 USB）。
- 免費 Apple ID 同時最多裝 **3 個**自簽 app。
- 需要一台 Windows 電腦。沒有的用戶可以改用網頁版。
- 發布 iOS 需要 macOS runner，因此 repo 必須公開才能免費使用。

## Repo 結構

```
navetta/
├─ .github/workflows/      # release.yml（給使用者引用）、ci、docs、release-tools
├─ crates/navetta-core/   # 共用核心：設定檔、版本同步、source 產生、usbmuxd、配對檔
├─ cli/                    # navetta CLI
├─ installer/              # Windows 安裝精靈（Tauri 2）
├─ site-template/          # 下載頁範本（Astro）
├─ udid-service/           # 開發者簽名模式選用的 iPhone 網頁登記服務（Cloudflare Workers）
├─ packages/navetta_update/ # Flutter 套件：開發者簽名的 app 在 app 裡提醒更新
├─ docs/                   # 中英文文件站（Astro）
├─ examples/flutter-hello/ # 範例 app，CI 用它跑完整發布流程
├─ template-repo/          # 新專案範本的 Navetta 設定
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

啟動安裝精靈：`cd installer && npm run tauri dev`。改了 `installer/icon.svg` 之後，在 `installer` 資料夾執行 `npx tauri icon icon.svg` 重新產生各尺寸圖示（會多產生 `android`、`ios` 資料夾，用不到可以刪掉）。

安裝精靈的自動更新檔用 `TAURI_SIGNING_PRIVATE_KEY` 簽章，私鑰只放在 GitHub Secrets；本機執行 `npm run tauri build` 時要先設定這兩個環境變數（`TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`），平常開發用 `tauri dev` 不需要。

發布 Navetta 本身：先改 `Cargo.toml` 的 `version`（`cli` 與 `installer` 引用 `navetta-core` 的版本也要一起改），再推同名的 tag（例如 `v0.2.0`）。CI 會檢查兩者是否一致，編譯各平台的 CLI 與安裝精靈，並更新 `v0` tag。

## 致謝

安裝精靈的簽名與安裝流程參考 [iloader](https://github.com/nab138/iloader)，並使用 [isideload](https://github.com/nab138/isideload) 與 [idevice](https://github.com/jkcoxson/idevice)，皆為 MIT 授權。

## 參與貢獻

歡迎提出 issue 與 pull request。適合第一次參與的題目會標記 `good first issue`，例如文件翻譯與下載頁樣式。送出 PR 前請先跑過上面的測試。安全性問題請依 [SECURITY.md](SECURITY.md) 私下回報，不要開公開 issue。

## 從 OpenShip 改名

Navetta 原本叫 OpenShip，0.4 起改名。已經在用的專案不用馬上改：

- `openship.yaml` 照樣讀得到，想改名時直接把檔名改成 `navetta.yaml`。
- workflow 的 `uses: doraeyi/openship/...@v0` 會被 GitHub 轉到新 repo；建議改成 `uses: doraeyi/navetta/.github/workflows/release.yml@v0`。舊的 `openship-ref` 輸入也還能用。
- 安裝精靈會自動更新成 Navetta，記住的 Apple ID、簽名站設定和 App 清單都會保留。更新後「OpenShip Installer」可以從 Windows 的「已安裝的應用程式」解除安裝。
- `openship_update` 套件改名為 `navetta_update`，把 import 和類別名稱的 `OpenShip` 換成 `Navetta` 即可。

## 授權

[Apache License 2.0](LICENSE)

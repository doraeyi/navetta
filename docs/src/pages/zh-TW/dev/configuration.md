---
layout: ../../../layouts/Doc.astro
title: navetta.yaml 設定
description: 'navetta.yaml 每個欄位的說明：App 名稱、bundle id、要發布的平台、下載頁語言，以及 iOS 開發者簽名設定。'
---

`navetta.yaml` 放在 repo 根目錄，是 workflow、SideStore 來源與下載頁共用的唯一設定檔。寫錯欄位名稱時 `navetta validate` 會直接報錯，不會默默忽略。

```yaml
app:
  name: Hello Navetta            # 必填，app 名稱
  bundle_id: dev.example.hello    # 必填，iOS bundle id
  android_package: dev.example.hello  # 選填，預設等於 bundle_id
  developer: Your Name            # 必填
  subtitle: 一句話介紹            # 選填
  description: |                  # 必填，下載頁與 SideStore 的介紹
    比較長的介紹。
  icon: assets/icon.png           # 必填，建議 512×512 PNG
  screenshots:                    # 選填
    - docs/screenshots/1.png
  tint_color: "#3B82F6"           # 選填，下載頁與 SideStore 的主色
  min_ios_version: "13.0"         # 選填，SideStore 顯示的最低 iOS 版本

platforms: [android, ios, web]    # 要發布的平台

source:
  name: Hello Navetta            # 選填，SideStore 裡的來源名稱
  identifier: dev.example.hello.source  # 選填；發布後不要再改

site:
  language: zh-TW                 # 下載頁語言：zh-TW 或 en

flutter:
  project_dir: .                  # Flutter 專案在 repo 裡的位置

android:
  split_per_abi: false            # true：依 CPU 架構分開打包 APK

ios:
  developer_signing:              # 選填，開發者簽名模式才需要
    team_id: ABCDE12345           # 必填，簽名用 Apple ID 的 Team ID（10 碼）
    release_tag: signed           # 選填，放簽好 IPA 的 release，預設 signed
    udid_service: https://udid.example.com  # 選填，通常用不到
```

## 注意事項

- **bundle id 與原生專案一致**：`navetta validate` 會比對 `ios/Runner.xcodeproj` 與 `android/app/build.gradle(.kts)`。
- **Android 套件名稱**：每段要以英文字母開頭，只能有英數與底線。iOS 的 bundle id 可以有 `-`，Android 不行，這時請另外填 `android_package`。
- **source.identifier 發布後不要改**：SideStore 用它辨識來源，改了用戶要重新加入。CLI 偵測到改動會拒絕產生 `apps.json`。
- **依架構分開打包 APK**：`android.split_per_abi: true` 時，每種 CPU 架構（arm64-v8a、armeabi-v7a、x86_64）各出一個 APK，每個大約是單一 APK 的三分之一，app 用到原生程式庫（例如 ML Kit）時差別特別大。下載頁的主要按鈕給 arm64-v8a，其他架構列在「其他架構」裡。三個 APK 的 versionCode 相同，用戶從任一個升級都可以。
- **iOS 開發者簽名**：`ios.developer_signing` 沒設定時，iPhone 只能用安裝精靈或 SideStore 安裝。設定後由簽名站每週用你的 Apple ID 重簽，下載頁會出現「直接安裝／更新」。`team_id` 在簽名站登入後會顯示；`udid_service` 是選用的登記服務，第一次接線安裝就會自動登記，大多數情況不用填。完整步驟見[開發者簽名模式](../developer-signing/)。
- 圖示與截圖會複製到下載頁的 `assets/`，路徑中的 `/` 會換成 `-`，避免不同資料夾的同名檔案互相覆蓋。

## workflow 參數

在 `.github/workflows/release.yml` 的 `with:` 底下可以調整：

| 參數 | 預設 | 說明 |
| --- | --- | --- |
| `navetta-ref` | `v0` | Navetta 版本，要跟 `uses:` 的 `@` 一致 |
| `flutter-version` | 空（最新 stable） | 固定 Flutter 版本，例如 `3.44.4` |
| `site-url` | 空 | 下載頁用自訂網域時填 |
| `app-dir` | `.` | `navetta.yaml` 不在根目錄時填 |
| `publish` | `true` | `false` 只編譯不發布 |

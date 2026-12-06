---
layout: ../../../layouts/Doc.astro
title: openship.yaml 設定
---

`openship.yaml` 放在 repo 根目錄，是 workflow、SideStore 來源與下載頁共用的唯一設定檔。寫錯欄位名稱時 `openship validate` 會直接報錯，不會默默忽略。

```yaml
app:
  name: Hello OpenShip            # 必填，app 名稱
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
  name: Hello OpenShip            # 選填，SideStore 裡的來源名稱
  identifier: dev.example.hello.source  # 選填；發布後不要再改

site:
  language: zh-TW                 # 下載頁語言：zh-TW 或 en

flutter:
  project_dir: .                  # Flutter 專案在 repo 裡的位置
```

## 注意事項

- **bundle id 與原生專案一致**：`openship validate` 會比對 `ios/Runner.xcodeproj` 與 `android/app/build.gradle(.kts)`。
- **Android 套件名稱**：每段要以英文字母開頭，只能有英數與底線。iOS 的 bundle id 可以有 `-`，Android 不行，這時請另外填 `android_package`。
- **source.identifier 發布後不要改**：SideStore 用它辨識來源，改了用戶要重新加入。CLI 偵測到改動會拒絕產生 `apps.json`。
- 圖示與截圖會複製到下載頁的 `assets/`，路徑中的 `/` 會換成 `-`，避免不同資料夾的同名檔案互相覆蓋。

## workflow 參數

在 `.github/workflows/release.yml` 的 `with:` 底下可以調整：

| 參數 | 預設 | 說明 |
| --- | --- | --- |
| `openship-ref` | `v0` | OpenShip 版本，要跟 `uses:` 的 `@` 一致 |
| `flutter-version` | 空（最新 stable） | 固定 Flutter 版本，例如 `3.44.4` |
| `site-url` | 空 | 下載頁用自訂網域時填 |
| `app-dir` | `.` | `openship.yaml` 不在根目錄時填 |
| `publish` | `true` | `false` 只編譯不發布 |

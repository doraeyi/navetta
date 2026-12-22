---
layout: ../../../layouts/Doc.astro
title: 開發者：第一次發布
description: '從 Flutter 專案到推出第一版：加入 workflow、填 navetta.yaml、開啟 GitHub Pages，推一個 tag 就同時發布 Android APK、iOS IPA 與網頁版。'
---

目標：30 分鐘內做出一個 Android 與 iOS 用戶都能下載的 app。

## 你需要

- Windows 電腦，裝好 [Flutter](https://docs.flutter.dev/get-started/install/windows) 與 Git
- GitHub 帳號。repo 必須是**公開**的：公開 repo 的 macOS runner 免費，iOS 才能在雲端編譯

## 1. 建立專案

到 Navetta template repo 按 **Use this template** 建立自己的 repo，clone 下來後改成自己的 bundle id：

```bash
flutter create --org com.yourname --project-name myapp .
```

> 已經有 Flutter 專案的話，把 template 裡的 `navetta.yaml` 與 `.github/workflows/` 複製過去即可。

## 2. 填設定檔

打開 `navetta.yaml`，至少改這幾個欄位（完整說明見 [navetta.yaml 設定](../configuration/)）：

```yaml
app:
  name: 我的記帳本
  bundle_id: com.yourname.myapp        # 要跟 iOS 專案一致
  android_package: com.yourname.myapp  # 要跟 Android applicationId 一致
  developer: 你的名字
  description: |
    這個 app 在做什麼。
  icon: web/icons/Icon-512.png
```

用 CLI 檢查（[下載 navetta CLI](https://github.com/doraeyi/navetta/releases)）：

```bash
navetta validate
```

它會檢查格式、圖示是否存在，以及 bundle id 是否跟原生專案一致。bundle id 不一致的話，SideStore 會把新版當成另一個 app，用戶永遠收不到更新。

## 3. 開啟 GitHub Pages

1. repo 的 **Settings → Pages → Build and deployment → Source** 選 **GitHub Actions**。
2. 到 **Settings → Environments → github-pages → Deployment branches and tags**，按 **Add deployment branch or tag rule**，類型選 **Tag**，填 `v*`。

GitHub 預設只允許預設分支（main 或 master）部署 Pages。Navetta 是在推 tag 時部署，少了第 2 步，最後的「部署下載頁」會失敗，訊息是 tag 不允許部署到 `github-pages`。也可以用 GitHub CLI 一次設定：

```bash
gh api -X POST repos/<帳號>/<repo>/environments/github-pages/deployment-branch-policies -f name='v*' -f type=tag
```

## 4. 設定 Android 簽名（建議）

照 [Android 簽名](../android-signing/) 產生 keystore 並加到 repo secrets。沒設定也能發布，但會用 debug key 簽名。

## 5. 發布

```bash
git add .
git commit -m "first release"
git tag v1.0.0
git push origin main v1.0.0
```

到 repo 的 **Actions** 分頁看進度，約 15 分鐘後：

| 產出 | 位置 |
| --- | --- |
| APK、IPA | GitHub Release `v1.0.0` |
| 下載頁 | `https://<帳號>.github.io/<repo>/` |
| SideStore 來源 | `https://<帳號>.github.io/<repo>/apps.json` |
| 網頁版 | `https://<帳號>.github.io/<repo>/app/` |

把下載頁網址分享出去就完成了。

## 之後的版本

改完程式碼推新的 tag 即可，例如 `v1.1.0`。版本號會自動寫進 pubspec、Info.plist 與 build.gradle；build number 由版本號算出（`1.2.3` → `1002003`），所以每個新版本號都要比舊的大。

`v2.0.0-beta.1` 這種帶 `-` 的 tag 會發布成 GitHub 的 pre-release。

## 想讓 iPhone 用戶不用自己的電腦

改用[開發者簽名模式](../developer-signing/)：由你的電腦每週簽好，用戶在下載頁按一下就更新。再在 app 裡接上 [`navetta_update` 套件](../in-app-update/)，app 會自己提醒用戶更新，用戶連下載頁都不用記。

## 每個 PR 都會檢查

template 裡的 `check.yml` 會在每個 PR 跑測試，並完整編譯一次三個平台（不發布）。下載頁預覽可以在該次 Actions 的 artifact `site-preview` 下載。

## 還沒發布，先裝到自己的 iPhone 測試

repo 是私人的、或還不想公開下載頁時：到該次 Actions 下載 artifact `ios`，解壓縮得到 `.ipa`，再打開 Navetta 安裝精靈，在「選擇 App」那一步按「選擇電腦裡的 IPA 檔案…」。這樣裝的 app 一樣會自動續簽，但不會自動更新，有新版時要再選一次新的檔案。

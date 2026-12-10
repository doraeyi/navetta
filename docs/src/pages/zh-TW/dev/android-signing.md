---
layout: ../../../layouts/Doc.astro
title: Android 簽名
description: '產生 Android keystore 並設定成 GitHub Secrets，讓 Navetta 用你的正式金鑰簽 APK。金鑰只放在你自己的 repo，不經過第三方。'
---

Android 只接受同一把 key 簽名的新版本覆蓋安裝。**這把 key 一旦用來發布就不能換**，遺失了用戶就只能移除舊版重裝，請備份好。

## 1. 產生 keystore

`keytool` 隨 Java 一起安裝（Android Studio 也有附）：

```powershell
keytool -genkeypair -v -keystore release.jks -keyalg RSA -keysize 4096 -validity 36500 -alias release
```

依提示輸入密碼與名字。把 `release.jks` 存到安全的地方，**不要 commit 進 repo**。

## 2. 轉成 base64

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("release.jks")) | Set-Clipboard
```

內容已經複製到剪貼簿。

## 3. 加到 GitHub secrets

repo 的 **Settings → Secrets and variables → Actions → New repository secret**：

| 名稱 | 內容 |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | 剛剛複製的 base64 |
| `ANDROID_KEYSTORE_PASSWORD` | keystore 密碼 |
| `ANDROID_KEY_ALIAS` | `release`（或你取的別名） |
| `ANDROID_KEY_PASSWORD` | key 密碼；跟 keystore 一樣可省略 |

workflow 編好 APK 後會用 `apksigner` 以這把 key 重新簽名，所以不需要改 `build.gradle`。

## Android 開發者驗證

Google 從 2026 年 9 月起在巴西、印尼、新加坡、泰國要求 app 由已驗證的開發者簽署，2027 年擴及全球。建議提早到 Android Developer Console 申請免費的有限分發帳號，並登記你的套件名稱與這把 key 的憑證。

查看憑證指紋：

```powershell
keytool -list -v -keystore release.jks -alias release
```

未驗證的 app 仍可透過 advanced flow 或 ADB 安裝，下載頁的安裝說明有提到。

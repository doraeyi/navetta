---
layout: ../../layouts/Doc.astro
title: Navetta：寫完就上架
seoTitle: 'Navetta：Flutter App 一鍵發布 iOS、Android 與網頁，免 Mac 簽名 iOS IPA'
description: '推一個 Git tag，同時發布 Android APK、iOS IPA 與網頁版。不用 Mac、不付 Apple 年費，用免費 Apple ID 簽名，到期前自動續簽；簽名憑證和帳號只留在你自己的電腦。'
home: true
---

有了 AI，寫一個 App 只要幾天。卡住的是後面那段：Android 要簽名、iOS 要 Mac 和每年 99 美元、IPA 要簽名、要做下載頁、免費簽名 7 天就過期、使用者不知道怎麼更新。

**Navetta 把從部署到上架這一段整個接起來。** 推一個 git tag，約 15 分鐘後：

- **Android**：簽好名的 APK，放在 GitHub Release
- **iOS**：IPA 加上安裝方式。使用者用自己的免費 Apple ID 簽名，或由你的電腦當簽名站幫大家簽好
- **網頁版（PWA）**：不想側載的人直接用瀏覽器開
- **下載頁**：依手機自動顯示對應的下載方式，桌機顯示 QR code

不需要 Mac，也不需要付 Apple 每年 99 美元。

> **名字的由來**：Navetta 唸作「娜薇塔」，是義大利文的「接駁船」，也是織布機上來回穿梭的「梭子」。在威尼斯，沒有人需要自己會開船，接駁船每天準時把人和貨送到對岸。你專心寫 App，Navetta 負責準時把每一版送到使用者手上，每 7 天再來回一趟續簽。

## 憑證和帳號只留在你的電腦

- Apple ID 直接向 Apple 登入，不經過任何 Navetta 伺服器；記住的密碼只存在 Windows 認證管理員
- 唯一的外部服務是社群架設的登入輔助伺服器（anisette），只提供 Apple 要求的裝置識別資料，拿不到帳號密碼
- iOS 簽名憑證在你自己的電腦上產生和使用，私鑰不會上傳
- Android 簽名金鑰放在你自己 repo 的 GitHub Secrets
- 安裝精靈的自動更新有數位簽章，安裝前先驗證
- 不使用企業憑證、系統漏洞或越獄

## 簽好之後也不用管

- **自動續簽**：免費簽名每 7 天過期，Navetta 會在到期前自動重新簽名，發新版時順便更新
- **開發者簽名站**：由你的電腦每週簽好，使用者在下載頁按一下就更新，不需要自己的電腦和 Apple ID。適合同學、社團、小團隊這種小範圍使用
- **App 內更新提醒**：Flutter App 加上 [`navetta_update`](dev/in-app-update/) 套件，有新版或新簽名時直接在 App 裡提醒，按一下就安裝

## 常見誤解

- **「只能裝在自己的手機上？」** 看用哪種方式。使用者自己簽時，每個人用自己的 Apple ID 裝在自己的 iPhone；用開發者簽名站，你可以幫同學、朋友簽，他們不需要電腦和 Apple ID。
- **「離開家裡的網路，App 就不能用？」** 不會。App 簽好之後在哪裡都能開，跟網路無關，只有續簽時才需要連線：
  - 使用者自己簽：7 天內回到跟電腦同一個 Wi‑Fi（或接 USB）一次就好，簽名滿 5 天就會開始自動續簽。
  - 開發者簽名站：使用者在任何網路都能從下載頁更新，只要你的電腦每 7 天至少開機連網一次。
- **「超過 7 天沒續簽，資料就沒了？」** 不會。App 只是暫時打不開，資料還在，續簽之後就恢復。

## 我是開發者

1. [第一次發布](dev/getting-started/)：從 template 建立專案到推出第一版
2. [Android 簽名](dev/android-signing/)：產生 keystore 並設定 GitHub secret
3. [開發者簽名模式](dev/developer-signing/)：讓使用者不用自己的電腦和 Apple ID
4. [App 內更新提醒](dev/in-app-update/)：在 App 裡提醒使用者更新
5. [navetta.yaml 設定](dev/configuration/)：每個欄位的意思
6. [Windows 本機開發](dev/local-ios/)：不等雲端，直接編譯裝到 iPhone（實驗性）

## 我是 App 使用者

- iPhone：[安裝 App](user/install-sidestore/) → [自動續簽](user/auto-refresh/) → 有問題看[常見問題](user/troubleshooting/)
- Android：[安裝 APK](user/android/)

## Navetta 不做的事

- 不保存、代理或轉送任何人的 Apple ID 帳密
- 不使用企業憑證、系統漏洞或越獄
- 不散佈 Xcode、iOS SDK 等 Apple 檔案
- 不支援付費 App 或內購：這類需求請走 App Store

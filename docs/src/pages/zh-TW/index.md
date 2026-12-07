---
layout: ../../layouts/Doc.astro
title: OpenShip 文件
description: 用 Windows 寫一份程式碼，推一次 tag 同時發布 Android、iOS 與 PWA
---

OpenShip 讓只有 Windows 的個人開發者，用一份 Flutter 程式碼、推一次 git tag，就同時發布：

- **Android**：簽好名的 APK，放在 GitHub Release
- **iOS**：未簽名的 IPA 與 app 來源。用戶用 OpenShip 安裝精靈以自己的 Apple ID 簽名安裝，到期前自動續簽
- **網頁版（PWA）**：給不想側載的 iPhone 用戶
- **下載頁**：依手機自動顯示對應的下載方式

開發者不需要 Mac，也不需要付 Apple 每年 99 美元。

## 我是開發者

1. [第一次發布](dev/getting-started/)：從 template 建立專案到推出第一版
2. [Android 簽名](dev/android-signing/)：產生 keystore 並設定 GitHub secret
3. [openship.yaml 設定](dev/configuration/)：每個欄位的意思
4. [Windows 本機開發](dev/local-ios/)：不等雲端，直接編譯裝到 iPhone（實驗性）

## 我是 app 用戶

- iPhone：[安裝 app](user/install-sidestore/) → [自動續簽](user/auto-refresh/) → 有問題看[常見問題](user/troubleshooting/)
- Android：[安裝 APK](user/android/)

## OpenShip 不做的事

- 不保存、代理或轉送任何人的 Apple ID 帳密（安裝精靈在用戶自己的電腦上直接向 Apple 登入）
- 不使用企業憑證、系統漏洞或越獄
- 不散佈 Xcode、iOS SDK 等 Apple 檔案
- 不支援付費 app 或內購：這類需求請走 App Store

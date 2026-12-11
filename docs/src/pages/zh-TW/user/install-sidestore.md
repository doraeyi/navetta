---
layout: ../../../layouts/Doc.astro
title: 在 iPhone 上安裝 app
description: '在 Windows 上用 Navetta 安裝精靈和自己的免費 Apple ID 把 App 裝進 iPhone，大約 5 分鐘，不需要 Mac、SideStore 或 VPN。'
---

用 Navetta 安裝精靈，可以把不在 App Store 上的 app 用**你自己的 Apple ID** 簽名、直接裝進 iPhone。手機上不用另外裝任何東西，也不用開 VPN。

## 你需要

- 一台 Windows 電腦和 iPhone 的 USB 線
- 一個 Apple ID。用主要帳號也可以；想更保險就另外申請一個專門拿來簽名
- 約 5 分鐘

## 安裝步驟

到 [Navetta Releases](https://github.com/doraeyi/navetta/releases/latest) 下載安裝檔 `Navetta_<版本>_x64-setup.exe`，打開後照著六個步驟做。

> **看到「Windows 已保護您的電腦」？** 安裝檔目前沒有購買微軟的程式碼簽章憑證，第一次執行時 SmartScreen 會跳出這個警告。確認檔案是從上面的 GitHub Releases 下載的，按「其他資訊」→「仍要執行」即可。之後的自動更新有 Navetta 自己的數位簽章，安裝前會先驗證。

1. **檢查電腦環境**：沒有 Apple 裝置服務的話，依提示從 Microsoft Store 安裝「Apple 裝置」app（或 iTunes）。
2. **連接 iPhone**：接上 USB、解鎖手機，在「要信任這部電腦嗎？」按**信任**並輸入密碼。
3. **登入 Apple ID**：免費簽名要用你自己的 Apple ID 向 Apple 申請。開了雙重驗證的話，輸入收到的 6 位數驗證碼。建議勾選「記住帳號」，精靈才能自動續簽。
4. **選擇 app**：把 app 下載頁的網址（例如 `https://user.github.io/app/`）貼上，按「讀取」。
5. **安裝**：按「安裝」，精靈會下載最新版、用你的 Apple ID 簽名並裝進手機，同時打開 Wi‑Fi 自動續簽。
6. **手機上的設定**：開啟開發者模式、信任開發者，見下面說明。

> **你的 Apple ID 密碼**只會從你的電腦直接送到 Apple 的登入伺服器，不經過 Navetta 的任何伺服器。勾選「記住帳號」時，密碼存在 Windows 的「認證管理員」，只用來在到期前自動續簽；不勾就不保存。
>
> **登入時用到的外部伺服器**：Apple 登入時還要一份「裝置識別資料」（anisette），平常由 Mac 或 iTunes 產生。安裝精靈向 SideStore 等社群架設的公開伺服器取得這份資料，**這些伺服器拿不到你的 Apple ID 和密碼**。不過它們是第三方服務，全部連不上時就暫時無法登入，見[常見問題](../troubleshooting/)。

## 開發者模式（iOS 16 以上）

「設定」→「隱私權與安全性」→「開發者模式」→ 開啟，手機會要求重新開機，開機後再確認一次。找不到這個選項的話，在精靈裡按「設定裡找不到這個選項」，它就會出現。

## 信任開發者

「設定」→「一般」→「VPN 與裝置管理」→ 點你的 Apple ID →「信任」。

## 裝好之後

精靈會留在 Windows 右下角，並在開機時自動在背景執行。只要**電腦開著、iPhone 跟電腦連同一個 Wi‑Fi**，app 到期前精靈就會自動重新簽名；開發者發新版時也會順便幫你更新。詳見[自動續簽](../auto-refresh/)。

想再裝別的 app，打開精靈按「安裝其他 app」。精靈也會自己檢查新版，按「立即更新」就好。

## 已經在用 SideStore？

app 下載頁的「進階」裡有「加入 SideStore」按鈕，也可以在 SideStore 的「Sources」手動貼上來源網址（下載頁網址後面加 `apps.json`）。

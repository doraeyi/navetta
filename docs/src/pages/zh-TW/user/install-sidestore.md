---
layout: ../../../layouts/Doc.astro
title: 在 iPhone 上安裝 SideStore
---

SideStore 讓你用**自己的 Apple ID** 在 iPhone 上安裝不在 App Store 上的 app，而且之後不用再接電腦就能自己重簽。只需要做一次。

## 你需要

- 一台 Windows 電腦和 iPhone 的 USB 線
- 一個 Apple ID。用主要帳號也可以；想更保險就另外申請一個專門拿來簽名
- 約 10 分鐘

## 用 OpenShip 安裝精靈（推薦）

到 [OpenShip Releases](https://github.com/doraeyi/openship/releases) 下載 `OpenShip Installer` 安裝檔，打開後照著六個步驟做。精靈會自動檢查新版，只要下載一次，之後按「立即更新」就好。

1. **檢查電腦環境**：沒有 Apple 裝置服務的話，依提示從 Microsoft Store 安裝「Apple 裝置」app（或 iTunes）。
2. **連接 iPhone**：接上 USB、解鎖手機，在「要信任這部電腦嗎？」按**信任**並輸入密碼。
3. **登入 Apple ID**：免費簽名要用你自己的 Apple ID 向 Apple 申請。開了雙重驗證的話，輸入手機收到的 6 位數驗證碼。
4. **安裝 SideStore**：按一下「安裝 SideStore」，精靈會自動下載最新版、用你的 Apple ID 簽名並裝進手機，再把配對檔放進 SideStore，不必自己搬檔案。
5. **手機上的設定**：開啟開發者模式、信任開發者、安裝 LocalDevVPN，見下面說明。精靈會自動偵測開發者模式有沒有開好。
6. **加入 app 來源**：把 app 下載頁的網址（例如 `https://user.github.io/app/`）貼上，精靈會自動找到來源檔 `apps.json`，再用 iPhone 相機掃描 QR code。

> **你的 Apple ID 密碼**只會從你的電腦直接送到 Apple 的登入伺服器，不經過 OpenShip 的任何伺服器，精靈也不會保存。簽名憑證存在 Windows 的「認證管理員」，下次重新安裝不必再申請。

如果 app 下載頁有提供「用安裝精靈開啟」的指令，例如：

```powershell
& "C:\Program Files\OpenShip Installer\openship-installer.exe" --source https://user.github.io/app/apps.json
```

來源網址會自動帶入第 6 步。

## 開發者模式（iOS 16 以上）

「設定」→「隱私權與安全性」→「開發者模式」→ 開啟，手機會要求重新開機，開機後再確認一次。找不到這個選項的話，在精靈裡按「設定裡找不到這個選項」，它就會出現。

## 信任描述檔

「設定」→「一般」→「VPN 與裝置管理」→ 點你的 Apple ID →「信任」。

## 安裝 LocalDevVPN

在 App Store 搜尋「LocalDevVPN」並安裝，打開後按連線。SideStore 在手機上重新簽名時要靠它，之後就不必再接電腦。

## 第一次打開 SideStore

SideStore 會請你登入同一個 Apple ID。配對檔精靈已經放好了，不必另外選。

> 配對檔等同這台電腦對你手機的存取權限。精靈只把它放進 SideStore 自己的資料夾，不會存到其他地方。

## 加入 app 來源

在 app 的下載頁按「加入 SideStore」，或在 SideStore 的「Sources」手動貼上來源網址。加入後 app 就會出現在清單裡，有新版本時 SideStore 會提醒你更新。

接著建議設定[自動重簽](../auto-refresh/)，免得 7 天後 app 打不開。

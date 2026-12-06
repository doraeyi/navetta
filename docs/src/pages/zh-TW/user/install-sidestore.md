---
layout: ../../../layouts/Doc.astro
title: 在 iPhone 上安裝 SideStore
---

SideStore 讓你用**自己的 Apple ID** 在 iPhone 上安裝不在 App Store 上的 app，而且之後不用再接電腦就能自己重簽。只需要做一次。

## 你需要

- 一台 Windows 電腦和 iPhone 的 USB 線
- 一個 Apple ID。建議另外申請一個，不要用主要帳號
- 約 10 分鐘

## 用 OpenShip 安裝精靈（推薦）

到 [OpenShip Releases](https://github.com/doraeyi/openship/releases) 下載 `OpenShip Installer` 安裝檔，打開後照著六個步驟做：

1. **檢查電腦環境**：沒有 Apple 裝置服務的話，依提示從 Microsoft Store 安裝「Apple 裝置」app（或 iTunes）。
2. **連接 iPhone**：接上 USB、解鎖手機，在「要信任這部電腦嗎？」按**信任**並輸入密碼。
3. **產生配對檔**：精靈會把配對檔存到「文件\OpenShip」。
4. **安裝 SideStore**：精靈會打開 SideStore 官網，用官方安裝工具完成安裝。Apple ID 只會在官方流程裡輸入，精靈不會經手。
5. **開啟開發者模式並信任描述檔**：見下面說明。
6. **加入 app 來源**：貼上 app 下載頁提供的來源網址，用 iPhone 相機掃描 QR code。

如果 app 下載頁有提供「用安裝精靈開啟」的指令，例如：

```powershell
& "C:\Program Files\OpenShip Installer\openship-installer.exe" --source https://user.github.io/app/apps.json
```

來源網址會自動帶入第 6 步。

## 開發者模式（iOS 16 以上）

「設定」→「隱私權與安全性」→「開發者模式」→ 開啟，手機會要求重新開機，開機後再確認一次。

## 信任描述檔

「設定」→「一般」→「VPN 與裝置管理」→ 點你的 Apple ID →「信任」。

## 第一次打開 SideStore

1. SideStore 會請你選擇配對檔。先把電腦上的 `.mobiledevicepairing` 檔案傳到手機的「檔案」app，例如放進 iCloud Drive 或用 Email 寄給自己。
2. 依 SideStore 的說明安裝它需要的 VPN app。SideStore 重簽時要靠它，之後就不必再接電腦。

> **配對檔等同這台電腦對你手機的存取權限**，不要上傳或傳給別人。

## 加入 app 來源

在 app 的下載頁按「加入 SideStore」，或在 SideStore 的「Sources」手動貼上來源網址。加入後 app 就會出現在清單裡，有新版本時 SideStore 會提醒你更新。

接著建議設定[自動重簽](../auto-refresh/)，免得 7 天後 app 打不開。

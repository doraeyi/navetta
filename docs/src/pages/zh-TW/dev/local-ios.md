---
layout: ../../../layouts/Doc.astro
title: Windows 本機開發（實驗性）
description: '在 Windows 上不等雲端，直接編譯 Flutter iOS App 並安裝到 iPhone 的實驗性做法。'
---

> 這是實驗性功能。它包裝的 xcross 與 xtool 都還在快速變動，**正式發布請一律推 tag 走雲端編譯**。

`navetta dev ios` 讓你不等雲端 CI，直接在 Windows 上編譯並裝到接在電腦上的 iPhone。Navetta 不自己編譯或簽名，而是依專案類型呼叫既有工具，統一參數與錯誤訊息：

| 專案類型 | 使用的工具 | 執行方式 |
| --- | --- | --- |
| Flutter（有 `pubspec.yaml`） | [xcross](https://github.com/arxdeus/xcross) | 原生 Windows |
| SwiftPM（有 `Package.swift`） | [xtool](https://github.com/xtool-org/xtool) | 透過 WSL |

## 先檢查環境

```bash
navetta doctor
```

會列出每個工具有沒有裝、缺的話怎麼裝。用不到的那條路線可以忽略。

## Apple SDK 由你自己取得

兩個工具都需要 iOS SDK。**Navetta 不下載、不附帶任何 Apple 檔案**：請自己用 Apple ID 下載 `Xcode.xip`，再交給工具解出 SDK。使用前請自行閱讀 Xcode 的授權條款。

## Flutter：xcross

```powershell
irm https://raw.githubusercontent.com/arxdeus/xcross/main/install.ps1 | iex
xcross setup
xcross sdk install C:\Downloads\Xcode.xip
```

xcross 需要 Swift 6.4 以上，`xcross setup` 會引導安裝。接著：

```bash
navetta dev ios             # 編譯、安裝、啟動，支援熱重載（xcross flutter run）
navetta dev ios --release   # 裝 release 版，裝完可以拔線使用（xcross flutter install --release）
navetta dev ios --udid <UDID>
navetta dev ios --wifi      # iOS 17 以上，需開啟開發者模式
```

iOS 17 以上用熱重載前，要先在**系統管理員** PowerShell 執行一次 `xcross tunnel`。`--release` 走 USB 安裝則不需要。

## SwiftPM：xtool

在 WSL 裡依 [xtool 安裝說明](https://xtool.sh/documentation/xtooldocs/installation-linux) 安裝，然後用 [usbipd-win](https://github.com/dorssel/usbipd-win) 把 iPhone 接進 WSL：

```powershell
winget install usbipd
usbipd list
usbipd attach --wsl --busid <BUSID>
```

接著在專案資料夾執行：

```bash
navetta dev ios
```

## 傳參數給底層工具

`--` 後面的參數會原封不動交給 xcross 或 xtool：

```bash
navetta dev ios -- --help
navetta dev ios --dry-run   # 只印出會執行的指令
```

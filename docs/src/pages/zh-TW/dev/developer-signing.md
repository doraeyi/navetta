---
layout: ../../../layouts/Doc.astro
title: 開發者簽名模式
description: '用自己的電腦當簽名站，自動重簽 iOS IPA。iPhone 使用者第一次接線安裝後，在下載頁按一下就能更新，不需要 Mac，也不需要自己的 Apple ID。'
---

一般情況下，iPhone 用戶要用自己的 Windows 電腦和 Apple ID 簽名安裝。開發者簽名模式改成**由開發者每週簽好**：每支 iPhone 第一次拿到開發者的電腦接線裝一次，之後用戶在下載頁按「直接安裝／更新」就會更新，**不需要自己的電腦和 Apple ID**。

| | 用戶自己簽（預設） | 開發者簽名模式 |
| --- | --- | --- |
| 用戶需要 | Windows 電腦、Apple ID | 只要 iPhone |
| 第一次安裝 | 用戶自己的電腦接線 | 拿到開發者的電腦接線一次 |
| 每 7 天 | 用戶的電腦自動續簽 | 開發者的電腦自動重簽，用戶回下載頁再按一次 |
| 開發者需要 | 不用做事 | 一台常開的 Windows 電腦、一個專門簽名的 Apple ID |

> **為什麼第一次一定要接線**：實測發現，免費 Apple ID 簽的 app，如果 iPhone 上還沒有這個開發者的任何 app，用網頁連結安裝會失敗（「無法安裝，請稍後再試」）。用 USB 裝過一次之後，網頁就能更新。用戶如果把 app 刪掉，就要再接線一次。

> **限制**：這是用免費 Apple ID 的開發者簽名發給別人用，免費帳號能登記的裝置數量有限，也不是 Apple 設計的用途，帳號有被 Apple 鎖住的風險。適合同學、社團、小團隊這種見得到面的小範圍使用；人多或要長期穩定，請改用付費帳號的 TestFlight。

## 運作方式

```
開發者推 tag ─→ GitHub Actions 產生 IPA、下載頁、manifest.plist、signing.json
                                   │
開發者電腦的 Navetta 簽名站 ←─────┘ 讀 signing.json
  ├─ 接線安裝：登記 iPhone → 重簽並上傳到 GitHub Release「signed」→ 用 USB 裝進去
  └─ 每 5 天、或有新版時：自動重簽並上傳

用戶 iPhone
  ├─ 第一次：拿到開發者電腦接線安裝
  └─ 之後：下載頁「直接安裝／更新」→ 從 GitHub Release 下載簽好的 IPA 並更新
```

## 1. 準備一個專門簽名的 Apple ID

到 [appleid.apple.com](https://appleid.apple.com/) 申請一個新的 Apple ID，**只給簽名站用**。

免費 Apple ID 同時只能有**一張**簽名憑證。如果簽名站跟「我的 app」或其他工具用同一個帳號，兩邊會互相撤銷憑證，app 會突然打不開。

## 2. 建立 GitHub token

到 GitHub **Settings → Developer settings → Fine-grained tokens** 建立 token：

- **Repository access**：只選這個 app 的 repo
- **Permissions**：Contents「Read and write」（上傳簽好的 IPA）。有用下面選用的 UDID 小服務的話，再加 Issues「Read and write」
- **Expiration**：建議 1 年，到期後換一個新的

## 3. 設定簽名站，取得 Team ID

1. 在開發者的 Windows 電腦安裝 [Navetta](https://github.com/doraeyi/navetta/releases/latest)。第一次開啟時選「我是開發者，要架簽名站」；已經用過的話，到「設定」打開「顯示開發者工具」，左側就會出現「開發者」區。
2. 在「簽名站設定」填入下載頁網址、GitHub token、專門簽名的 Apple ID 與密碼，按「儲存並登入」。
3. 「簽名狀態」頁會顯示這個 Apple ID 的 **Team ID**（10 碼英數）和要加進 navetta.yaml 的設定。

## 4. 修改 navetta.yaml 並發布

```yaml
ios:
  developer_signing:
    team_id: ABCDE12345     # 第 3 步的 Team ID
    # release_tag: signed   # 放簽好 IPA 的 release，預設 signed
```

推一個新的版本 tag。發布完成後，下載頁的 iPhone 區塊會出現「直接安裝／更新」。回到「簽名狀態」頁按「立即簽名並上傳」。之後這一頁的開頭會告訴你目前要不要做事：需要處理時才會出現藍色按鈕。

## 5. 幫每支 iPhone 接線安裝一次

1. 用戶的 iPhone 用 USB 接上簽名站的電腦並解鎖，手機問「要信任這部電腦嗎？」時按信任。
2. 左側點「接線安裝」，在清單找到這支 iPhone，按 **「接線安裝」**。簽名站會登記這支 iPhone、重新簽名上傳，再用 USB 裝進去。
3. 第一次打開前，在 iPhone 的「設定」→「一般」→「VPN 與裝置管理」信任開發者，並依指示開啟「開發者模式」。

之後簽名站會常駐在右下角：第 5 天自動重簽（免費簽名 7 天到期），發布新版時也會自動重簽。

## 用戶要做的事

1. 第一次：把 iPhone 拿給開發者接線安裝。
2. 之後每 7 天內，用 Safari 打開下載頁按「直接安裝／更新」，再按「安裝」。**按下後不會有任何提示**，app 會在主畫面背景更新。

不想讓用戶記得回下載頁的話，可以在 app 裡接上 [App 內更新提醒](../in-app-update/)，讓 app 自己提醒用戶，用戶在 app 裡按「更新」就好。

## 選用：UDID 小服務

`udid-service/` 是一個 Cloudflare Workers 小服務，讓用戶在網頁上安裝描述檔、送出 iPhone 登記申請（會開成 GitHub issue），簽名站可以先核准登記。因為第一次安裝本來就要接線，而接線安裝會自動登記，**大多數情況用不到**。部署方式見 [udid-service/README.md](https://github.com/doraeyi/navetta/tree/main/udid-service)，網址填在 `ios.developer_signing.udid_service`。

## 常見問題

**簽名站的電腦一定要一直開著嗎？**
每 7 天至少要有一次開著並連上網路，簽名站才能重簽。過期前沒重簽，用戶的 app 會打不開；等簽名站重簽後，用戶回下載頁再按一次就會恢復（app 還在手機上，不用再接線）。

**Apple 要求輸入雙重驗證碼怎麼辦？**
簽名站會跳出視窗讓你輸入。Apple 不定期會要求重新驗證，所以簽名用的 Apple ID 要能收到驗證碼。

**按了「直接安裝／更新」顯示「無法安裝」？**
通常是這支 iPhone 上沒有這個 app（第一次，或曾經刪掉），要先接線安裝一次。

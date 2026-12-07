---
layout: ../../../layouts/Doc.astro
title: 開發者簽名模式
---

一般情況下，iPhone 用戶要用自己的 Windows 電腦和 Apple ID 簽名安裝。開發者簽名模式改成**由開發者每週簽好**，用戶在下載頁按「直接安裝」就能裝，**不需要電腦、不用 VPN、不用自己的 Apple ID**。

| | 用戶自己簽（預設） | 開發者簽名模式 |
| --- | --- | --- |
| 用戶需要 | Windows 電腦、Apple ID | 只要 iPhone |
| 每 7 天 | 用戶的電腦自動續簽 | 開發者的電腦自動重簽，用戶回下載頁再按一次安裝 |
| 開發者需要 | 不用做事 | 一台常開的 Windows 電腦、一個專門簽名的 Apple ID |
| 第一次安裝 | 接線安裝 | 先登記 iPhone，開發者核准後才能裝 |

> **限制**：這是用免費 Apple ID 的開發者簽名發給別人用，免費帳號能登記的裝置數量有限，也不是 Apple 設計的用途，帳號有被 Apple 鎖住的風險。適合同學、社團、小團隊這種小範圍使用；人多或要長期穩定，請改用付費帳號的 TestFlight。

## 運作方式

```
開發者推 tag ─→ GitHub Actions 產生 IPA、下載頁、manifest.plist、signing.json
                                   │
開發者電腦的 OpenShip 簽名站 ←─────┘ 讀 signing.json
  ├─ 每 5 天、或有新版時：下載 IPA → 用專門的 Apple ID 簽名 → 上傳到 GitHub Release「signed」
  └─ 每小時：讀 GitHub issue 裡的 iPhone 登記申請，通知開發者核准

用戶 iPhone
  ├─ 第一次：下載頁「先登記這支 iPhone」→ 裝描述檔 → 送出申請（自動開 issue）
  └─ 核准後：下載頁「直接安裝」→ iPhone 從 GitHub Release 下載簽好的 IPA
```

## 1. 準備一個專門簽名的 Apple ID

到 [appleid.apple.com](https://appleid.apple.com/) 申請一個新的 Apple ID，**只給簽名站用**。

免費 Apple ID 同時只能有**一張**簽名憑證。如果簽名站跟「我的 app」或其他工具用同一個帳號，兩邊會互相撤銷憑證，app 會突然打不開。

## 2. 建立 GitHub token

到 GitHub **Settings → Developer settings → Fine-grained tokens** 建立 token：

- **Repository access**：只選這個 app 的 repo
- **Permissions**：Contents「Read and write」、Issues「Read and write」

這個 token 會同時給簽名站（上傳 IPA、處理申請）與 UDID 小服務（開申請 issue）使用。

## 3. 設定簽名站，取得 Team ID

1. 在開發者的 Windows 電腦安裝 [OpenShip](https://github.com/doraeyi/openship/releases/latest)，左側點「開發者：簽名站」。
2. 填入下載頁網址、GitHub token、專門簽名的 Apple ID 與密碼，按「儲存並登入」。
3. 畫面會顯示這個 Apple ID 的 **Team ID**（10 碼英數）。

## 4. 部署 UDID 小服務

iPhone 不讓網頁直接讀 UDID，只能讓用戶安裝一個描述檔，由系統把 UDID 回傳。OpenShip 附了一個 Cloudflare Workers 小服務處理這件事，免費方案就夠用。

```powershell
cd udid-service
```

修改 `wrangler.toml` 的 `REPO`、`APP_NAME`、`PAGE_URL`，然後：

```powershell
npx wrangler login
```

```powershell
npx wrangler secret put GITHUB_TOKEN
```

```powershell
npx wrangler deploy
```

完成後會得到一個 `https://openship-udid.<你的帳號>.workers.dev` 網址。

## 5. 修改 openship.yaml 並發布

```yaml
ios:
  developer_signing:
    team_id: ABCDE12345                                   # 第 3 步的 Team ID
    udid_service: https://openship-udid.example.workers.dev  # 第 4 步的網址
    # release_tag: signed                                 # 放簽好 IPA 的 release，預設 signed
```

推一個新的版本 tag。發布完成後，下載頁的 iPhone 區塊會出現「直接安裝」與「先登記這支 iPhone」兩個按鈕。

回到簽名站按「立即簽名並上傳」，第一次簽名完成後就能安裝。之後簽名站會常駐在右下角：

- 第 5 天自動重簽（免費簽名 7 天到期）
- 發布新版時自動重簽
- 有新的 iPhone 申請時跳通知，按「核准」會登記裝置、重簽並回覆申請

## 用戶要做的事

1. 用 iPhone 的 Safari 打開下載頁，按「先登記這支 iPhone」，照畫面安裝描述檔，送出申請。
2. 等開發者核准。
3. 回下載頁按「直接安裝」。第一次裝好後，到「設定」→「一般」→「VPN 與裝置管理」信任開發者，並依指示開啟「開發者模式」。
4. 之後每 7 天內回下載頁再按一次「直接安裝」，就會更新到新簽的版本。

## 常見問題

**簽名站的電腦一定要一直開著嗎？**
每 7 天至少要有一次開著並連上網路，簽名站才能重簽。過期前沒重簽，用戶的 app 會打不開，等簽名站重簽後，用戶回下載頁再裝一次就會恢復。

**Apple 要求輸入雙重驗證碼怎麼辦？**
簽名站會跳出視窗讓你輸入。Apple 不定期會要求重新驗證，所以簽名用的 Apple ID 要能收到驗證碼。

**安裝時跳出「無法安裝」？**
通常是這支 iPhone 還沒登記，或登記後還沒重簽。確認簽名站的申請已核准，且「已簽」的時間在核准之後。

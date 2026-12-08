# OpenShip UDID 小服務

開發者簽名模式**選用**的 Cloudflare Workers 小服務：讓 iPhone 用戶裝一個描述檔，取得 UDID，再自動開一個 GitHub issue 申請登記。用戶不需要 GitHub 帳號。

> 免費簽名的 app 第一次一定要接線安裝，而簽名站的「接線安裝」會自動登記 iPhone，所以大多數情況不需要這個服務。

- 不存任何資料，UDID 只出現在網址與 GitHub issue 裡
- `/request` 只接受從 iPhone 回傳轉過來的資料（用 token 做 HMAC 簽章），避免被亂送申請
- Cloudflare Workers 免費方案就夠用

## 部署

1. 修改 `wrangler.toml` 的 `REPO`、`APP_NAME`、`PAGE_URL`、`LANGUAGE`。
2. 登入 Cloudflare、設定 GitHub token（只需要這個 repo 的 Issues 讀寫權限），然後部署：

```powershell
npx wrangler login
```

```powershell
npx wrangler secret put GITHUB_TOKEN
```

```powershell
npx wrangler deploy
```

3. 把得到的網址填進 `openship.yaml` 的 `ios.developer_signing.udid_service`。

完整流程見文件的[開發者簽名模式](https://doraeyi.github.io/openship/zh-TW/dev/developer-signing/)。

## 測試

```powershell
npm test
```

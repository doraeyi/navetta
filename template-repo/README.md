# My App

這個專案用 [OpenShip](https://github.com/doraeyi/openship) 發布：推一個 tag，就同時得到 Android APK、iOS（用 OpenShip 安裝精靈安裝，到期前自動續簽）與網頁版 PWA，外加一個下載頁。不需要 Mac，也不需要付費的 Apple 帳號。

## 第一次設定（約 10 分鐘）

1. **改設定檔**：打開 `openship.yaml`，填 app 名稱、開發者與介紹。
2. **改 bundle id**：`openship.yaml` 的 `bundle_id`、`android_package` 要跟原生專案一致。最簡單的做法是建立 repo 後執行：

   ```bash
   flutter create --org com.你的網域 --project-name 你的app名稱 .
   ```

   再把 `openship.yaml` 改成相同的 id。`openship validate` 會檢查兩邊是否一致。
3. **開啟 GitHub Pages**：repo 的 Settings → Pages → Source 選 **GitHub Actions**。接著到 Settings → Environments → github-pages，在 Deployment branches and tags 新增一條 **Tag** 規則 `v*`。GitHub 預設只讓 main 部署，少了這條規則，推 tag 時下載頁會部署失敗。
4. **（建議）設定 Android 簽名**：到 Settings → Secrets and variables → Actions 新增：

   | Secret | 內容 |
   | --- | --- |
   | `ANDROID_KEYSTORE_BASE64` | keystore 檔案的 base64 |
   | `ANDROID_KEYSTORE_PASSWORD` | keystore 密碼 |
   | `ANDROID_KEY_ALIAS` | key 的別名 |
   | `ANDROID_KEY_PASSWORD` | key 密碼（跟 keystore 一樣可省略） |

   沒設定也能發布，但會用 debug key 簽名，之後換成正式 key 時用戶必須先移除舊版。

## 發布

```bash
git tag v1.0.0
git push origin v1.0.0
```

約 15 分鐘後：

- GitHub Release 會有 APK 與 IPA
- 下載頁：`https://<你的帳號>.github.io/<repo>/`
- app 來源（OpenShip 安裝精靈、SideStore 都能讀）：`https://<你的帳號>.github.io/<repo>/apps.json`
- 網頁版：`https://<你的帳號>.github.io/<repo>/app/`

每個 PR 都會自動跑一次完整編譯（不發布），在 Actions 的 artifact 可以下載下載頁預覽。

## 本機檢查

安裝 [openship CLI](https://github.com/doraeyi/openship/releases) 後：

```bash
openship validate   # 檢查設定檔與 bundle id
openship doctor     # 檢查本機開發環境
```

## 簽名到期提醒

`lib/expiry.dart` 會讀側載版本的簽名到期日，剩 3 天以內在畫面上提醒用戶讓 iPhone 連上裝了 OpenShip 的電腦，以便自動續簽。App Store 版本與 Android 不受影響。

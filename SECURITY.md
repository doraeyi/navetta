# 安全性政策 · Security policy

[繁體中文](#繁體中文) · [English](#english)

## 繁體中文

### 支援的版本

只有最新的 0.x 版本會收到安全性修正。安裝精靈會自動更新；用 `@v0` 引用 workflow 的專案會自動用到最新的發布流程。

### 回報漏洞

**請不要開公開的 issue。** 到 [Security → Report a vulnerability](https://github.com/doraeyi/navetta/security/advisories/new) 私下回報，內容只有維護者看得到。

請盡量附上：

- 受影響的部分（見下方範圍）與版本
- 重現步驟或概念驗證
- 可能造成的影響

收到後會盡快回覆，確認問題後修正並發布新版，再公開說明。回報時**不要附上真的 Apple ID、密碼、GitHub token 或簽名金鑰**。

### 範圍

- **安裝精靈**：Apple ID 密碼、簽名憑證與 GitHub token 的保存方式（Windows 認證管理員）、自動更新的簽章驗證、簽名站
- **發布流程** `release.yml`：GitHub Secrets 的使用方式、下載頁與 `apps.json` 的產生
- **CLI** 與 **`navetta_update` 套件**
- **UDID 服務** `udid-service/`

以下不在範圍內：Apple 免費簽名本身的限制（7 天到期、3 個 App）、Apple 或社群架設的 anisette 伺服器的問題（請回報給各自的維護者）。

### 安全設計

- Apple ID 只從使用者的電腦直接送到 Apple，不經過 Navetta 的伺服器。Navetta 沒有自己的伺服器。
- 登入時，安裝精靈向社群架設的 anisette 伺服器取得 Apple 要求的裝置識別資料，這些伺服器收不到 Apple ID 和密碼。
- 記住的密碼、簽名憑證與 GitHub token 存在 Windows 認證管理員。
- 安裝精靈的更新檔有數位簽章，安裝前用內建公鑰驗證。
- Android 簽名金鑰只存在開發者自己 repo 的 GitHub Secrets。

## English

### Supported versions

Only the latest 0.x release gets security fixes. The installer updates itself, and projects that use the workflow through `@v0` get the latest release pipeline automatically.

### Reporting a vulnerability

**Please don't open a public issue.** Report it privately through [Security → Report a vulnerability](https://github.com/doraeyi/navetta/security/advisories/new); only the maintainers can see it.

Please include, where you can:

- the affected part (see Scope below) and version
- steps to reproduce or a proof of concept
- the possible impact

You'll get a reply as soon as possible. Once confirmed, the fix is released first and the details are published afterwards. **Don't include real Apple IDs, passwords, GitHub tokens or signing keys** in a report.

### Scope

- **Installer**: how Apple ID passwords, signing certificates and GitHub tokens are stored (Windows Credential Manager), update signature verification, the signing station
- **Release pipeline** `release.yml`: how GitHub Secrets are used, and how the download page and `apps.json` are generated
- **CLI** and the **`navetta_update` package**
- **UDID service** `udid-service/`

Out of scope: the limits of Apple's free signing itself (7-day expiry, 3 apps), and problems with Apple's or the community's anisette servers (please report those to their maintainers).

### Security design

- Apple IDs go from the user's PC directly to Apple, never through a Navetta server. Navetta runs no servers of its own.
- At sign-in, the installer gets the device data Apple requires from community-run anisette servers, which never receive the Apple ID or password.
- Remembered passwords, signing certificates and GitHub tokens are kept in Windows Credential Manager.
- Installer updates are signed and verified with a built-in public key before they install.
- Android signing keys live only in the GitHub Secrets of the developer's own repo.

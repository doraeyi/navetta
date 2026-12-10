# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

（Tauri 2 桌面應用，前端是純 HTML/CSS/JS，沒有框架或打包工具；主要跑在 Windows 的 WebView2。）

## Users

兩種使用者，同樣重要，介面分成兩個模式：

- **一般使用者**：拿到開發者給的下載頁，想把 iPhone app 裝上、之後不用管。多半不懂簽名、憑證、UDID。他們在 Windows 電腦前，手邊有 iPhone 和 USB 線。
- **開發者**：用「簽名站」以專用 Apple ID 每週重簽自己的 app、上傳到 GitHub Release，並幫新的 iPhone 第一次接線安裝、核准 UDID 申請。

## Product Purpose

OpenShip 讓沒有付費 Apple 開發者帳號的人，也能把自己的 iOS app 發給別人用。桌面版負責兩件事：

1. 一般使用者：用自己的免費 Apple ID 簽名並安裝 app，到期前在背景自動續簽（Wi‑Fi 或 USB）。
2. 開發者：簽名站自動重簽並上傳，使用者在下載頁按「直接安裝／更新」就能更新。

成功的樣子：使用者每個畫面都知道現在狀態是好是壞、下一步按哪一個。

## Operating Context

- 視窗預設 760×640，最小 560×520；關閉後留在系統匣，背景續簽或簽名時會跳出雙重驗證、憑證上限的對話框。
- 介面語言：繁體中文（預設）與英文，字串集中在 `installer/src/i18n.js`。
- 免費帳號的事實限制：每支 iPhone 第一次一定要 USB 安裝；簽名效期 7 天；免費帳號同時只能有 1 張開發憑證；刪掉該開發者全部 app 會失去信任，要再接線。
- 一般使用者流程：檢查電腦環境（Apple 驅動）→ 接上並信任 iPhone → 登入 Apple ID → 貼下載頁網址選 app → 安裝 → 手機上開開發者模式、信任開發者。
- 簽名站流程：設定（下載頁網址、GitHub token、簽名用 Apple ID）→ 立即簽名並上傳／自動每小時檢查 → 接線安裝新 iPhone → 核准 UDID 申請（選用）。

## Capabilities and Constraints

- 前端只能透過 `window.__TAURI__.core.invoke` 呼叫 Rust 指令，Rust 端的指令、事件名稱與參數不能因為改介面而改變。
- CSP：`default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'`，不能載入外部字型或 CDN。
- `wizard.js`、`i18n.js` 有 `node --test` 測試，純函式與字串 key 的兩種語言要保持對齊。

## Brand Commitments

- 名稱 OpenShip，現有 logo `installer/src/logo.svg`。
- 使用者要求的方向：接近 Apple 原生感（像 macOS 系統設定：淺色為主、圓角群組、跟 iPhone 的感覺一致）。

## Evidence on Hand

沒有客戶見證或數據，介面上不能捏造。

## Product Principles

1. 每個畫面只有一個主要動作，其他動作退到次要位置。
2. 狀態先講結論（好／要注意／壞），再講原因和怎麼修。
3. 一般使用者看不到開發者的東西；開發者的工具集中在自己的模式裡。
4. 名詞用使用者的話（續簽、接線安裝），不暴露 UDID、bundle id 等技術字，除非是開發者模式。
5. Apple 規定只能在手機上做的事，要講清楚在哪裡按、做完怎麼知道成功。

## Accessibility & Inclusion

鍵盤可操作、焦點清楚可見；尊重 `prefers-reduced-motion`；深淺色模式都要可讀。

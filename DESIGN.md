---
name: OpenShip
description: 讓沒有付費開發者帳號的人也能發 iOS app 的桌面工具，外觀接近 macOS 系統設定
colors:
  accent: "#0a7aff"
  accent-hover: "#0062d6"
  accent-soft: "rgb(10 122 255 / 0.12)"
  ground: "#f5f5f7"
  sidebar: "#ebebf0"
  surface: "#ffffff"
  surface-hover: "#f7f7f9"
  text: "#1d1d1f"
  text-2: "#5f5f66"
  text-3: "#6e6e73"
  hairline: "rgb(60 60 67 / 0.14)"
  field: "#ffffff"
  field-border: "rgb(60 60 67 / 0.22)"
  ok: "#1e9e47"
  ok-tile: "#30b354"
  ok-soft: "rgb(48 179 84 / 0.12)"
  warn: "#b25e00"
  warn-tile: "#ff9500"
  warn-soft: "rgb(255 149 0 / 0.14)"
  bad: "#d70015"
  bad-tile: "#ff3b30"
  bad-soft: "rgb(255 59 48 / 0.1)"
  idle-tile: "#8e8e93"
  tile-purple: "#8e44ec"
  tile-teal: "#14a8c4"
  tile-indigo: "#5856d6"
  accent-dark: "#2f8cff"
  accent-hover-dark: "#4c9dff"
  ground-dark: "#1c1c1e"
  sidebar-dark: "#252528"
  surface-dark: "#2c2c2e"
  surface-hover-dark: "#343437"
  text-dark: "#f5f5f7"
  text-2-dark: "#aeaeb4"
  text-3-dark: "#8a8a90"
  field-dark: "#1f1f21"
  ok-dark: "#3fd067"
  warn-dark: "#ffb340"
  bad-dark: "#ff6961"
typography:
  display:
    fontFamily: "-apple-system, 'Segoe UI Variable Text', 'Segoe UI', 'PingFang TC', 'Microsoft JhengHei UI', system-ui, sans-serif"
    fontSize: "1.8rem"
    fontWeight: 700
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "-apple-system, 'Segoe UI Variable Text', 'Segoe UI', 'PingFang TC', 'Microsoft JhengHei UI', system-ui, sans-serif"
    fontSize: "1.55rem"
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "-0.02em"
  title:
    fontFamily: "-apple-system, 'Segoe UI Variable Text', 'Segoe UI', 'PingFang TC', 'Microsoft JhengHei UI', system-ui, sans-serif"
    fontSize: "1.08rem"
    fontWeight: 650
    lineHeight: 1.3
    letterSpacing: "-0.01em"
  body:
    fontFamily: "-apple-system, 'Segoe UI Variable Text', 'Segoe UI', 'PingFang TC', 'Microsoft JhengHei UI', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.5
  body-small:
    fontFamily: "-apple-system, 'Segoe UI Variable Text', 'Segoe UI', 'PingFang TC', 'Microsoft JhengHei UI', system-ui, sans-serif"
    fontSize: "0.84rem"
    fontWeight: 400
  label:
    fontFamily: "-apple-system, 'Segoe UI Variable Text', 'Segoe UI', 'PingFang TC', 'Microsoft JhengHei UI', system-ui, sans-serif"
    fontSize: "0.82rem"
    fontWeight: 600
  mono:
    fontFamily: "ui-monospace, 'Cascadia Mono', Consolas, monospace"
    fontSize: "0.92em"
rounded:
  badge: "6px"
  tile: "7px"
  field: "7px"
  control: "8px"
  group: "12px"
  tile-big: "13px"
  sheet: "14px"
  pill-full: "999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "14px"
  lg: "26px"
  page-x: "32px"
  page-x-narrow: "20px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "#ffffff"
    rounded: "{rounded.control}"
    padding: "4px 14px"
    height: "30px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-secondary:
    backgroundColor: "rgb(127 127 127 / 0.14)"
    textColor: "{colors.text}"
    rounded: "{rounded.control}"
    padding: "4px 14px"
    height: "30px"
  button-plain:
    backgroundColor: "transparent"
    textColor: "{colors.accent}"
    rounded: "{rounded.control}"
    padding: "4px 8px"
  button-destructive-plain:
    backgroundColor: "transparent"
    textColor: "{colors.bad}"
    rounded: "{rounded.control}"
    padding: "2px 6px"
    height: "26px"
  input:
    backgroundColor: "{colors.field}"
    textColor: "{colors.text}"
    rounded: "{rounded.field}"
    padding: "6px 10px"
    height: "32px"
  group:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.group}"
  row:
    padding: "9px 14px"
    height: "44px"
  hero:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.group}"
    padding: "16px 18px"
  status-tile:
    textColor: "#ffffff"
    rounded: "{rounded.tile-big}"
    size: "52px"
  nav-item-current:
    backgroundColor: "{colors.accent}"
    textColor: "#ffffff"
    rounded: "{rounded.tile}"
    padding: "5px 8px"
  badge-ok:
    backgroundColor: "{colors.ok-soft}"
    textColor: "{colors.ok}"
    rounded: "{rounded.badge}"
    padding: "1px 8px"
  sheet:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.sheet}"
    padding: "24px 22px 18px"
    width: "380px"
---

# Design System: OpenShip

## Overview

**Creative North Star: "系統設定裡的一頁"**

OpenShip 桌面版看起來要像 macOS 系統設定多出來的一個面板：左邊是來源清單，右邊每個工作一頁，內容是白色圓角的 inset grouped 清單。介面不自創品牌語彙，而是借用使用者已經在 iPhone 和 Mac 上看慣的東西：彩色圓角方塊圖示、內縮的細分隔線、系統藍的主要按鈕、狀態色只用來說好壞。

密度中等偏緊，接近原生設定 app：清單列最低 44px，內容欄最寬 660px，置中。每一頁都從同一個「狀態列」開始，先講結論（好／要注意／壞），再講一句原因，右邊最多一顆動作按鈕；下面才是細節清單。一般使用者和開發者看的是同一套元件，差別只在側邊欄多一組「開發者」。

深淺色模式都是一等公民：深色模式對應 #1c1c1e 底、#2c2c2e 卡片，陰影換成 0.5px 的亮邊。全部字型都用系統字，不載入外部資源（CSP 也不允許）。

**Key Characteristics:**
- 左側 220px 來源清單＋右側單欄內容，像 macOS 系統設定
- 白色 12px 圓角群組，列之間是內縮細分隔線
- 彩色圓角方塊＋白色線條 SVG 圖示當作導覽與狀態的視覺錨點
- 每頁開頭同一個狀態列元件：狀態色方塊、一句結論、一句原因、最多一顆動作
- 藍色稀有，只給每個畫面唯一的主要動作與選取狀態

## Colors

系統原生的中性灰階，加上一個系統藍和三個只表示狀態的顏色。

### Primary
- **系統藍**（accent，深色模式 accent-dark）：每個畫面唯一的主要按鈕、側邊欄目前所在項目、單選選取、精靈進度條的目前段、焦點外框。淺色 #0a7aff、深色 #2f8cff 都比 Apple 原本的 #0a84ff 略深／略調，是為了讓白字在藍底上達到可讀對比，屬刻意決定。
- **藍色淡底**（accent-soft）：plain 按鈕的 hover、焦點光暈、編號說明的圓形底、選取文字底色。

### Secondary
- **狀態綠**（ok-tile 方塊／ok 文字）：一切正常、已完成的步驟、開啟的開關、效期條的正常段。
- **狀態橙**（warn-tile 方塊／warn 文字）：快到期、暫停、需要注意；warn-soft 當作提醒框底色。
- **狀態紅**（bad-tile 方塊／bad 文字）：過期、失敗、錯誤訊息、破壞性按鈕文字、待處理數量徽章。
- 方塊用較亮的 *-tile 色（配白色圖示），文字用較深的 ok／warn／bad 以確保在白底可讀；深色模式只換文字色。

### Tertiary
- **側邊欄方塊色**（tile-purple 簽名、tile-teal 申請、tile-indigo 簽名站設定，加上藍 App、綠安裝、橙接線、灰設定）：只用在側邊欄與首次開啟的選擇卡，作為每個區域的識別色，不帶狀態意義。

### Neutral
- **淺灰底**（ground）：整個視窗背景。
- **側邊欄灰**（sidebar）：來源清單底色，右側以 hairline 分隔。
- **卡片白**（surface／surface-hover）：群組、狀態列、對話框；可點選清單的 hover 用 surface-hover。
- **主文字**（text）、**次文字**（text-2：說明、副標、群組標題）、**第三層文字**（text-3：群組註腳、placeholder、側邊欄分組標籤）。淺色的 text-3 定為 #6e6e73，確保在 #f5f5f7 上 ≥4.5:1。
- **細分隔線**（hairline）與**欄位邊框**（field-border）：都是半透明灰，深淺模式各自定義。
- **中性灰方塊**（idle-tile）：尚無狀態、說明性清單的圖示。

### Named Rules
**唯一藍鈕原則。** 每個畫面只有一顆藍色主要按鈕：狀態列右側的動作、精靈底部的「繼續」，或清單每列最多一個正向動作（核准、已信任裝置的接線安裝）。其他動作一律灰色次要、plain 文字或 destructive。

**狀態色只講狀態原則。** 綠／橙／紅只表示好／要注意／壞。說明性、列舉性的清單（例如「什麼時候需要接線」）一律用灰色方塊，不借用狀態色裝飾。

**破壞性不填色原則。** 刪除、拒絕、移除用紅字、無底色的 plain 按鈕；需要更明顯時（危險區）才加 hairline 外框，永遠不用紅色實心按鈕。

## Typography

**Display Font:** 系統無襯線（-apple-system／Segoe UI Variable Text，中文退到 PingFang TC／Microsoft JhengHei UI）
**Label/Mono Font:** ui-monospace／Cascadia Mono／Consolas，只用於 UDID、指令、程式碼片段

**Character:** 完全交給作業系統的字，靠字重（600–700）和負字距建立層次，不用裝飾字體。

### Hierarchy
- **Display**（700，1.8rem，-0.02em）：只用在首次開啟的歡迎頁標題。
- **Headline**（700，1.55rem，行高 1.2，-0.02em）：每頁的頁標題。
- **Title**（650，1.08rem，行高 1.3）：狀態列的結論句；對話框標題同級（650，1.1rem）。
- **Body**（400，14px，行高 1.5）：基準字級；說明段落最寬約 62ch。
- **Body small**（0.84rem）：清單副標、meta 資訊、效期文字、錯誤訊息。
- **Label**（600，0.82rem，text-2）：群組標題，在群組上方左側內縮 12px；側邊欄分組標籤更小（0.75rem，text-3）。全部不轉大寫、不加字距。

### Named Rules
**數字對齊原則。** 版本 pill、效期、百分比、驗證碼都用 tabular-nums，數字變動時不跳動。

## Layout

視窗是兩欄 grid：左側 220px 來源清單、右側內容可捲動。內容區每頁一個 section，最寬 660px 置中，內距 26px 32px 40px。由上而下固定是：頁標題 → 狀態列 → （訊息 banner）→ 群組標題 → 群組 → 群組註腳。群組之間以群組標題的 26px 上距分段。

安裝精靈佔滿內容區高度：標題下是「第 n／6 步」文字與 6 段 4px 高的分段進度條，底部是 sticky 的半透明毛玻璃列（ground 88% 混透明＋blur 14px），左邊上一步、右邊「繼續」，不能繼續時旁邊用 text-2 寫原因。

表單欄位是兩欄 grid（標籤 minmax(120px, 34%)＋輸入），說明小字對齊輸入欄。

**窄視窗（≤700px）：** 側邊欄縮成 60px 圖示列，品牌字與分組標籤隱藏；項目文字改為視覺隱藏（仍給螢幕閱讀器），並以 title 當工具提示；數量徽章縮小貼在方塊右上角。內容內距改 20px，表單改單欄，首次開啟的兩張選擇卡改上下排，狀態列的動作按鈕換到第二行靠右。

## Elevation & Depth

以色調分層為主、陰影極輕：底是 ground，卡片是 surface，靠 0.5–3px 的柔和陰影浮起一點點。深色模式不用陰影，改成 0.5px 的白色亮邊。只有對話框真的「浮」在畫面上。

### Shadow Vocabulary
- **卡片**（`box-shadow: 0 0.5px 1px rgb(0 0 0 / 0.06), 0 1px 3px rgb(0 0 0 / 0.05)`；深色 `0 0 0 0.5px rgb(255 255 255 / 0.06)`）：群組、狀態列、搜尋框、banner。
- **對話框**（`box-shadow: 0 12px 40px rgb(0 0 0 / 0.22), 0 2px 8px rgb(0 0 0 / 0.08)`；深色 `0 16px 48px rgb(0 0 0 / 0.55), 0 0 0 0.5px rgb(255 255 255 / 0.08)`）：雙重驗證、憑證上限對話框，背景加 rgb(0 0 0 / 0.28) 遮罩。
- **選擇卡 hover**（`box-shadow: 0 6px 20px rgb(0 0 0 / 0.08), 0 0 0 2px var(--accent)`）：首次開啟的兩張選擇卡，hover 時上浮 1px 並出現藍色外框。

### Named Rules
**平貼原則。** 群組在靜止與 hover 時都不加深陰影；清單 hover 只換 surface-hover 底色。只有首次開啟的選擇卡和對話框會「抬起來」。

## Shapes

一律柔和圓角、沒有直角也沒有藥丸形大按鈕：群組與狀態列 12px，按鈕 8px，輸入框與小方塊 7px，大方塊 13px，對話框與選擇卡 14px，badge／pill 6px。方塊圖示是 Apple 式圓角方形，底部帶一條 inset 暗邊。分隔線是 1px hairline，從文字起點（有方塊時從 52px）內縮開始，右側貼齊邊緣。圓形只用在單選鈕、狀態點、進度勾選與編號。

## Components

### Buttons
系統感、安靜、少量。
- **Shape:** 柔和圓角（8px），最低 30px 高，小尺寸 26px。
- **Primary:** 系統藍底白字，4px 14px 內距，帶一道淡藍投影；hover 換 accent-hover。
- **Secondary（預設）:** 半透明灰底（rgb(127 127 127 / 0.14)），主文字色；hover 加深到 0.22。
- **Plain:** 透明底藍字，hover 出現 accent-soft 底；用於連結式次要動作。
- **Destructive:** 紅字透明底；清單列內用 plain（無外框），危險區用 hairline 外框。
- **Hover / Focus:** 背景 0.15s 過渡、按下 scale(0.98)；焦點是 3px accent-soft 外框加 1px 藍色內圈。停用時透明度 0.4。忙碌時文字前出現旋轉的小圓環。

### Cards / Containers（群組）
- **Corner Style:** 12px。
- **Background:** surface。
- **Shadow Strategy:** 卡片陰影（見 Elevation）。
- **Border:** 無；列之間 1px 內縮 hairline。
- **Internal Padding:** 列 9px 14px、最低 44px；app 列 12px 上下、上對齊。空狀態置中 22px 16px，一行粗體主句加一行說明。

### Inputs / Fields
- **Style:** field 底、1px field-border、7px 圓角、6px 10px 內距、最低 32px。
- **Focus:** 與按鈕相同的 accent-soft 外框＋藍色內圈；搜尋框則是整個容器出現 3px accent-soft 光暈。
- **開關:** iOS 式 38×22px，開啟為狀態綠，滑塊 0.2s 移動。

### Navigation
- **Style:** 側邊欄每項是 26px 彩色方塊＋文字，5px 8px 內距、7px 圓角；分成「我的 iPhone」「開發者」兩組，「設定」固定在底部。
- **States:** hover 是半透明灰底；目前所在項目整條藍底白字；待處理數量用紅色（或橙色）圓角徽章，提醒用藍點。
- **Narrow:** 縮成圖示列（見 Layout）。

### 狀態列（Signature Component）
每頁開頭的同一個元件：三欄 grid——左邊 52px 狀態色大方塊（ok／warn／bad／idle，進行中用藍），中間 Title 級一句結論＋一行 text-2 原因，右邊最多一顆動作按鈕。12px 圓角卡片、16px 18px 內距。方塊是 52px 而非原本構想的 56px，是收尾時調整過的刻意決定。

### 對話框（Sheet）
最寬 380px，14px 圓角，依 macOS alert 的版型：大方塊圖示在標題上方、內容置中、底部兩顆等寬按鈕。圖示在上是刻意的，對齊原生 alert，不要改成左圖右文。

### 進度與說明清單
- **進度清單:** 每列左邊 18px 圓圈：未開始是空框、進行中是藍色旋轉弧、完成是綠底白勾；右邊 tabular 百分比。
- **編號說明:** 22px 藍色淡底圓形編號，文字內縮 50px，列間內縮分隔線。

### Motion
- 狀態列與精靈步驟用 `rise` 進場：只做 translateY(3px) 回到原位，不做透明度，時長 150–280ms，曲線 cubic-bezier(0.22, 1, 0.36, 1)。
- 對話框 pop（scale 0.96＋淡入，0.25s），遮罩淡入 0.2s。
- `prefers-reduced-motion` 時所有動畫與過渡縮到 0.01ms，進行中的圓環改成靜態完整圓。

## Do's and Don'ts

### Do:
- **Do** 每頁都用同一個狀態列開場：狀態色方塊、一句結論、一句原因、最多一顆動作。
- **Do** 每個畫面只放一顆藍色主要按鈕；清單列內最多一個正向藍鈕（例如核准、已信任裝置的接線安裝）。
- **Do** 破壞性動作用紅字無底的 plain 按鈕，危險區才加 hairline 外框。
- **Do** 說明性清單用灰色方塊（idle-tile）當圖示。
- **Do** 方塊圖示一律白色線條 SVG（24×24、1.8 粗細），從 index.html 的 symbol 引用。
- **Do** 文字對比：淺色次要文字最淺用 text-3 #6e6e73；藍底白字用 accent #0a7aff／#2f8cff。
- **Do** 每個新樣式都同時定義深色模式的對應值。

### Don't:
- **Don't** 把多顆藍色按鈕攤在同一個畫面，或讓次要動作也用藍色實心。
- **Don't** 用綠／橙／紅裝飾非狀態的內容。
- **Don't** 用紅色實心按鈕表示破壞性動作。
- **Don't** 把狀態藏在灰色小字裡；狀態一定進狀態列的方塊和結論句。
- **Don't** 讓精靈步驟佔掉側邊欄；步驟只在內容區的分段進度條呈現。
- **Don't** 載入外部字型、圖示庫或 CDN 資源。
- **Don't** 在進場動畫裡做淡入透明度；內容要一開始就可讀。

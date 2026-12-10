---
version: 1
slug: "installer-src-index-html"
primary_target: "installer/src/index.html"
related_targets: []
---

# OpenShip 桌面版（安裝精靈與簽名站）

Scope: installer/src 的整個視窗（index.html、style.css、main.js、i18n.js）。Mode: Operate。
Audience: 一般使用者（裝 app、之後不管）與開發者（簽名站），兩個模式，互不干擾。
Task: 一般使用者完成安裝、看懂續簽狀態；開發者知道現在要不要簽、何時接線安裝、何時核准。
Constraints: Rust 指令與事件不變；CSP 不可載外部資源；中英雙語 key 對齊；視窗最小 560×520。
Pinned: 使用者指定「接近 Apple 原生感（像 macOS 系統設定）」，未跑 concept-seed（direction pinned）。Build path: code-led（Operate）。

## Direction contract

THESIS: 一個像 macOS 系統設定的工作外殼：左側來源清單、每個工作一頁、每頁開頭一個「狀態列」先講結論再給唯一的主要按鈕。拒絕：所有按鈕攤在同一頁、精靈步驟佔掉側邊欄、狀態藏在灰色小字裡。

OWN-WORLD: 淺灰底 #f5f5f7、側邊欄 #ebebf0、白色圓角 10px 的 inset grouped 清單與內縮細分隔線；系統藍 #0a84ff 只給主要動作與選取；綠／橙／紅只表示狀態。側邊欄每項是一顆彩色圓角方塊圖示（藍 App、綠安裝、紫簽名、橙接線、青申請、灰設定），白色線條 SVG。字體用系統無襯線（Segoe UI Variable／-apple-system）。深色模式對應 #1c1c1e／#2c2c2e。

STORY: 打開就知道狀態是好是壞；要處理的事只有一顆藍色按鈕；開發者工具只在開發者區出現。

FIRST VIEWPORT: 左 220px 側邊欄（OpenShip 標誌、「我的 iPhone」「開發者」兩組、底部「設定」）；右側內容最寬 620px：頁標題、狀態列（56px 狀態色方塊圖示＋一句結論＋一句原因＋右側唯一主要按鈕），下面是 grouped 清單。安裝精靈在內容區上方顯示「第 n／6 步」分段進度條，底部固定列放「上一步」與「繼續」，繼續不能按時旁邊寫原因。

FORM: pinned direction（macOS System Settings 語彙），無 seed key（使用者指定方向，未擲骰）。Signature move：每頁同一個狀態列元件，狀態色方塊＋結論句＋唯一主要按鈕。

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

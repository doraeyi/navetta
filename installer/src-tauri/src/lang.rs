//! 精靈的語言：畫面、右下角選單、通知和錯誤訊息都跟著它。
//! 使用者選過就照選的（存在 app 資料夾的 `language` 檔），沒選過就看 Windows 的顯示語言。

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager};

static ENGLISH: AtomicBool = AtomicBool::new(false);
const FILE: &str = "language";

pub fn is_en() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn code() -> &'static str {
    if is_en() { "en" } else { "zh-TW" }
}

/// 中文（不分繁簡）用繁體中文，其他語言都用英文。
fn english_for(tag: &str) -> bool {
    !tag.trim().to_ascii_lowercase().starts_with("zh")
}

/// 啟動時決定語言，要在建立右下角選單之前呼叫。
pub fn init(app: &AppHandle) {
    let saved = app
        .path()
        .app_data_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(FILE)).ok());
    let tag = saved.or_else(sys_locale::get_locale).unwrap_or_default();
    ENGLISH.store(english_for(&tag), Ordering::Relaxed);
}

/// 依目前語言選一句話：`tr!("中文 {x}", "English {x}")`，兩邊都可以直接寫變數名稱。
macro_rules! tr {
    ($zh:literal, $en:literal $(,)?) => {
        if $crate::lang::is_en() {
            format!($en)
        } else {
            format!($zh)
        }
    };
}
pub(crate) use tr;

#[tauri::command]
pub fn get_language() -> &'static str {
    code()
}

#[tauri::command]
pub fn set_language(app: AppHandle, lang: String) {
    ENGLISH.store(english_for(&lang), Ordering::Relaxed);
    if let Ok(dir) = app.path().app_data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(FILE), code());
    }
    crate::background::retitle_tray(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_language_from_tag() {
        assert!(!english_for("zh-TW"));
        assert!(!english_for("zh-Hant-TW"));
        assert!(!english_for(" ZH-CN\n"));
        assert!(english_for("en-US"));
        assert!(english_for("ja-JP"));
        assert!(english_for(""));
    }

    #[test]
    fn translates_with_captured_values() {
        let name = "YiWallet";
        ENGLISH.store(true, Ordering::Relaxed);
        assert_eq!(
            tr!("{name} 已續簽", "{name} re-signed"),
            "YiWallet re-signed"
        );
        ENGLISH.store(false, Ordering::Relaxed);
        assert_eq!(tr!("{name} 已續簽", "{name} re-signed"), "YiWallet 已續簽");
    }
}

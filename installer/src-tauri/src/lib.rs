//! Navetta 安裝精靈：接上 iPhone、登入 Apple ID，把開發者的 app 直接裝進手機，
//! 之後常駐在右下角，app 到期前自動重新簽名。
//!
//! 檢查環境、列出裝置、讀啟動參數在這個檔案；
//! 登入與簽名安裝在 `sideload.rs`，自動續簽在 `background.rs`，續簽清單在 `apps.rs`。

mod apps;
mod background;
mod lang;
mod local;
mod sideload;
mod station;
mod update;

use lang::tr;
use navetta_core::usbmuxd;
use serde::Serialize;
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

#[derive(Serialize)]
struct Environment {
    service_ok: bool,
    message: String,
}

#[derive(Serialize)]
struct DeviceView {
    udid: String,
    connection: String,
    name: String,
    ios_version: String,
    product_type: String,
    trusted: bool,
}

/// 精靈裡可以打開的網址只有這幾個，避免畫面被注入時被拿去開任意網址。
fn link_for(key: &str) -> Option<&'static str> {
    Some(match key {
        // Microsoft Store 的「Apple 裝置」app
        "apple-devices" => "ms-windows-store://pdp/?ProductId=9NP83LWLPZ9K",
        "itunes" => "https://www.apple.com/itunes/",
        _ => return None,
    })
}

/// 從啟動參數找開發者的 source：`--source <網址>` 或 `--source=<網址>`。
pub fn source_from_args<I: IntoIterator<Item = String>>(args: I) -> Option<String> {
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        if a == "--source" {
            return it
                .next()
                .map(|u| normalize_source_url(&u))
                .filter(|u| valid_source_url(u));
        }
        if let Some(u) = a.strip_prefix("--source=") {
            return Some(normalize_source_url(u)).filter(|u| valid_source_url(u));
        }
    }
    None
}

/// 使用者常會直接貼下載頁網址，這裡補成 apps.json：
/// - 沒寫 https:// 就補上
/// - 已經指到 .json 就照用
/// - 其他情況去掉 ?、#、結尾的 index.html，再接上 apps.json
pub fn normalize_source_url(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() {
        return String::new();
    }
    let url = if input.contains("://") {
        input.to_string()
    } else {
        format!("https://{input}")
    };
    let base = url.split(['?', '#']).next().unwrap_or_default();
    if base.to_ascii_lowercase().ends_with(".json") {
        return url;
    }
    let base = base.strip_suffix("index.html").unwrap_or(base);
    let slash = if base.ends_with('/') { "" } else { "/" };
    format!("{base}{slash}apps.json")
}

/// source 一定要是 https，而且不能夾帶空白或控制字元。
pub fn valid_source_url(url: &str) -> bool {
    url.starts_with("https://")
        && url.len() > "https://x".len()
        && url.len() < 2048
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[tauri::command]
async fn environment() -> Environment {
    let result = tauri::async_runtime::spawn_blocking(usbmuxd::list_devices).await;
    match result {
        Ok(Ok(_)) => Environment {
            service_ok: true,
            message: tr!("Apple 裝置服務正常", "Apple device service is running"),
        },
        Ok(Err(e)) => Environment {
            service_ok: false,
            message: e.to_string(),
        },
        Err(e) => Environment {
            service_ok: false,
            message: e.to_string(),
        },
    }
}

#[tauri::command]
async fn devices() -> Result<Vec<DeviceView>, String> {
    // usbmuxd 是同步 I/O，丟到背景執行緒避免卡住畫面
    tauri::async_runtime::spawn_blocking(|| {
        let list = usbmuxd::list_devices().map_err(|e| e.to_string())?;
        Ok(list
            .into_iter()
            .map(|d| {
                let info = usbmuxd::device_info(d.device_id).unwrap_or_default();
                let trusted = matches!(usbmuxd::read_pair_record(&d.udid), Ok(Some(_)));
                DeviceView {
                    udid: d.udid,
                    connection: d.connection,
                    name: info.name,
                    ios_version: info.ios_version,
                    product_type: info.product_type,
                    trusted,
                }
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_link(app: tauri::AppHandle, key: String) -> Result<(), String> {
    let url = link_for(&key).ok_or_else(|| tr!("不認得的連結", "Unknown link"))?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn initial_source() -> Option<String> {
    source_from_args(std::env::args().skip(1))
}

/// 有在管理的 app 時，按關閉只把視窗藏起來，精靈繼續在右下角自動續簽。
fn keeps_running(app: &tauri::AppHandle) -> bool {
    !background::load_list(app).is_empty() || station::configured(app)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 已經在背景執行時再打開精靈，就把原本的視窗叫出來，不開第二個
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            background::show_main(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![background::BACKGROUND_ARG]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(sideload::InstallState::default())
        .manage(local::PickedIpa::default())
        .manage(station::StationState::default())
        .setup(|app| {
            lang::init(app.handle());
            background::build_tray(app)?;
            background::migrate_legacy_autostart(app.handle());
            background::spawn_scheduler(app.handle().clone());
            let hidden = std::env::args().any(|a| a == background::BACKGROUND_ARG);
            if !hidden && let Some(w) = app.get_webview_window("main") {
                w.show()?;
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && keeps_running(window.app_handle())
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            environment,
            devices,
            open_link,
            initial_source,
            sideload::apple_login,
            sideload::apple_login_saved,
            sideload::saved_apple_id,
            sideload::apple_logout,
            sideload::answer_two_factor,
            sideload::answer_max_certs,
            sideload::source_apps,
            sideload::install_from_source,
            local::pick_ipa,
            local::install_local,
            sideload::developer_mode,
            sideload::reveal_developer_mode,
            background::managed_apps,
            background::refresh_app,
            background::forget_app,
            background::autostart_enabled,
            background::set_autostart,
            station::station_status,
            station::station_setup,
            station::station_sign_now,
            station::station_requests,
            station::station_approve,
            station::station_reject,
            station::station_usb_install,
            station::station_reset,
            lang::get_language,
            lang::set_language,
            update::check_update,
            update::install_update
        ])
        .build(tauri::generate_context!())
        .expect("Navetta 安裝精靈啟動失敗")
        .run(|app, event| {
            // 最後一個視窗關掉時，有在管理 app 就繼續待在右下角
            if let tauri::RunEvent::ExitRequested {
                api, code: None, ..
            } = event
                && keeps_running(app)
            {
                api.prevent_exit();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn reads_source_argument() {
        let url = "https://u.github.io/r/apps.json";
        assert_eq!(
            source_from_args(args(&["--source", url])).as_deref(),
            Some(url)
        );
        assert_eq!(
            source_from_args(args(&["x", &format!("--source={url}")])).as_deref(),
            Some(url)
        );
        assert_eq!(
            source_from_args(args(&["--source", "http://insecure"])),
            None
        );
        assert_eq!(source_from_args(args(&["--source"])), None);
        assert_eq!(source_from_args(args(&[])), None);
    }

    #[test]
    fn completes_download_page_urls() {
        let want = "https://u.github.io/app/apps.json";
        for input in [
            "https://u.github.io/app/",
            "https://u.github.io/app",
            " u.github.io/app/ ",
            "https://u.github.io/app/index.html",
            "https://u.github.io/app/?from=qr#ios",
            "https://u.github.io/app/apps.json",
        ] {
            assert_eq!(normalize_source_url(input), want, "{input}");
        }
        assert_eq!(
            normalize_source_url("https://a.io/feed/source.JSON?v=2"),
            "https://a.io/feed/source.JSON?v=2"
        );
        assert_eq!(normalize_source_url("   "), "");
        assert_eq!(
            normalize_source_url("http://a.io/"),
            "http://a.io/apps.json"
        );
        assert!(!valid_source_url(&normalize_source_url("http://a.io/")));
        assert_eq!(
            source_from_args(args(&["--source", "u.github.io/app"])).as_deref(),
            Some(want)
        );
    }

    #[test]
    fn validates_urls() {
        assert!(valid_source_url("https://a.io/apps.json"));
        assert!(!valid_source_url("https://"));
        assert!(!valid_source_url("https://a.io/a b"));
        assert!(!valid_source_url("javascript:alert(1)"));
        assert!(!valid_source_url("ftp://x"));
    }

    #[test]
    fn only_known_links_open() {
        assert!(link_for("itunes").unwrap().starts_with("https://"));
        assert!(link_for("https://evil.example").is_none());
    }
}

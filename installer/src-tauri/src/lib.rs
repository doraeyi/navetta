//! OpenShip 安裝精靈：接上 iPhone、登入 Apple ID，一鍵裝好 SideStore 並加入開發者的 app 來源。
//!
//! 檢查環境、列出裝置、產生 source QR code 在這個檔案；
//! 登入 Apple ID、簽名安裝 SideStore、放配對檔在 `sideload.rs`。

mod sideload;
mod update;

use openship_core::{site::encode_component, usbmuxd};
use serde::Serialize;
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

#[derive(Serialize)]
struct SourceQr {
    svg: String,
    sidestore_link: String,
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
            return it.next().filter(|u| valid_source_url(u));
        }
        if let Some(u) = a.strip_prefix("--source=") {
            return Some(u.to_string()).filter(|u| valid_source_url(u));
        }
    }
    None
}

/// source 一定要是 https，而且不能夾帶空白或控制字元。
pub fn valid_source_url(url: &str) -> bool {
    url.starts_with("https://")
        && url.len() > "https://x".len()
        && url.len() < 2048
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

pub fn sidestore_link(url: &str) -> Result<String, String> {
    if !valid_source_url(url) {
        return Err("來源網址要以 https:// 開頭，例如 https://user.github.io/app/apps.json".into());
    }
    Ok(format!("sidestore://source?url={}", encode_component(url)))
}

pub fn qr_svg(text: &str) -> Result<String, String> {
    let code = qrcode::QrCode::new(text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .build())
}

#[tauri::command]
async fn environment() -> Environment {
    let result = tauri::async_runtime::spawn_blocking(usbmuxd::list_devices).await;
    match result {
        Ok(Ok(_)) => Environment {
            service_ok: true,
            message: "Apple 裝置服務正常".into(),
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
    let url = link_for(&key).ok_or("不認得的連結")?;
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn initial_source() -> Option<String> {
    source_from_args(std::env::args().skip(1))
}

#[tauri::command]
fn source_qr(url: String) -> Result<SourceQr, String> {
    let link = sidestore_link(url.trim())?;
    Ok(SourceQr {
        svg: qr_svg(&link)?,
        sidestore_link: link,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(sideload::InstallState::default())
        .invoke_handler(tauri::generate_handler![
            environment,
            devices,
            open_link,
            initial_source,
            source_qr,
            sideload::apple_login,
            sideload::apple_logout,
            sideload::answer_two_factor,
            sideload::answer_max_certs,
            sideload::install_sidestore,
            sideload::developer_mode,
            sideload::reveal_developer_mode,
            update::check_update,
            update::install_update
        ])
        .run(tauri::generate_context!())
        .expect("OpenShip 安裝精靈啟動失敗");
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
    fn validates_urls() {
        assert!(valid_source_url("https://a.io/apps.json"));
        assert!(!valid_source_url("https://"));
        assert!(!valid_source_url("https://a.io/a b"));
        assert!(!valid_source_url("javascript:alert(1)"));
        assert_eq!(
            sidestore_link("https://u.github.io/r/apps.json").unwrap(),
            "sidestore://source?url=https%3A%2F%2Fu.github.io%2Fr%2Fapps.json"
        );
        assert!(sidestore_link("ftp://x").is_err());
    }

    #[test]
    fn makes_qr_svg() {
        let svg = qr_svg("sidestore://source?url=https%3A%2F%2Fa.io").unwrap();
        assert!(svg.contains("<svg"));
    }

    #[test]
    fn only_known_links_open() {
        assert!(link_for("itunes").unwrap().starts_with("https://"));
        assert!(link_for("https://evil.example").is_none());
    }
}

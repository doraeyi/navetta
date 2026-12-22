//! 在背景自動續簽：精靈常駐在右下角，定時檢查哪些 app 快到期，
//! iPhone 跟電腦連在同一個 Wi‑Fi（或接著 USB）時就自動重新簽名。

use std::{sync::Mutex, time::Duration};

use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, State,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_notification::NotificationExt as _;

use crate::{
    apps::{self, ManagedApp},
    lang::tr,
    sideload::{self, InstallError, InstallState},
};

/// 開機自動啟動時帶的參數：不開視窗，只在背景續簽。
pub const BACKGROUND_ARG: &str = "--background";
/// 第一次檢查等開機後一分鐘，避免跟其他開機程式搶資源。
const FIRST_CHECK: Duration = Duration::from_secs(60);
const CHECK_EVERY: Duration = Duration::from_secs(15 * 60);
const REFRESH_EVENT: &str = "navetta://refresh-progress";

/// 清單檔只能同時有一個人寫。
static LIST_LOCK: Mutex<()> = Mutex::new(());
/// 同時只跑一輪續簽檢查。
static CHECKING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn list_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|d| apps::file_in(&d))
}

pub fn load_list(app: &AppHandle) -> Vec<ManagedApp> {
    list_path(app).map(|p| apps::load(&p)).unwrap_or_default()
}

/// 讀出清單、修改、存回去，並通知畫面重新整理。
pub fn update_list(app: &AppHandle, change: impl FnOnce(&mut Vec<ManagedApp>)) {
    let Some(path) = list_path(app) else { return };
    {
        let _guard = LIST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut list = apps::load(&path);
        change(&mut list);
        let _ = apps::save(&path, &list);
    }
    let _ = app.emit("navetta://apps-changed", ());
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub(crate) fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app.notification().builder().title(title).body(body).show();
}

/// 到期日顯示成台灣時間的「月/日」。
pub(crate) fn date_text(ts: i64) -> String {
    let (_, m, d) = civil_from_days((ts + 8 * 3600).div_euclid(apps::DAY));
    format!("{m}/{d}")
}

/// 把 1970-01-01 起算的天數換成年月日（Howard Hinnant 的演算法）。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 改名前的產品名稱。舊版把開機自動執行登記在這個名字下。
#[cfg(windows)]
const LEGACY_AUTOSTART: &str = "OpenShip Installer";

/// 從 OpenShip 升級上來時，把舊名字的開機自動執行換成新名字，
/// 免得開機時跑起還留在電腦上的舊版，也保留使用者原本「開機時執行」的選擇。
#[cfg(windows)]
pub fn migrate_legacy_autostart(app: &AppHandle) {
    use std::os::windows::process::CommandExt as _;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let reg = |action: &str| {
        std::process::Command::new("reg")
            .args([action, RUN_KEY, "/v", LEGACY_AUTOSTART])
            .args((action == "delete").then_some("/f"))
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .is_ok_and(|s| s.success())
    };
    if reg("query") && reg("delete") {
        let _ = app.autolaunch().enable();
    }
}

#[cfg(not(windows))]
pub fn migrate_legacy_autostart(_app: &AppHandle) {}

/// 第一次裝好 app 後：打開開機自動啟動，之後才能在背景續簽。
pub fn after_first_install(app: &AppHandle) {
    let _ = app.autolaunch().enable();
}

/// 目前接著（USB 或同一個 Wi‑Fi）的 iPhone。
async fn connected_udids() -> Vec<String> {
    let Ok(mut mux) = idevice::usbmuxd::UsbmuxdConnection::default().await else {
        return Vec::new();
    };
    mux.get_devices()
        .await
        .map(|list| list.into_iter().map(|d| d.udid).collect())
        .unwrap_or_default()
}

/// 該不該續簽：快到期了，或開發者發了新版。
async fn wants_refresh(app: &mut ManagedApp, now: i64, force: bool) -> bool {
    if force || app.needs_refresh(now) {
        return true;
    }
    if !app.should_check_source(now) {
        return false;
    }
    app.checked_at = Some(now);
    match sideload::fetch_source(&app.source_url).await {
        Ok(list) => list
            .iter()
            .any(|s| s.bundle_id == app.bundle_id && s.version != app.version),
        Err(_) => false,
    }
}

/// 跑一輪檢查。force 為 true 時（使用者按「立即續簽」）不管期限，連得到的都重簽。
/// 回傳這輪成功續簽了幾個 app。
pub async fn check_once(app: &AppHandle, force: bool) -> usize {
    let Ok(_running) = CHECKING.try_lock() else {
        return 0;
    };
    let list = load_list(app);
    if list.is_empty() {
        return 0;
    }
    let connected = connected_udids().await;
    let state: State<'_, InstallState> = app.state();
    let mut done = 0;

    for mut item in list {
        let now = sideload::now();
        let reachable = connected.contains(&item.udid);
        let due = reachable
            && (force || item.may_retry(now))
            && wants_refresh(&mut item, now, force).await;

        if due {
            item.last_attempt = Some(now);
            let result = match sideload::ensure_loader(app, &state).await {
                Ok(mut guard) => {
                    let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
                    sideload::sign_and_install(
                        app,
                        loader,
                        &item.udid,
                        &item.source_url,
                        &item.bundle_id,
                        REFRESH_EVENT,
                    )
                    .await
                }
                Err(e) => Err(e),
            };
            match result {
                Ok(fresh) => {
                    let (name, date) = (&fresh.name, date_text(fresh.expires_at()));
                    notify(
                        app,
                        &tr!("{name} 已自動續簽", "{name} was re-signed"),
                        &tr!(
                            "可以用到 {date}，之後精靈會再自動續簽。",
                            "It works until {date}. Navetta will re-sign it again before then."
                        ),
                    );
                    update_list(app, |l| apps::upsert(l, fresh));
                    done += 1;
                    continue;
                }
                Err(e) => item.last_error = Some(friendly(&e)),
            }
        }

        if item.should_warn(now) && !item.is_expired(now) {
            item.warned_at = Some(now);
            let reason = if reachable {
                item.last_error.clone().unwrap_or_default()
            } else {
                tr!(
                    "請讓 iPhone 跟這台電腦連同一個 Wi‑Fi，或用 USB 線接上，精靈會自動續簽。",
                    "Put your iPhone on the same Wi‑Fi as this PC, or plug it in, and Navetta will re-sign it."
                )
            };
            let (name, date) = (&item.name, date_text(item.expires_at()));
            notify(
                app,
                &tr!("{name} 快到期了", "{name} is about to expire"),
                &tr!("{date} 到期。{reason}", "Expires {date}. {reason}"),
            );
        }
        let snapshot = item.clone();
        update_list(app, |l| {
            // 只更新紀錄，不覆蓋這段時間內使用者重新安裝的結果
            if apps::find(l, &snapshot.udid, &snapshot.bundle_id)
                .is_some_and(|old| old.signed_at == snapshot.signed_at)
            {
                apps::upsert(l, snapshot);
            }
        });
    }
    done
}

fn not_found() -> String {
    tr!(
        "找不到 iPhone。請讓手機跟這台電腦連同一個 Wi‑Fi，或用 USB 線接上。",
        "Can't find the iPhone. Put it on the same Wi‑Fi as this PC, or plug it in with USB."
    )
}

fn friendly(e: &InstallError) -> String {
    e.message().lines().next().unwrap_or_default().to_string()
}

/// 背景排程：開機一分鐘後檢查一次，之後每 15 分鐘一次。
pub fn spawn_scheduler(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            check_once(&app, false).await;
            crate::station::check(&app).await;
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}

/// 右下角選單的項目，切換語言時要改文字。
struct TrayMenu {
    open: MenuItem<tauri::Wry>,
    refresh: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

fn tray_texts() -> [String; 4] {
    [
        tr!("開啟 Navetta", "Open Navetta"),
        tr!("立即續簽", "Re-sign now"),
        tr!("結束（不再自動續簽）", "Quit (stops auto re-signing)"),
        tr!(
            "Navetta：自動續簽 iPhone app",
            "Navetta: keeps your iPhone apps signed"
        ),
    ]
}

/// 切換語言後，把右下角選單和提示換成新的語言。
pub fn retitle_tray(app: &AppHandle) {
    let [open, refresh, quit, tooltip] = tray_texts();
    if let Some(menu) = app.try_state::<TrayMenu>() {
        let _ = menu.open.set_text(open);
        let _ = menu.refresh.set_text(refresh);
        let _ = menu.quit.set_text(quit);
    }
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_tooltip(Some(tooltip));
    }
}

/// 右下角的圖示：點一下打開視窗，右鍵有選單。
pub fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let [open_text, refresh_text, quit_text, tooltip] = tray_texts();
    let open = MenuItem::with_id(app, "open", open_text, true, None::<&str>)?;
    let refresh = MenuItem::with_id(app, "refresh", refresh_text, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_text, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &refresh, &quit])?;
    app.manage(TrayMenu {
        open: open.clone(),
        refresh: refresh.clone(),
        quit: quit.clone(),
    });
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip(tooltip)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "refresh" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let n = check_once(&app, true).await;
                    if n == 0 {
                        notify(
                            &app,
                            &tr!("沒有續簽任何 app", "No apps were re-signed"),
                            &not_found(),
                        );
                    }
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

// ───── 給畫面用的指令 ─────

#[derive(Serialize)]
pub struct AppView {
    udid: String,
    device_name: String,
    bundle_id: String,
    name: String,
    icon_url: Option<String>,
    version: String,
    signed_at: i64,
    expires_at: i64,
    expired: bool,
    connected: bool,
    last_error: Option<String>,
}

#[tauri::command]
pub async fn managed_apps(app: AppHandle) -> Vec<AppView> {
    let connected = connected_udids().await;
    let now = sideload::now();
    load_list(&app)
        .into_iter()
        .map(|a| AppView {
            connected: connected.contains(&a.udid),
            expires_at: a.expires_at(),
            expired: a.is_expired(now),
            udid: a.udid,
            device_name: a.device_name,
            bundle_id: a.bundle_id,
            name: a.name,
            icon_url: a.icon_url,
            version: a.version,
            signed_at: a.signed_at,
            last_error: a.last_error,
        })
        .collect()
}

/// 手動續簽一個 app，結果直接回給畫面。
#[tauri::command]
pub async fn refresh_app(
    app: AppHandle,
    state: State<'_, InstallState>,
    udid: String,
    bundle_id: String,
) -> Result<(), InstallError> {
    let list = load_list(&app);
    let item = apps::find(&list, &udid, &bundle_id)
        .cloned()
        .ok_or_else(|| {
            InstallError::new(
                "other",
                tr!("清單裡沒有這個 app", "This app isn't in the list"),
            )
        })?;
    if !connected_udids().await.contains(&udid) {
        return Err(InstallError::new("device", not_found()));
    }
    let mut guard = sideload::ensure_loader(&app, &state).await?;
    let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
    let result = sideload::sign_and_install(
        &app,
        loader,
        &item.udid,
        &item.source_url,
        &item.bundle_id,
        REFRESH_EVENT,
    )
    .await;
    drop(guard);
    match result {
        Ok(fresh) => {
            update_list(&app, |l| apps::upsert(l, fresh));
            Ok(())
        }
        Err(e) => {
            let msg = friendly(&e);
            update_list(&app, |l| {
                if let Some(a) = l
                    .iter_mut()
                    .find(|a| a.udid == udid && a.bundle_id == bundle_id)
                {
                    a.last_error = Some(msg);
                    a.last_attempt = Some(sideload::now());
                }
            });
            Err(e)
        }
    }
}

/// 不再自動續簽這個 app（手機上的 app 不會被刪掉，只是 7 天後會打不開）。
#[tauri::command]
pub fn forget_app(app: AppHandle, udid: String, bundle_id: String) {
    update_list(&app, |l| apps::remove(l, &udid, &bundle_id));
    crate::local::prune(&app);
}

#[tauri::command]
pub fn autostart_enabled(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_days_to_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_819), (2027, 1, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
    }

    #[test]
    fn shows_dates_in_taiwan_time() {
        // 2026-12-07 20:00 UTC 在台灣已經是 12/8
        let ts = 20_794 * apps::DAY + 20 * 3600;
        assert_eq!(date_text(ts), "12/8");
    }
}

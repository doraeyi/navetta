//! 安裝精靈自己的自動更新：到 GitHub Release 的 latest.json 查最新版，
//! 下載後先用內建的公鑰驗證簽章，確認是 OpenShip 發的才安裝。

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

use crate::lang::tr;

#[derive(Serialize)]
pub struct UpdateInfo {
    current: String,
    /// 有新版時是新版本號，已是最新則為 None
    latest: Option<String>,
    notes: Option<String>,
}

#[derive(Serialize, Clone)]
struct UpdateProgress {
    downloaded: u64,
    total: Option<u64>,
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| {
            tr!(
                "檢查更新失敗，請確認網路連線。（{e}）",
                "Couldn't check for updates. Check your internet connection. ({e})"
            )
        })?;
    Ok(UpdateInfo {
        current,
        latest: update.as_ref().map(|u| u.version.clone()),
        notes: update.and_then(|u| u.body),
    })
}

/// 下載並安裝新版。Windows 上安裝程式會自動關閉精靈、裝好後再開啟。
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| tr!("檢查更新失敗：{e}", "Couldn't check for updates: {e}"))?
        .ok_or_else(|| tr!("已經是最新版本", "You already have the latest version"))?;
    let mut downloaded = 0u64;
    let emitter = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = emitter.emit(
                    "openship://update-progress",
                    UpdateProgress { downloaded, total },
                );
            },
            || {},
        )
        .await
        .map_err(|e| tr!("更新失敗：{e}", "Update failed: {e}"))?;
    app.restart()
}

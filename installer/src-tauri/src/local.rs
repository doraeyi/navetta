//! 安裝電腦裡的 IPA 檔：不經過下載頁，適合還沒公開發布、只想自己測試的 app。
//!
//! 使用者選的路徑只留在 Rust 端，畫面拿不到也指定不了路徑。裝好後留一份 IPA 在
//! app 資料夾，原本的檔案搬走或刪掉也能自動續簽。

use std::{
    io::{Read, Seek},
    path::{Path, PathBuf},
    sync::Mutex,
};

use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::{
    apps::{self, LOCAL_SOURCE, SourceApp},
    lang::tr,
    sideload::{self, InstallError, InstallState},
};

/// Info.plist 正常只有幾 KB，超過這個大小就不讀，避免壞檔吃光記憶體。
const MAX_PLIST: u64 = 4 * 1024 * 1024;

/// 使用者最後一次選的 IPA。
#[derive(Default)]
pub struct PickedIpa(Mutex<Option<PathBuf>>);

fn bad_ipa(detail: impl std::fmt::Display) -> InstallError {
    InstallError::new(
        "ipa",
        tr!(
            "這個檔案不是可以安裝的 IPA。如果下載到的是 zip，請先解壓縮，再選裡面的 .ipa。\n\n詳細訊息：{detail}",
            "This file isn't an installable IPA. If you downloaded a zip, extract it first and choose the .ipa inside.\n\nDetails: {detail}"
        ),
    )
}

fn file_error(e: impl std::fmt::Display) -> InstallError {
    InstallError::new(
        "ipa",
        tr!(
            "無法讀取或複製 IPA 檔案。\n\n詳細訊息：{e}",
            "Couldn't read or copy the IPA file.\n\nDetails: {e}"
        ),
    )
}

/// 主程式的 Info.plist：剛好是 `Payload/<名稱>.app/Info.plist`，不含擴充功能的。
fn is_main_plist(name: &str) -> bool {
    let parts: Vec<_> = name.split('/').collect();
    matches!(parts[..], ["Payload", app, "Info.plist"] if app.ends_with(".app"))
}

/// 從 IPA 的 Info.plist 讀出名稱、bundle id 與版本。
fn parse_ipa(reader: impl Read + Seek, size: u64) -> Result<SourceApp, String> {
    let mut zip = zip::ZipArchive::new(reader).map_err(|e| e.to_string())?;
    let index = (0..zip.len())
        .find(|&i| {
            zip.by_index_raw(i)
                .is_ok_and(|f| f.name().is_ok_and(|n| is_main_plist(&n)))
        })
        .ok_or("Payload/*.app/Info.plist not found")?;
    let mut bytes = Vec::new();
    zip.by_index(index)
        .map_err(|e| e.to_string())?
        .take(MAX_PLIST)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let info: plist::Dictionary = plist::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let text = |key: &str| {
        info.get(key)
            .and_then(|v| v.as_string())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let bundle_id = text("CFBundleIdentifier").ok_or("CFBundleIdentifier is missing")?;
    Ok(SourceApp {
        name: text("CFBundleDisplayName")
            .or_else(|| text("CFBundleName"))
            .unwrap_or_else(|| bundle_id.clone()),
        version: text("CFBundleShortVersionString").unwrap_or_default(),
        bundle_id,
        download_url: String::new(),
        icon_url: None,
        size: Some(size),
    })
}

async fn read_ipa(path: &Path) -> Result<SourceApp, InstallError> {
    let path = path.to_path_buf();
    tauri::async_runtime::spawn_blocking(move || {
        let file = std::fs::File::open(&path).map_err(file_error)?;
        let size = file.metadata().map_err(file_error)?.len();
        parse_ipa(std::io::BufReader::new(file), size).map_err(bad_ipa)
    })
    .await
    .map_err(file_error)?
}

fn store_dir(app: &AppHandle) -> Result<PathBuf, InstallError> {
    Ok(app
        .path()
        .app_data_dir()
        .map_err(file_error)?
        .join("local-ipa"))
}

fn stored_name(bundle_id: &str) -> String {
    format!("{}.ipa", sideload::safe_name(bundle_id))
}

/// 續簽時用上次安裝留下來的那一份。
pub async fn stored(
    app: &AppHandle,
    bundle_id: &str,
) -> Result<(SourceApp, PathBuf), InstallError> {
    let path = store_dir(app)?.join(stored_name(bundle_id));
    if !path.is_file() {
        return Err(InstallError::new(
            "ipa",
            tr!(
                "找不到上次安裝的 IPA，請到「安裝 App」重新選擇檔案。",
                "The IPA from the last install is gone. Choose the file again under \"Install an app\"."
            ),
        ));
    }
    Ok((read_ipa(&path).await?, path))
}

/// 清掉已經沒有任何 iPhone 在用的 IPA。
pub fn prune(app: &AppHandle) {
    let Ok(dir) = store_dir(app) else { return };
    let used: Vec<String> = crate::background::load_list(app)
        .iter()
        .filter(|a| a.is_local())
        .map(|a| stored_name(&a.bundle_id))
        .collect();
    prune_dir(&dir, &used);
}

/// 只動 .ipa，正在安裝的暫存檔（.ipa.new）留著。
fn prune_dir(dir: &Path, used: &[String]) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".ipa") && !used.contains(&name) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// 開檔案視窗選 IPA，回傳裡面的 app 資訊；按取消回傳 None。
#[tauri::command]
pub async fn pick_ipa(
    window: WebviewWindow,
    picked: State<'_, PickedIpa>,
) -> Result<Option<SourceApp>, InstallError> {
    let Some(file) = rfd::AsyncFileDialog::new()
        .set_title(tr!("選擇 IPA 檔案", "Choose an IPA file"))
        .add_filter("IPA", &["ipa"])
        .set_parent(&window)
        .pick_file()
        .await
    else {
        return Ok(None);
    };
    let path = file.path().to_path_buf();
    let info = read_ipa(&path).await?;
    *picked.0.lock().unwrap() = Some(path);
    Ok(Some(info))
}

/// 安裝剛才選的 IPA，裝好後加進自動續簽清單。
#[tauri::command]
pub async fn install_local(
    app: AppHandle,
    state: State<'_, InstallState>,
    picked: State<'_, PickedIpa>,
    udid: String,
) -> Result<(), InstallError> {
    let path = picked.0.lock().unwrap().clone().ok_or_else(|| {
        InstallError::new("ipa", tr!("請先選擇 IPA 檔案", "Choose an IPA file first"))
    })?;
    let mut guard = sideload::ensure_loader(&app, &state).await?;
    let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");

    let source = read_ipa(&path).await?;
    let dir = store_dir(&app)?;
    tokio::fs::create_dir_all(&dir).await.map_err(file_error)?;
    let target = dir.join(stored_name(&source.bundle_id));
    // 先放暫存檔，裝成功才取代舊的：失敗時原本裝好的那版還能繼續續簽
    let staged = target.with_extension("ipa.new");
    tokio::fs::copy(&path, &staged).await.map_err(file_error)?;

    let result = sideload::install_ipa(
        &app,
        loader,
        &udid,
        LOCAL_SOURCE,
        source,
        staged.clone(),
        "navetta://install-progress",
    )
    .await;
    let managed = match result {
        Ok(managed) => managed,
        Err(e) => {
            let _ = tokio::fs::remove_file(&staged).await;
            return Err(e);
        }
    };
    let kept = tokio::fs::rename(&staged, &target).await;
    crate::background::update_list(&app, |list| apps::upsert(list, managed));
    drop(guard);
    crate::background::after_first_install(&app);
    kept.map_err(file_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    fn plist_xml(pairs: &[(&str, &str)]) -> String {
        let body: String = pairs
            .iter()
            .map(|(k, v)| format!("<key>{k}</key><string>{v}</string>"))
            .collect();
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict>{body}</dict></plist>"
        )
    }

    fn ipa(files: &[(&str, &str)]) -> Cursor<Vec<u8>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, body) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap()
    }

    #[test]
    fn reads_main_app_not_extension() {
        let widget = plist_xml(&[("CFBundleIdentifier", "dev.a.app.Widget")]);
        let main = plist_xml(&[
            ("CFBundleIdentifier", "dev.a.app"),
            ("CFBundleDisplayName", "員工菜單"),
            ("CFBundleName", "staff_menu"),
            ("CFBundleShortVersionString", "1.0.0"),
        ]);
        let file = ipa(&[
            ("Payload/Runner.app/PlugIns/W.appex/Info.plist", &widget),
            ("Payload/Runner.app/Info.plist", &main),
        ]);
        let app = parse_ipa(file, 42).unwrap();
        assert_eq!(app.bundle_id, "dev.a.app");
        assert_eq!(app.name, "員工菜單");
        assert_eq!(app.version, "1.0.0");
        assert_eq!(app.size, Some(42));
    }

    #[test]
    fn rejects_files_that_are_not_apps() {
        assert!(parse_ipa(Cursor::new(b"nope".to_vec()), 4).is_err());
        // GitHub Actions 下載的 zip：裡面包著 IPA，本身不是 IPA
        assert!(parse_ipa(ipa(&[("staff-menu.ipa", "x")]), 1).is_err());
        let no_id = plist_xml(&[("CFBundleName", "A")]);
        assert!(parse_ipa(ipa(&[("Payload/A.app/Info.plist", &no_id)]), 1).is_err());
    }

    #[test]
    fn falls_back_when_names_are_missing() {
        let main = plist_xml(&[("CFBundleIdentifier", "dev.a.app")]);
        let app = parse_ipa(ipa(&[("Payload/A.app/Info.plist", &main)]), 1).unwrap();
        assert_eq!(app.name, "dev.a.app");
        assert_eq!(app.version, "");
    }

    #[test]
    fn prunes_only_unused_ipas() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.ipa", "b.ipa", "b.ipa.new"] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        prune_dir(dir.path(), &["a.ipa".to_string()]);
        assert!(dir.path().join("a.ipa").exists());
        assert!(!dir.path().join("b.ipa").exists());
        assert!(dir.path().join("b.ipa.new").exists());
    }
}

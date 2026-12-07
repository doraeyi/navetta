//! 一鍵安裝 SideStore：登入 Apple ID → 簽名並安裝 SideStore → 把配對檔放進 SideStore。
//!
//! 流程參考 iloader（https://github.com/nab138/iloader，MIT License，Copyright (c) nab138），
//! 簽名與安裝用的是同一位作者的 isideload，跟 iPhone 溝通用 idevice。
//!
//! 帳號密碼只會送到 Apple 的登入伺服器，精靈不會把密碼存下來。
//! 簽名憑證與登入輔助資料（anisette）存在系統的認證管理員，下次安裝不必重新申請憑證。

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use futures::FutureExt;
use idevice::{
    IdeviceService,
    afc::{AfcClient, opcode::AfcFopenMode},
    amfi::AmfiClient,
    house_arrest::HouseArrestClient,
    installation_proxy::InstallationProxyClient,
    lockdown::LockdownClient,
    provider::UsbmuxdProvider,
    remote_pairing::{RemotePairingLockdownService, RpPairingFile},
    usbmuxd::{UsbmuxdAddr, UsbmuxdConnection},
};
use isideload::{
    SideloadError,
    anisette::{AnisetteClientInfo, remote_v3::RemoteV3AnisetteProvider},
    auth::apple_account::{AppleAccount, TwoFactorCallbackParams, TwoFactorCallbackResponse},
    dev::{certificates::DevelopmentCertificate, developer_session::DeveloperSession},
    sideload::{
        SideloaderBuilder,
        builder::{ExtensionsBehavior, ExtensionsBehaviorSelection, MaxCertsBehavior},
        sideloader::Sideloader,
    },
    util::{
        callbacks::{ExtensionsBehaviorCallbackBox, MaxCertsCallbackBox},
        fs_storage::FsStorage,
        keyring_storage::KeyringStorage,
        storage::SideloadingStorage,
    },
};
use plist_macro::{plist, plist_to_xml_bytes};
use rootcause::{Report, prelude::*};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::oneshot;

/// 簽名憑證上顯示的電腦名稱，使用者在 Apple 開發者後台看到時知道是哪來的。
const MACHINE_NAME: &str = "OpenShip";
/// 認證管理員裡的服務名稱。
const KEYRING_SERVICE: &str = "OpenShip";
const SIDESTORE_IPA: &str =
    "https://github.com/SideStore/SideStore/releases/latest/download/SideStore.ipa";
/// SideStore 讀配對檔的檔名（新舊版本各認不同的名字，三個都放）。
const SIDESTORE_PAIRING_FILES: [&str; 3] = [
    "ALTPairingFile.mobiledevicepairing",
    "PairingFile_RemoteRP.plist",
    "PairingFile_Lockdown.plist",
];
/// 登入時需要的 anisette 伺服器，依序嘗試，前面的連不上就換下一個。
const ANISETTE_SERVERS: [&str; 4] = [
    "https://mac-ani.jkcoxson.com",
    "https://ani.iloader.app",
    "https://new.ani.sidestore.io",
    "https://ani3.stikstore.app",
];
/// 等使用者輸入驗證碼或做選擇的最長時間。
const PROMPT_TIMEOUT: Duration = Duration::from_secs(300);

type Loader = Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>;

/// 正在等畫面回答的問題（雙重驗證碼、要撤銷哪些舊憑證）。
#[derive(Default)]
struct Pending {
    two_factor: Mutex<Option<oneshot::Sender<TwoFactorCallbackResponse>>>,
    certs: Mutex<Option<oneshot::Sender<Option<Vec<String>>>>>,
}

#[derive(Default)]
pub struct InstallState {
    loader: tokio::sync::Mutex<Option<Loader>>,
    pending: Arc<Pending>,
}

/// 給畫面看的錯誤：kind 讓畫面決定要不要顯示額外說明。
#[derive(Debug, Serialize)]
pub struct InstallError {
    kind: &'static str,
    message: String,
}

impl InstallError {
    fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

/// 把 isideload / idevice 的錯誤翻成看得懂的說明，原始訊息附在後面方便回報問題。
fn explain(report: Report) -> InstallError {
    let raw = report.to_string();
    let with_raw = |msg: &str| format!("{msg}\n\n詳細訊息：{raw}");
    for cause in report.iter_reports() {
        if let Some(err) = cause.downcast_current_context::<SideloadError>() {
            match err {
                SideloadError::AuthWithMessage(-20209, _) => {
                    return InstallError::new(
                        "account_locked",
                        with_raw(
                            "這個 Apple ID 被 Apple 暫時鎖住了。請到 iforgot.apple.com 解鎖後再試。",
                        ),
                    );
                }
                SideloadError::AuthWithMessage(..) => {
                    return InstallError::new(
                        "auth",
                        with_raw("Apple ID 登入失敗，請確認帳號密碼與驗證碼是否正確。"),
                    );
                }
                SideloadError::DeveloperError(1102, _) => {
                    return InstallError::new(
                        "underage",
                        with_raw(
                            "Apple 不讓未滿 18 歲的帳號使用免費開發者簽名，請改用成年人的 Apple ID。",
                        ),
                    );
                }
                SideloadError::IdeviceError(
                    idevice::IdeviceError::ApplicationVerificationFailed(m),
                ) if m.contains("maximum number of installed apps") => {
                    return InstallError::new(
                        "max_apps",
                        with_raw(
                            "免費 Apple ID 同時最多只能裝 3 個自簽 app。請先在手機上刪掉一個，再重新安裝。",
                        ),
                    );
                }
                _ => {}
            }
        }
        let text = cause.to_string();
        if text.contains("Not enough available app IDs") {
            return InstallError::new(
                "app_ids",
                with_raw(
                    "這個 Apple ID 7 天內能建立的 App ID 已經用完，請等幾天或改用另一個 Apple ID。",
                ),
            );
        }
        if text.contains("anisette") {
            return InstallError::new(
                "anisette",
                with_raw("暫時連不上 Apple 登入輔助伺服器，請稍後再試。"),
            );
        }
    }
    InstallError::new("other", raw)
}

fn device_error(what: &str, e: impl std::fmt::Display) -> InstallError {
    InstallError::new(
        "device",
        format!("{what}。請確認 iPhone 有接好、已解鎖，並在手機上按過「信任」。\n\n詳細訊息：{e}"),
    )
}

/// 認證管理員能用就存那裡，不能用（少數 Linux 環境）才退回 app 資料夾。
fn storage(app: &AppHandle) -> Result<Box<dyn SideloadingStorage>, InstallError> {
    static KEYRING_OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let ok = *KEYRING_OK.get_or_init(|| {
        let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, "probe") else {
            return false;
        };
        match entry.get_password() {
            Ok(_) => true,
            Err(keyring::Error::NoEntry) => entry.set_password("ok").is_ok(),
            Err(_) => false,
        }
    });
    if ok {
        return Ok(Box::new(KeyringStorage::new(KEYRING_SERVICE.to_string())));
    }
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| InstallError::new("other", e.to_string()))?;
    Ok(Box::new(FsStorage::new(dir)))
}

// ───────────── 登入 ─────────────

#[derive(Serialize, Clone)]
struct CertView {
    serial_number: String,
    name: String,
    machine_name: String,
}

/// 畫面回答雙重驗證的方式。
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TwoFactorAnswer {
    Code { code: String },
    Sms { id: u32 },
    Devices,
    Abort,
}

async fn login_with(
    app: &AppHandle,
    pending: &Arc<Pending>,
    email: &str,
    password: &str,
    server: &str,
) -> Result<Loader, Report> {
    let two_factor = {
        let app = app.clone();
        let pending = pending.clone();
        move |params: TwoFactorCallbackParams| {
            let app = app.clone();
            let pending = pending.clone();
            async move {
                let (tx, rx) = oneshot::channel();
                *pending.two_factor.lock().unwrap() = Some(tx);
                app.emit("openship://two-factor", &params)
                    .context("無法通知畫面輸入驗證碼")?;
                Ok(match tokio::time::timeout(PROMPT_TIMEOUT, rx).await {
                    Ok(Ok(answer)) => answer,
                    _ => TwoFactorCallbackResponse::Abort,
                })
            }
            .boxed()
        }
    };

    let anisette = RemoteV3AnisetteProvider::default_provider()?
        .set_serial_number("0".to_string())
        .set_storage(storage(app).map_err(|e| report!("{}", e.message))?)
        // 跟 iloader 一樣暫時自報為 Mac，等 anisette 伺服器自己回報這項資訊
        .set_client_info_override(Some(AnisetteClientInfo {
            client_info:
                "<MacBookPro17,1> <Mac OS X;27.2.1;26B131> <com.apple.AuthKit/1 (com.apple.akd/1.0)>"
                    .to_string(),
            user_agent: "akd/1.0 CFNetwork/3896.200.61 Darwin/27.2.0".to_string(),
        }))
        .set_url(server);

    let mut account = AppleAccount::builder(email)
        .anisette_provider(anisette)
        .login(password, two_factor)
        .await?;
    let session = DeveloperSession::from_account(&mut account).await?;

    let max_certs: MaxCertsCallbackBox = {
        let app = app.clone();
        let pending = pending.clone();
        Box::new(move |certs: Vec<DevelopmentCertificate>| {
            let app = app.clone();
            let pending = pending.clone();
            Box::pin(async move {
                let view: Vec<CertView> = certs
                    .iter()
                    .map(|c| CertView {
                        serial_number: c.serial_number.clone().unwrap_or_default(),
                        name: c.name.clone().unwrap_or_default(),
                        machine_name: c.machine_name.clone().unwrap_or_default(),
                    })
                    .collect();
                let (tx, rx) = oneshot::channel();
                *pending.certs.lock().unwrap() = Some(tx);
                app.emit("openship://max-certs", &view)
                    .context("無法通知畫面選擇憑證")?;
                Ok(tokio::time::timeout(PROMPT_TIMEOUT, rx)
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .flatten())
            })
        })
    };

    Ok(SideloaderBuilder::new(session, email.to_string())
        .machine_name(MACHINE_NAME.into())
        .storage(storage(app).map_err(|e| report!("{}", e.message))?)
        .extensions_behavior(ExtensionsBehaviorSelection::Fixed(
            ExtensionsBehavior::ReuseMain,
        ))
        .max_certs_behavior(MaxCertsBehavior::Prompt(max_certs))
        .build())
}

/// 登入 Apple ID。anisette 伺服器連不上時自動換下一台。
#[tauri::command]
pub async fn apple_login(
    app: AppHandle,
    state: State<'_, InstallState>,
    email: String,
    password: String,
) -> Result<String, InstallError> {
    let email = email.trim().to_lowercase();
    if email.is_empty() || password.is_empty() {
        return Err(InstallError::new("auth", "請輸入 Apple ID 與密碼"));
    }
    let mut last = None;
    for server in ANISETTE_SERVERS {
        match login_with(&app, &state.pending, &email, &password, server).await {
            Ok(loader) => {
                *state.loader.lock().await = Some(loader);
                return Ok(email);
            }
            Err(report) => {
                let err = explain(report);
                if err.kind != "anisette" {
                    return Err(err);
                }
                last = Some(err);
            }
        }
    }
    Err(last.unwrap_or_else(|| InstallError::new("anisette", "沒有可用的登入輔助伺服器")))
}

#[tauri::command]
pub fn answer_two_factor(
    state: State<'_, InstallState>,
    answer: TwoFactorAnswer,
) -> Result<(), String> {
    let tx = state
        .pending
        .two_factor
        .lock()
        .unwrap()
        .take()
        .ok_or("目前沒有在等驗證碼")?;
    let response = match answer {
        TwoFactorAnswer::Code { code } => {
            TwoFactorCallbackResponse::SubmitCode(code.trim().to_string())
        }
        TwoFactorAnswer::Sms { id } => TwoFactorCallbackResponse::SendSms(id),
        TwoFactorAnswer::Devices => TwoFactorCallbackResponse::SendToDevices,
        TwoFactorAnswer::Abort => TwoFactorCallbackResponse::Abort,
    };
    let _ = tx.send(response);
    Ok(())
}

/// 回答要撤銷哪些舊憑證；None 代表不撤銷、取消安裝。
#[tauri::command]
pub fn answer_max_certs(
    state: State<'_, InstallState>,
    serials: Option<Vec<String>>,
) -> Result<(), String> {
    let tx = state
        .pending
        .certs
        .lock()
        .unwrap()
        .take()
        .ok_or("目前沒有在等憑證選擇")?;
    let _ = tx.send(serials.filter(|s| !s.is_empty()));
    Ok(())
}

#[tauri::command]
pub async fn apple_logout(state: State<'_, InstallState>) -> Result<(), ()> {
    *state.loader.lock().await = None;
    Ok(())
}

// ───────────── 裝置 ─────────────

async fn provider_for(udid: &str) -> Result<UsbmuxdProvider, InstallError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| device_error("連不上 Apple 裝置服務", e))?;
    let device = mux
        .get_device(udid)
        .await
        .map_err(|e| device_error("找不到這支 iPhone", e))?;
    let addr =
        UsbmuxdAddr::from_env_var().map_err(|e| device_error("Apple 裝置服務位址錯誤", e))?;
    Ok(device.to_provider(addr, MACHINE_NAME))
}

fn ios_at_least(version: &str, major: u32, minor: u32) -> bool {
    let mut parts = version.split('.').map(|p| {
        p.chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse::<u32>()
            .unwrap_or(0)
    });
    let v = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    v >= (major, minor)
}

async fn ios_version(provider: &UsbmuxdProvider) -> Result<String, InstallError> {
    let mut lockdown = LockdownClient::connect(provider)
        .await
        .map_err(|e| device_error("無法跟 iPhone 連線", e))?;
    let value = lockdown
        .get_value(Some("ProductVersion"), None)
        .await
        .map_err(|e| device_error("讀不到 iOS 版本", e))?;
    Ok(value.as_string().unwrap_or_default().to_string())
}

// ───────────── 配對檔 ─────────────
// SideStore 在手機上自己重簽 app 時，要用配對檔假裝是電腦跟手機溝通。
// iOS 17.4 以後多了一種 RemotePairing 配對，兩種都放進同一個檔案。

async fn lockdown_pairing(
    udid: &str,
    provider: &UsbmuxdProvider,
) -> Result<plist::Value, InstallError> {
    let mut mux = UsbmuxdConnection::default()
        .await
        .map_err(|e| device_error("連不上 Apple 裝置服務", e))?;
    let mut record = mux
        .get_pair_record(udid)
        .await
        .map_err(|e| device_error("這台電腦還沒被 iPhone 信任", e))?;
    record.udid = Some(udid.to_string());

    let mut lockdown = LockdownClient::connect(provider)
        .await
        .map_err(|e| device_error("無法跟 iPhone 連線", e))?;
    lockdown
        .start_session(&record)
        .await
        .map_err(|e| device_error("無法跟 iPhone 建立安全連線", e))?;
    // 讓 SideStore 之後能透過 Wi‑Fi／VPN 跟手機溝通
    lockdown
        .set_value(
            "EnableWifiDebugging",
            true.into(),
            Some("com.apple.mobile.wireless_lockdown"),
        )
        .await
        .map_err(|e| device_error("無法開啟無線連線", e))?;

    let xml = record
        .serialize()
        .map_err(|e| device_error("配對資料格式錯誤", e))?;
    plist::Value::from_reader_xml(std::io::Cursor::new(xml))
        .map_err(|e| device_error("配對資料格式錯誤", e))
}

async fn remote_pairing(
    app: &AppHandle,
    udid: &str,
    provider: &UsbmuxdProvider,
) -> Result<plist::Value, InstallError> {
    let store = storage(app)?;
    let key = format!("rppairing_{udid}");
    let cached = store
        .retrieve_data(&key)
        .ok()
        .flatten()
        .filter(|b| !b.is_empty());
    let bytes = match cached {
        Some(b) => b,
        None => {
            let host = format!(
                "openship-{}",
                &uuid::Uuid::new_v4().simple().to_string()[..6]
            );
            let service = RemotePairingLockdownService::connect(provider)
                .await
                .map_err(|e| device_error("無法跟 iPhone 建立配對", e))?;
            let mut client = service
                .into_client(&host)
                .map_err(|e| device_error("無法跟 iPhone 建立配對", e))?;
            let mut file = RpPairingFile::generate(&host);
            client
                .connect(&mut file, async || "000000".to_string())
                .await
                .map_err(|e| device_error("iPhone 配對失敗", e))?;
            let b = file.to_bytes();
            let _ = store.store_data(&key, &b);
            b
        }
    };
    plist::Value::from_reader_xml(std::io::Cursor::new(bytes))
        .map_err(|e| device_error("配對資料格式錯誤", e))
}

async fn pairing_file(
    app: &AppHandle,
    udid: &str,
    provider: &UsbmuxdProvider,
    version: &str,
) -> Result<Vec<u8>, InstallError> {
    let lockdown = lockdown_pairing(udid, provider).await?;
    if !ios_at_least(version, 17, 4) {
        let dict = lockdown
            .into_dictionary()
            .ok_or_else(|| device_error("配對資料格式錯誤", "lockdown"))?;
        return Ok(plist_to_xml_bytes(&dict));
    }
    let remote = remote_pairing(app, udid, provider).await?;
    let merged = plist!(dict {
        :< lockdown,
        :< remote,
    });
    Ok(plist_to_xml_bytes(&merged))
}

async fn sidestore_bundle_id(provider: &UsbmuxdProvider) -> Result<Option<String>, InstallError> {
    let mut proxy = InstallationProxyClient::connect(provider)
        .await
        .map_err(|e| device_error("無法讀取已安裝的 app", e))?;
    let apps = proxy
        .get_apps(Some("User"), None)
        .await
        .map_err(|e| device_error("無法讀取已安裝的 app", e))?;
    Ok(apps.into_iter().find_map(|(id, info)| {
        let name = info
            .as_dictionary()
            .and_then(|d| d.get("CFBundleDisplayName"))
            .and_then(|v| v.as_string());
        (name == Some("SideStore")).then_some(id)
    }))
}

async fn place_pairing(
    provider: &UsbmuxdProvider,
    bundle_id: String,
    bytes: &[u8],
) -> Result<(), InstallError> {
    let house = HouseArrestClient::connect(provider)
        .await
        .map_err(|e| device_error("無法存取 SideStore 的資料夾", e))?;
    let mut afc: AfcClient = house
        .vend_documents(bundle_id)
        .await
        .map_err(|e| device_error("無法存取 SideStore 的資料夾", e))?;
    let _ = afc.mk_dir("/Documents").await;
    for name in SIDESTORE_PAIRING_FILES {
        let mut file = afc
            .open(format!("/Documents/{name}"), AfcFopenMode::Wr)
            .await
            .map_err(|e| device_error("無法寫入配對檔", e))?;
        file.write_entire(bytes)
            .await
            .map_err(|e| device_error("無法寫入配對檔", e))?;
        file.close()
            .await
            .map_err(|e| device_error("無法寫入配對檔", e))?;
    }
    Ok(())
}

// ───────────── 安裝 ─────────────

#[derive(Serialize, Clone)]
struct Progress {
    step: &'static str,
    percent: Option<u32>,
}

fn progress(app: &AppHandle, step: &'static str, percent: Option<u32>) {
    let _ = app.emit("openship://install-progress", Progress { step, percent });
}

async fn download(url: &str, dest: &PathBuf) -> Result<(), InstallError> {
    let fail = |e: &dyn std::fmt::Display| {
        InstallError::new(
            "download",
            format!("下載 SideStore 失敗，請確認網路連線後再試。\n\n詳細訊息：{e}"),
        )
    };
    let resp = reqwest::get(url).await.map_err(|e| fail(&e))?;
    if !resp.status().is_success() {
        return Err(fail(&format!("HTTP {}", resp.status())));
    }
    let bytes = resp.bytes().await.map_err(|e| fail(&e))?;
    tokio::fs::write(dest, &bytes).await.map_err(|e| fail(&e))
}

/// 下載最新的 SideStore → 用使用者的 Apple ID 簽名並裝進手機 → 放入配對檔。
#[tauri::command]
pub async fn install_sidestore(
    app: AppHandle,
    state: State<'_, InstallState>,
    udid: String,
) -> Result<(), InstallError> {
    let mut guard = state.loader.lock().await;
    let loader = guard
        .as_mut()
        .ok_or_else(|| InstallError::new("auth", "請先登入 Apple ID"))?;

    progress(&app, "download", None);
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| InstallError::new("other", e.to_string()))?;
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| InstallError::new("other", e.to_string()))?;
    let ipa = dir.join("SideStore.ipa");
    download(SIDESTORE_IPA, &ipa).await?;

    progress(&app, "pairing", None);
    let provider = provider_for(&udid).await?;
    let version = ios_version(&provider).await?;
    let pairing = pairing_file(&app, &udid, &provider, &version).await?;

    progress(&app, "install", Some(0));
    let app_for_cb = app.clone();
    loader
        .install_app(
            &provider,
            ipa,
            true,
            Some(move |p: f32| {
                progress(
                    &app_for_cb,
                    "install",
                    Some((p.clamp(0.0, 1.0) * 100.0) as u32),
                );
                std::future::ready(())
            }),
            Some(&pairing),
        )
        .await
        .map_err(explain)?;

    progress(&app, "place", None);
    let bundle_id = sidestore_bundle_id(&provider).await?.ok_or_else(|| {
        device_error(
            "安裝完成，但在手機上找不到 SideStore",
            "SideStore not listed",
        )
    })?;
    place_pairing(&provider, bundle_id, &pairing).await?;

    // iOS 16 以後要開發者模式才能打開自簽 app；先讓這個選項出現在設定裡（失敗不影響安裝）
    if ios_at_least(&version, 16, 0)
        && let Ok(mut amfi) = AmfiClient::connect(&provider).await
    {
        let _ = amfi.reveal_developer_mode_option_in_ui().await;
    }

    progress(&app, "done", None);
    Ok(())
}

// ───────────── 開發者模式 ─────────────

#[derive(Serialize)]
pub struct DeveloperMode {
    /// iOS 16 以上才需要
    needed: bool,
    /// 讀不到時為 None
    enabled: Option<bool>,
}

#[tauri::command]
pub async fn developer_mode(udid: String) -> Result<DeveloperMode, InstallError> {
    let provider = provider_for(&udid).await?;
    let version = ios_version(&provider).await?;
    if !ios_at_least(&version, 16, 0) {
        return Ok(DeveloperMode {
            needed: false,
            enabled: Some(true),
        });
    }
    let enabled = match AmfiClient::connect(&provider).await {
        Ok(mut amfi) => amfi.get_developer_mode_status().await.ok(),
        Err(_) => None,
    };
    Ok(DeveloperMode {
        needed: true,
        enabled,
    })
}

/// 讓「開發者模式」選項出現在 iPhone 的設定裡。
#[tauri::command]
pub async fn reveal_developer_mode(udid: String) -> Result<(), InstallError> {
    let provider = provider_for(&udid).await?;
    let mut amfi = AmfiClient::connect(&provider)
        .await
        .map_err(|e| device_error("無法連到 iPhone 的開發者模式設定", e))?;
    amfi.reveal_developer_mode_option_in_ui()
        .await
        .map_err(|e| device_error("無法顯示開發者模式選項", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_ios_versions() {
        assert!(ios_at_least("17.4", 17, 4));
        assert!(ios_at_least("18.0.1", 17, 4));
        assert!(!ios_at_least("17.3.1", 17, 4));
        assert!(!ios_at_least("15.8", 16, 0));
        assert!(ios_at_least("16.0", 16, 0));
        assert!(!ios_at_least("", 16, 0));
    }

    #[test]
    fn reads_two_factor_answers() {
        let a: TwoFactorAnswer =
            serde_json::from_str(r#"{"kind":"code","code":"123456"}"#).unwrap();
        assert!(matches!(a, TwoFactorAnswer::Code { code } if code == "123456"));
        let a: TwoFactorAnswer = serde_json::from_str(r#"{"kind":"sms","id":2}"#).unwrap();
        assert!(matches!(a, TwoFactorAnswer::Sms { id: 2 }));
        let a: TwoFactorAnswer = serde_json::from_str(r#"{"kind":"abort"}"#).unwrap();
        assert!(matches!(a, TwoFactorAnswer::Abort));
    }
}

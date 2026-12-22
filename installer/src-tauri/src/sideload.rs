//! 登入 Apple ID → 下載開發者的 app → 用使用者自己的 Apple ID 簽名並裝進 iPhone。
//!
//! 登入流程參考 iloader（https://github.com/nab138/iloader，MIT License，Copyright (c) nab138），
//! 簽名與安裝用的是同一位作者的 isideload，跟 iPhone 溝通用 idevice。
//!
//! 帳號密碼只會送到 Apple 的登入伺服器。使用者勾選「記住」時，密碼存在系統的認證管理員
//! （Windows 是「認證管理員」），讓精靈在 app 到期前自動重新簽名；不勾就不保存。
//! 簽名憑證與登入輔助資料（anisette）也存在認證管理員，下次不必重新申請憑證。

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use crate::apps::{self, ManagedApp, SourceApp};
use crate::lang::tr;

use futures::FutureExt;
use idevice::{
    IdeviceService,
    amfi::AmfiClient,
    lockdown::LockdownClient,
    provider::UsbmuxdProvider,
    usbmuxd::{UsbmuxdAddr, UsbmuxdConnection},
};
use isideload::{
    SideloadError,
    anisette::{
        AnisetteClientInfo,
        remote_v3::{ANISETTE_STATE_KEY, RemoteV3AnisetteProvider},
    },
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
use rootcause::{Report, prelude::*};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::oneshot;

/// 簽名憑證上顯示的電腦名稱，使用者在 Apple 開發者後台看到時知道是哪來的。
/// 沿用改名前的名稱：改掉會被當成另一台電腦，免費帳號只有 1 張憑證，會被迫撤銷舊的。
const MACHINE_NAME: &str = "OpenShip";
/// 認證管理員裡的服務名稱。沿用改名前的名稱，升級後才找得到原本記住的 Apple ID 與 token。
const KEYRING_SERVICE: &str = "OpenShip";
/// 認證管理員裡存 Apple ID 的項目名稱。
const ACCOUNT_KEY: &str = "apple-account";
/// 登入時需要的 anisette 伺服器，依序嘗試，前面的連不上就換下一個。
const ANISETTE_SERVERS: [&str; 4] = [
    "https://mac-ani.jkcoxson.com",
    "https://ani.iloader.app",
    "https://new.ani.sidestore.io",
    "https://ani3.stikstore.app",
];
/// 等使用者輸入驗證碼或做選擇的最長時間。
const PROMPT_TIMEOUT: Duration = Duration::from_secs(300);

pub(crate) type Loader = Sideloader<MaxCertsCallbackBox, ExtensionsBehaviorCallbackBox>;

/// 正在等畫面回答的問題（雙重驗證碼、要撤銷哪些舊憑證）。
#[derive(Default)]
pub(crate) struct Pending {
    two_factor: Mutex<Option<oneshot::Sender<TwoFactorCallbackResponse>>>,
    certs: Mutex<Option<oneshot::Sender<Option<Vec<String>>>>>,
}

/// 登入後的簽名工具。安裝畫面和背景續簽共用同一把鎖，不會同時對手機動手。
#[derive(Default)]
pub struct InstallState {
    loader: tokio::sync::Mutex<Option<Loader>>,
    pending: Arc<Pending>,
}

impl InstallState {
    /// 雙重驗證、憑證選擇都只有一個畫面在等，簽名站登入時也共用這一份。
    pub(crate) fn pending(&self) -> &Arc<Pending> {
        &self.pending
    }
}

/// 給畫面看的錯誤：kind 讓畫面決定要不要顯示額外說明。
#[derive(Debug, Serialize)]
pub struct InstallError {
    kind: &'static str,
    message: String,
}

impl InstallError {
    pub(crate) fn message(&self) -> &str {
        &self.message
    }

    pub(crate) fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

/// 把 isideload / idevice 的錯誤翻成看得懂的說明，原始訊息附在後面方便回報問題。
pub(crate) fn explain(report: Report) -> InstallError {
    let raw = report.to_string();
    let with_raw = |msg: String| tr!("{msg}\n\n詳細訊息：{raw}", "{msg}\n\nDetails: {raw}");
    for cause in report.iter_reports() {
        if let Some(err) = cause.downcast_current_context::<SideloadError>() {
            match err {
                SideloadError::AuthWithMessage(-20209, _) => {
                    return InstallError::new(
                        "account_locked",
                        with_raw(tr!(
                            "這個 Apple ID 被 Apple 暫時鎖住了。請到 iforgot.apple.com 解鎖後再試。",
                            "Apple has temporarily locked this Apple ID. Unlock it at iforgot.apple.com and try again."
                        )),
                    );
                }
                // environment mismatch：Apple 不接受存著的登入輔助資料，還沒檢查到密碼
                SideloadError::AuthWithMessage(-29004, _) => {
                    return InstallError::new(
                        "environment",
                        with_raw(tr!(
                            "Apple 不接受這台電腦的登入識別資料，這不是帳號或密碼打錯。Navetta 已經重設資料並換過伺服器，還是無法登入，請過一段時間再試，不要連續重試。",
                            "Apple rejected this PC's sign-in identification data. Your email and password are not the problem. Navetta reset the data and tried other servers, but still couldn't sign in. Wait a while before trying again."
                        )),
                    );
                }
                SideloadError::AuthWithMessage(..) => {
                    return InstallError::new(
                        "auth",
                        with_raw(tr!(
                            "Apple ID 登入失敗，請確認帳號密碼與驗證碼是否正確。",
                            "Apple ID sign-in failed. Check your email, password and verification code."
                        )),
                    );
                }
                SideloadError::DeveloperError(1102, _) => {
                    return InstallError::new(
                        "underage",
                        with_raw(tr!(
                            "Apple 不讓未滿 18 歲的帳號使用免費開發者簽名，請改用成年人的 Apple ID。",
                            "Apple doesn't allow free developer signing for accounts under 18. Use an adult's Apple ID instead."
                        )),
                    );
                }
                SideloadError::IdeviceError(
                    idevice::IdeviceError::ApplicationVerificationFailed(m),
                ) if m.contains("maximum number of installed apps") => {
                    return InstallError::new(
                        "max_apps",
                        with_raw(tr!(
                            "免費 Apple ID 同時最多只能裝 3 個自簽 app。請先在手機上刪掉一個，再重新安裝。",
                            "A free Apple ID can have at most 3 sideloaded apps at a time. Delete one from the phone and install again."
                        )),
                    );
                }
                _ => {}
            }
        }
        let text = cause.to_string();
        if text.contains("Not enough available app IDs") {
            return InstallError::new(
                "app_ids",
                with_raw(tr!(
                    "這個 Apple ID 7 天內能建立的 App ID 已經用完，請等幾天或改用另一個 Apple ID。",
                    "This Apple ID has used up the App IDs it can create in 7 days. Wait a few days or use another Apple ID."
                )),
            );
        }
        if text.contains("anisette") {
            return InstallError::new(
                "anisette",
                with_raw(tr!(
                    "暫時連不上 Apple 登入輔助伺服器，請稍後再試。",
                    "Can't reach the Apple sign-in helper server right now. Try again later."
                )),
            );
        }
    }
    InstallError::new("other", raw)
}

fn device_error(what: &str, e: impl std::fmt::Display) -> InstallError {
    InstallError::new(
        "device",
        tr!(
            "{what}。請確認 iPhone 有接好、已解鎖，並在手機上按過「信任」。\n\n詳細訊息：{e}",
            "{what}. Make sure the iPhone is connected, unlocked and has trusted this PC.\n\nDetails: {e}"
        ),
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
                // 背景續簽時視窗可能是藏起來的，要叫出來讓使用者輸入驗證碼
                crate::background::show_main(&app);
                app.emit("navetta://two-factor", &params)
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
                crate::background::show_main(&app);
                app.emit("navetta://max-certs", &view)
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

/// 依序用每一台 anisette 伺服器登入：連不上就換下一台。
/// Apple 不接受識別資料時，先清掉存著的舊資料用同一台重試一次，還是不行才換下一台。
/// 其他錯誤（例如密碼錯誤）換伺服器也沒用，直接回報，免得重試太多次被鎖帳號。
async fn try_servers<T, F, Fut>(
    servers: &[&'static str],
    mut login: F,
    reset: impl Fn(),
) -> Result<T, InstallError>
where
    F: FnMut(&'static str) -> Fut,
    Fut: Future<Output = Result<T, InstallError>>,
{
    let mut last = None;
    let mut retried = false;
    for &server in servers {
        let mut result = login(server).await;
        if !retried && matches!(&result, Err(e) if e.kind == "environment") {
            retried = true;
            reset();
            result = login(server).await;
        }
        match result {
            Ok(value) => return Ok(value),
            Err(err) if err.kind == "environment" => {
                // 剛才用這台伺服器重新產生的資料也不能用，下一台要從頭來
                reset();
                last = Some(err);
            }
            Err(err) if err.kind == "anisette" => last = Some(err),
            Err(err) => return Err(err),
        }
    }
    Err(last.unwrap_or_else(|| {
        InstallError::new(
            "anisette",
            tr!(
                "沒有可用的登入輔助伺服器",
                "No sign-in helper server is available"
            ),
        )
    }))
}

/// 登入 Apple ID，需要時自動重設識別資料、換伺服器。
pub(crate) async fn login_any(
    app: &AppHandle,
    pending: &Arc<Pending>,
    email: &str,
    password: &str,
) -> Result<Loader, InstallError> {
    try_servers(
        &ANISETTE_SERVERS,
        |server| async move {
            login_with(app, pending, email, password, server)
                .await
                .map_err(explain)
        },
        || {
            // 只清登入輔助資料，簽名憑證和記住的帳號不動
            let cleared = storage(app).is_ok_and(|s| s.delete(ANISETTE_STATE_KEY).is_ok());
            if !cleared {
                eprintln!("無法清除登入輔助資料");
            }
        },
    )
    .await
}

#[derive(Serialize, Deserialize)]
pub(crate) struct SavedAccount {
    pub(crate) email: String,
    pub(crate) password: String,
}

/// 認證管理員裡 Navetta 底下的一個項目（帳號、簽名站的 token 都放這裡）。
pub(crate) fn secret_entry(key: &str) -> Option<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, key).ok()
}

fn account_entry() -> Option<keyring::Entry> {
    secret_entry(ACCOUNT_KEY)
}

fn saved_account() -> Option<SavedAccount> {
    saved_account_at(ACCOUNT_KEY)
}

pub(crate) fn saved_account_at(key: &str) -> Option<SavedAccount> {
    let text = secret_entry(key)?.get_password().ok()?;
    serde_json::from_str(&text).ok()
}

fn remember_account(email: &str, password: &str) -> Result<(), InstallError> {
    remember_account_at(ACCOUNT_KEY, email, password)
}

pub(crate) fn remember_account_at(
    key: &str,
    email: &str,
    password: &str,
) -> Result<(), InstallError> {
    let text = serde_json::to_string(&SavedAccount {
        email: email.to_string(),
        password: password.to_string(),
    })
    .map_err(|e| InstallError::new("other", e.to_string()))?;
    secret_entry(key)
        .ok_or_else(|| InstallError::new("other", tr!("無法使用系統的認證管理員", "Windows Credential Manager isn't available")))?
        .set_password(&text)
        .map_err(|e| {
            InstallError::new(
                "other",
                tr!(
                    "登入成功，但無法把帳號存進系統的認證管理員，自動續簽會無法使用。\n\n詳細訊息：{e}",
                    "Signed in, but the account couldn't be saved to Windows Credential Manager, so auto re-signing won't work.\n\nDetails: {e}"
                ),
            )
        })
}

fn forget_account() {
    if let Some(entry) = account_entry() {
        let _ = entry.delete_credential();
    }
}

/// 拿到可以用的簽名工具：已經登入就直接用，沒登入但有記住帳號就自動登入。
pub(crate) async fn ensure_loader<'a>(
    app: &AppHandle,
    state: &'a InstallState,
) -> Result<tokio::sync::MutexGuard<'a, Option<Loader>>, InstallError> {
    let mut guard = state.loader.lock().await;
    if guard.is_none() {
        let saved = saved_account().ok_or_else(|| {
            InstallError::new(
                "auth",
                tr!("請先登入 Apple ID", "Sign in to your Apple ID first"),
            )
        })?;
        let loader = login_any(app, &state.pending, &saved.email, &saved.password).await?;
        *guard = Some(loader);
    }
    Ok(guard)
}

/// 登入 Apple ID。remember 為 true 時把帳號存進認證管理員，給自動續簽用。
#[tauri::command]
pub async fn apple_login(
    app: AppHandle,
    state: State<'_, InstallState>,
    email: String,
    password: String,
    remember: bool,
) -> Result<String, InstallError> {
    let email = email.trim().to_lowercase();
    if email.is_empty() || password.is_empty() {
        return Err(InstallError::new(
            "auth",
            tr!("請輸入 Apple ID 與密碼", "Enter your Apple ID and password"),
        ));
    }
    let loader = login_any(&app, &state.pending, &email, &password).await?;
    *state.loader.lock().await = Some(loader);
    if remember {
        remember_account(&email, &password)?;
    } else {
        forget_account();
    }
    Ok(email)
}

/// 用記住的帳號登入（不用再打密碼）。
#[tauri::command]
pub async fn apple_login_saved(
    app: AppHandle,
    state: State<'_, InstallState>,
) -> Result<String, InstallError> {
    let saved = saved_account().ok_or_else(|| {
        InstallError::new("auth", tr!("沒有記住的帳號", "No account is remembered"))
    })?;
    let loader = login_any(&app, &state.pending, &saved.email, &saved.password).await?;
    *state.loader.lock().await = Some(loader);
    Ok(saved.email)
}

/// 記住的 Apple ID（只回傳帳號，不回傳密碼）。
#[tauri::command]
pub fn saved_apple_id() -> Option<String> {
    saved_account().map(|a| a.email)
}

#[tauri::command]
pub fn answer_two_factor(
    state: State<'_, InstallState>,
    answer: TwoFactorAnswer,
) -> Result<(), String> {
    let tx = state.pending.two_factor.lock().unwrap().take().ok_or(tr!(
        "目前沒有在等驗證碼",
        "Not waiting for a verification code"
    ))?;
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
    let tx = state.pending.certs.lock().unwrap().take().ok_or(tr!(
        "目前沒有在等憑證選擇",
        "Not waiting for a certificate choice"
    ))?;
    let _ = tx.send(serials.filter(|s| !s.is_empty()));
    Ok(())
}

/// 登出；forget 為 true 時一併刪掉記住的帳號，之後就不會自動續簽。
#[tauri::command]
pub async fn apple_logout(state: State<'_, InstallState>, forget: bool) -> Result<(), ()> {
    *state.loader.lock().await = None;
    if forget {
        forget_account();
    }
    Ok(())
}

// ───────────── 裝置 ─────────────

pub(crate) async fn provider_for(udid: &str) -> Result<UsbmuxdProvider, InstallError> {
    let mut mux = UsbmuxdConnection::default().await.map_err(|e| {
        device_error(
            &tr!(
                "連不上 Apple 裝置服務",
                "Can't reach the Apple device service"
            ),
            e,
        )
    })?;
    let device = mux
        .get_device(udid)
        .await
        .map_err(|e| device_error(&tr!("找不到這支 iPhone", "Can't find this iPhone"), e))?;
    let addr = UsbmuxdAddr::from_env_var().map_err(|e| {
        device_error(
            &tr!(
                "Apple 裝置服務位址錯誤",
                "The Apple device service address is invalid"
            ),
            e,
        )
    })?;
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
        .map_err(|e| device_error(&tr!("無法跟 iPhone 連線", "Can't connect to the iPhone"), e))?;
    let value = lockdown
        .get_value(Some("ProductVersion"), None)
        .await
        .map_err(|e| device_error(&tr!("讀不到 iOS 版本", "Can't read the iOS version"), e))?;
    Ok(value.as_string().unwrap_or_default().to_string())
}

// ───────────── 安裝與續簽 ─────────────

#[derive(Serialize, Clone)]
struct Progress {
    step: &'static str,
    percent: Option<u32>,
}

fn progress(app: &AppHandle, event: &str, step: &'static str, percent: Option<u32>) {
    let _ = app.emit(event, Progress { step, percent });
}

fn download_error(what: &str, e: &dyn std::fmt::Display) -> InstallError {
    InstallError::new(
        "download",
        tr!(
            "{what}，請確認網路連線後再試。\n\n詳細訊息：{e}",
            "{what}. Check your internet connection and try again.\n\nDetails: {e}"
        ),
    )
}

/// 讀開發者的 apps.json。
pub(crate) async fn fetch_source(url: &str) -> Result<Vec<SourceApp>, InstallError> {
    let fail = |e: &dyn std::fmt::Display| {
        download_error(&tr!("讀不到 app 來源", "Can't load the app source"), e)
    };
    let resp = reqwest::get(url).await.map_err(|e| fail(&e))?;
    if !resp.status().is_success() {
        return Err(fail(&format!("HTTP {}", resp.status())));
    }
    let text = resp.text().await.map_err(|e| fail(&e))?;
    apps::parse_source(&text).map_err(|e| InstallError::new("source", e))
}

/// 把 bundle id、版本號變成可以當檔名的字串。
pub(crate) fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// 下載 IPA；同一版已經下載過就直接用，續簽時不必每次重抓。
pub(crate) async fn download_ipa(
    app: &AppHandle,
    source: &SourceApp,
) -> Result<PathBuf, InstallError> {
    let dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| InstallError::new("other", e.to_string()))?
        .join("ipa");
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| InstallError::new("other", e.to_string()))?;
    let prefix = format!("{}-", safe_name(&source.bundle_id));
    let path = dir.join(format!("{prefix}{}.ipa", safe_name(&source.version)));
    if let Ok(meta) = tokio::fs::metadata(&path).await
        && source.size.is_none_or(|s| s == meta.len())
    {
        return Ok(path);
    }
    let name = &source.name;
    let fail = |e: &dyn std::fmt::Display| {
        download_error(&tr!("下載 {name} 失敗", "Couldn't download {name}"), e)
    };
    let resp = reqwest::get(&source.download_url)
        .await
        .map_err(|e| fail(&e))?;
    if !resp.status().is_success() {
        return Err(fail(&format!("HTTP {}", resp.status())));
    }
    let bytes = resp.bytes().await.map_err(|e| fail(&e))?;
    // 舊版本的 IPA 用不到了，順手清掉
    if let Ok(mut entries) = tokio::fs::read_dir(&dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = tokio::fs::remove_file(entry.path()).await;
            }
        }
    }
    tokio::fs::write(&path, &bytes)
        .await
        .map_err(|e| fail(&e))?;
    Ok(path)
}

pub(crate) async fn device_name(provider: &UsbmuxdProvider) -> String {
    let Ok(mut lockdown) = LockdownClient::connect(provider).await else {
        return String::new();
    };
    lockdown
        .get_value(Some("DeviceName"), None)
        .await
        .ok()
        .and_then(|v| v.as_string().map(str::to_string))
        .unwrap_or_default()
}

/// 打開 iPhone 的 Wi‑Fi 連線，之後同一個網路下不接線也能續簽。
/// 要用 USB 配對過的安全連線才能設定；失敗不影響這次安裝。
async fn enable_wifi(udid: &str, provider: &UsbmuxdProvider) -> Result<(), InstallError> {
    let mut mux = UsbmuxdConnection::default().await.map_err(|e| {
        device_error(
            &tr!(
                "連不上 Apple 裝置服務",
                "Can't reach the Apple device service"
            ),
            e,
        )
    })?;
    let mut record = mux.get_pair_record(udid).await.map_err(|e| {
        device_error(
            &tr!(
                "這台電腦還沒被 iPhone 信任",
                "The iPhone doesn't trust this PC yet"
            ),
            e,
        )
    })?;
    record.udid = Some(udid.to_string());
    let mut lockdown = LockdownClient::connect(provider)
        .await
        .map_err(|e| device_error(&tr!("無法跟 iPhone 連線", "Can't connect to the iPhone"), e))?;
    lockdown.start_session(&record).await.map_err(|e| {
        device_error(
            &tr!(
                "無法跟 iPhone 建立安全連線",
                "Can't open a secure connection to the iPhone"
            ),
            e,
        )
    })?;
    lockdown
        .set_value(
            "EnableWifiConnections",
            true.into(),
            Some("com.apple.mobile.wireless_lockdown"),
        )
        .await
        .map_err(|e| {
            device_error(
                &tr!("無法開啟 Wi‑Fi 連線", "Can't turn on Wi‑Fi connections"),
                e,
            )
        })
}

pub(crate) fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}

/// 下載 → 簽名 → 裝進 iPhone。從來源安裝和所有續簽都走這裡；本機 IPA 續簽時用留下來的那一份。
/// event 是進度事件的名稱，安裝畫面和背景續簽各用各的。
pub(crate) async fn sign_and_install(
    app: &AppHandle,
    loader: &mut Loader,
    udid: &str,
    source_url: &str,
    bundle_id: &str,
    event: &'static str,
) -> Result<ManagedApp, InstallError> {
    progress(app, event, "download", None);
    if source_url == apps::LOCAL_SOURCE {
        let (source, ipa) = crate::local::stored(app, bundle_id).await?;
        return install_ipa(app, loader, udid, source_url, source, ipa, event).await;
    }
    let sources = fetch_source(source_url).await?;
    let source = sources
        .into_iter()
        .find(|a| a.bundle_id == bundle_id)
        .ok_or_else(|| {
            InstallError::new(
                "source",
                tr!(
                    "來源裡已經找不到這個 app",
                    "This app is no longer in the app source"
                ),
            )
        })?;
    let ipa = download_ipa(app, &source).await?;
    install_ipa(app, loader, udid, source_url, source, ipa, event).await
}

/// 把已經在電腦裡的 IPA 簽名並裝進 iPhone。
pub(crate) async fn install_ipa(
    app: &AppHandle,
    loader: &mut Loader,
    udid: &str,
    source_url: &str,
    source: SourceApp,
    ipa: PathBuf,
    event: &'static str,
) -> Result<ManagedApp, InstallError> {
    progress(app, event, "connect", None);
    let provider = provider_for(udid).await?;
    let version = ios_version(&provider).await?;
    let name = device_name(&provider).await;
    let _ = enable_wifi(udid, &provider).await;

    progress(app, event, "install", Some(0));
    let app_for_cb = app.clone();
    loader
        .install_app(
            &provider,
            ipa,
            false,
            Some(move |p: f32| {
                progress(
                    &app_for_cb,
                    event,
                    "install",
                    Some((p.clamp(0.0, 1.0) * 100.0) as u32),
                );
                std::future::ready(())
            }),
            None,
        )
        .await
        .map_err(explain)?;

    // iOS 16 以後要開發者模式才能打開自簽 app；先讓這個選項出現在設定裡（失敗不影響安裝）
    if ios_at_least(&version, 16, 0)
        && let Ok(mut amfi) = AmfiClient::connect(&provider).await
    {
        let _ = amfi.reveal_developer_mode_option_in_ui().await;
    }

    progress(app, event, "done", None);
    Ok(ManagedApp {
        udid: udid.to_string(),
        device_name: if name.is_empty() {
            "iPhone".into()
        } else {
            name
        },
        source_url: source_url.to_string(),
        bundle_id: source.bundle_id,
        name: source.name,
        icon_url: source.icon_url,
        version: source.version,
        signed_at: now(),
        last_attempt: None,
        last_error: None,
        checked_at: Some(now()),
        warned_at: None,
    })
}

#[derive(Serialize)]
pub struct SourceView {
    url: String,
    apps: Vec<SourceApp>,
}

/// 讀開發者的來源，列出可以安裝的 app。可以直接貼下載頁網址。
#[tauri::command]
pub async fn source_apps(url: String) -> Result<SourceView, InstallError> {
    let url = crate::normalize_source_url(&url);
    if !crate::valid_source_url(&url) {
        return Err(InstallError::new(
            "source",
            tr!(
                "請貼上 app 下載頁的網址，例如 https://user.github.io/app/",
                "Paste the app's download page URL, for example https://user.github.io/app/"
            ),
        ));
    }
    let apps = fetch_source(&url).await?;
    Ok(SourceView { url, apps })
}

/// 安裝選好的 app，裝好後加進自動續簽清單。
#[tauri::command]
pub async fn install_from_source(
    app: AppHandle,
    state: State<'_, InstallState>,
    udid: String,
    source_url: String,
    bundle_id: String,
) -> Result<(), InstallError> {
    let mut guard = ensure_loader(&app, &state).await?;
    let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
    let result = sign_and_install(
        &app,
        loader,
        &udid,
        &source_url,
        &bundle_id,
        "navetta://install-progress",
    )
    .await;
    drop(guard);
    let managed = result?;
    crate::background::update_list(&app, |list| apps::upsert(list, managed));
    crate::local::prune(&app);
    crate::background::after_first_install(&app);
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
    let mut amfi = AmfiClient::connect(&provider).await.map_err(|e| {
        device_error(
            &tr!(
                "無法連到 iPhone 的開發者模式設定",
                "Can't reach the iPhone's Developer Mode setting"
            ),
            e,
        )
    })?;
    amfi.reveal_developer_mode_option_in_ui()
        .await
        .map_err(|e| {
            device_error(
                &tr!(
                    "無法顯示開發者模式選項",
                    "Can't show the Developer Mode option"
                ),
                e,
            )
        })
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

    const SERVERS: [&str; 3] = ["a", "b", "c"];

    /// 依序回傳指定的錯誤（空字串代表成功），記下每次用的伺服器與重設。
    fn run(results: &[&'static str]) -> (Result<(), InstallError>, Vec<&'static str>) {
        let log = std::cell::RefCell::new(Vec::new());
        let mut results = results.iter();
        let out = futures::executor::block_on(try_servers(
            &SERVERS,
            |server| {
                log.borrow_mut().push(server);
                let kind = *results.next().expect("登入次數超過預期");
                async move {
                    if kind.is_empty() {
                        Ok(())
                    } else {
                        Err(InstallError::new(kind, ""))
                    }
                }
            },
            || log.borrow_mut().push("reset"),
        ));
        (out, log.into_inner())
    }

    #[test]
    fn environment_mismatch_resets_and_retries() {
        let (out, log) = run(&["environment", ""]);
        assert!(out.is_ok());
        assert_eq!(log, ["a", "reset", "a"]);
    }

    #[test]
    fn environment_mismatch_moves_to_next_server() {
        let (out, log) = run(&["environment", "environment", "environment", ""]);
        assert!(out.is_ok());
        assert_eq!(log, ["a", "reset", "a", "reset", "b", "reset", "c"]);
        let (out, _) = run(&["environment"; 4]);
        assert_eq!(out.unwrap_err().kind, "environment");
    }

    #[test]
    fn wrong_password_is_not_retried() {
        let (out, log) = run(&["auth"]);
        assert_eq!(out.unwrap_err().kind, "auth");
        assert_eq!(log, ["a"]);
    }

    #[test]
    fn unreachable_server_keeps_saved_data() {
        let (out, log) = run(&["anisette", ""]);
        assert!(out.is_ok());
        assert_eq!(log, ["a", "b"]);
    }

    #[test]
    fn explains_environment_mismatch() {
        let mismatch = report!(SideloadError::AuthWithMessage(-29004, String::new()));
        assert_eq!(explain(mismatch.into()).kind, "environment");
        let password = report!(SideloadError::AuthWithMessage(-22406, String::new()));
        assert_eq!(explain(password.into()).kind, "auth");
    }
}

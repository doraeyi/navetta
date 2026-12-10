//! 簽名站（開發者簽名模式）：開發者電腦上的 Navetta 用一個專門的 Apple ID，
//! 把 app 重簽後上傳到 GitHub Release，每支 iPhone 第一次接線安裝，之後在下載頁點「直接安裝／更新」就會更新。
//!
//! - 下載頁的 `signing.json` 說明要簽哪個 IPA、放到哪個 release（由 `navetta site` 產生）
//! - UDID 申請是 GitHub issue（由 udid-service 開），開發者核准後登記裝置並馬上重簽
//! - 免費簽名 7 天到期，第 5 天自動重簽；開發者發新版時也會重簽
//!
//! 簽名站的 Apple ID 跟「我的 app」用的分開存：免費帳號同時只能有一張憑證，
//! 兩邊用同一個帳號會互相撤銷。

use std::path::{Path, PathBuf};

use isideload::dev::devices::DevicesApi;
use navetta_core::signing::{
    SIGNED_STATUS, SIGNING_FILE, SignedStatus, SigningInfo, profile_expiry,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    apps::{self, SourceApp},
    lang::tr,
    sideload::{self, InstallError, InstallState, Loader},
};

const ACCOUNT_KEY: &str = "station-apple-account";
const TOKEN_KEY: &str = "station-github-token";
const FILE: &str = "station.json";
/// udid-service 開的 issue 開頭都有這一行
/// 沿用改名前的標記，已經部署的 UDID 小服務開的 issue 才認得出來。
pub const ISSUE_MARKER: &str = "<!-- openship-udid-request -->";
const CHANGED: &str = "navetta://station-changed";
const PROGRESS: &str = "navetta://station-progress";
/// 接線安裝時 USB 安裝那一段的細部進度（畫面目前只用簽名站的步驟）
const USB_PROGRESS: &str = "navetta://station-usb-progress";
/// 下載頁與申請清單多久看一次
const CHECK_EVERY: i64 = 60 * 60;
const RETRY_AFTER: i64 = 30 * 60;

/// 同時只做一件簽名站的事（背景排程與按鈕不會同時簽名或上傳）。
static BUSY: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Default)]
pub struct StationState {
    loader: tokio::sync::Mutex<Option<Loader>>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct StationConfig {
    page_url: String,
    /// 最近一次讀到的 signing.json
    info: Option<SigningInfo>,
    /// 登入的 Apple ID 的 Team ID
    team_id: Option<String>,
    signed_version: Option<String>,
    signed_at: Option<i64>,
    last_attempt: Option<i64>,
    last_error: Option<String>,
    checked_at: Option<i64>,
    /// 已經通知過的申請（issue 編號）
    #[serde(default)]
    notified: Vec<u64>,
}

impl StationConfig {
    fn configured(&self) -> bool {
        !self.page_url.is_empty()
    }

    fn expires_at(&self) -> Option<i64> {
        self.signed_at.map(|t| t + apps::VALID_FOR)
    }

    /// 該不該重簽：沒簽過、開發者發了新版，或已經簽了 5 天。
    fn needs_sign(&self, now: i64) -> bool {
        let Some(info) = &self.info else { return false };
        self.signed_version.as_deref() != Some(info.version.as_str())
            || self
                .signed_at
                .is_none_or(|t| now - t >= apps::REFRESH_AFTER)
    }

    fn may_retry(&self, now: i64) -> bool {
        self.last_attempt.is_none_or(|t| now - t >= RETRY_AFTER)
    }
}

fn config_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join(FILE))
}

fn load(app: &AppHandle) -> StationConfig {
    config_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, cfg: &StationConfig) {
    if let Some(p) = config_path(app) {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(cfg) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &p);
            }
        }
    }
    let _ = app.emit(CHANGED, ());
}

/// 有設定簽名站時，關掉視窗也要留在右下角。
pub fn configured(app: &AppHandle) -> bool {
    load(app).configured()
}

/// 使用者貼的下載頁網址整理成 `https://…/`。
pub fn normalize_page_url(input: &str) -> Option<String> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }
    let url = if input.contains("://") {
        input.to_string()
    } else {
        format!("https://{input}")
    };
    let base = url.split(['?', '#']).next().unwrap_or_default();
    let base = ["index.html", SIGNING_FILE, "apps.json"]
        .iter()
        .find_map(|f| base.strip_suffix(f))
        .unwrap_or(base);
    let base = format!("{}/", base.trim_end_matches('/'));
    crate::valid_source_url(&base).then_some(base)
}

fn other(e: impl std::fmt::Display) -> InstallError {
    InstallError::new("other", e.to_string())
}

fn network(what: String, e: impl std::fmt::Display) -> InstallError {
    InstallError::new(
        "download",
        tr!("{what}。\n\n詳細訊息：{e}", "{what}.\n\nDetails: {e}"),
    )
}

async fn fetch_signing(page_url: &str) -> Result<SigningInfo, InstallError> {
    let url = format!("{page_url}{SIGNING_FILE}");
    let resp = reqwest::get(&url)
        .await
        .map_err(|e| network(tr!("讀不到下載頁", "Can't load the download page"), e))?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(InstallError::new(
            "source",
            tr!(
                "下載頁還沒有開發者簽名的設定。把 Team ID 加到 navetta.yaml 的 ios.developer_signing，發布新版後再試。",
                "The download page has no developer signing settings yet. Add the Team ID to ios.developer_signing in navetta.yaml, publish a new version and try again."
            ),
        ));
    }
    let resp = resp
        .error_for_status()
        .map_err(|e| network(tr!("讀不到下載頁", "Can't load the download page"), e))?;
    resp.json().await.map_err(|e| {
        network(
            tr!(
                "下載頁的簽名設定格式不對",
                "The signing settings on the download page are invalid"
            ),
            e,
        )
    })
}

// ───── GitHub ─────

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct UdidRequest {
    number: u64,
    udid: String,
    product: String,
    name: String,
    url: String,
    created_at: String,
}

/// 從 issue 內容讀出申請資料；不是 udid-service 開的就回傳 None。
fn parse_request(body: &str) -> Option<(String, String, String)> {
    if !body.trim_start().starts_with(ISSUE_MARKER) {
        return None;
    }
    let field = |key: &str| {
        body.lines()
            .find_map(|l| l.trim().strip_prefix(&format!("- {key}: ")))
            .map(|v| v.trim().to_string())
            .filter(|v| v != "-")
            .unwrap_or_default()
    };
    let udid = field("udid");
    valid_udid(&udid).then(|| (udid, field("product"), field("name")))
}

fn valid_udid(udid: &str) -> bool {
    let hex = |s: &str| s.chars().all(|c| c.is_ascii_hexdigit());
    match udid.split_once('-') {
        None => udid.len() == 40 && hex(udid),
        Some((a, b)) => a.len() == 8 && b.len() == 16 && hex(a) && hex(b),
    }
}

struct GitHub {
    client: reqwest::Client,
    token: String,
    repo: String,
}

impl GitHub {
    fn new(token: String, repo: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            token,
            repo,
        }
    }

    fn request(&self, method: reqwest::Method, url: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, url)
            .bearer_auth(&self.token)
            .header("accept", "application/vnd.github+json")
            .header("x-github-api-version", "2022-11-28")
            .header("user-agent", "Navetta")
    }

    fn api(&self, path: &str) -> String {
        format!("https://api.github.com/repos/{}{path}", self.repo)
    }

    async fn send(&self, rb: reqwest::RequestBuilder) -> Result<reqwest::Response, InstallError> {
        let resp = rb
            .send()
            .await
            .map_err(|e| network(tr!("連不上 GitHub", "Can't reach GitHub"), e))?;
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }
        let text = resp.text().await.unwrap_or_default();
        let msg = if status == reqwest::StatusCode::UNAUTHORIZED {
            tr!(
                "GitHub token 無效或已過期，請到簽名站設定重新貼上。",
                "The GitHub token is invalid or expired. Paste a new one in the signing station settings."
            )
        } else if status == reqwest::StatusCode::FORBIDDEN
            || status == reqwest::StatusCode::NOT_FOUND
        {
            let repo = &self.repo;
            tr!(
                "GitHub token 沒有 {repo} 的權限，需要 Contents 與 Issues 的讀寫權限。",
                "The GitHub token can't access {repo}. It needs read and write access to Contents and Issues."
            )
        } else {
            tr!(
                "GitHub 回應錯誤（{status}）",
                "GitHub returned an error ({status})"
            )
        };
        Err(InstallError::new("github", format!("{msg}\n\n{text}")))
    }

    async fn requests(&self) -> Result<Vec<UdidRequest>, InstallError> {
        let resp = self
            .send(self.request(
                reqwest::Method::GET,
                &self.api("/issues?state=open&per_page=100"),
            ))
            .await?;
        let issues: Vec<serde_json::Value> = resp.json().await.map_err(other)?;
        Ok(issues
            .iter()
            .filter(|i| i.get("pull_request").is_none())
            .filter_map(|i| {
                let (udid, product, name) = parse_request(i["body"].as_str()?)?;
                Some(UdidRequest {
                    number: i["number"].as_u64()?,
                    udid,
                    product,
                    name,
                    url: i["html_url"].as_str().unwrap_or_default().to_string(),
                    created_at: i["created_at"].as_str().unwrap_or_default().to_string(),
                })
            })
            .collect())
    }

    async fn close(&self, number: u64, comment: &str, reason: &str) -> Result<(), InstallError> {
        self.send(
            self.request(
                reqwest::Method::POST,
                &self.api(&format!("/issues/{number}/comments")),
            )
            .json(&serde_json::json!({ "body": comment })),
        )
        .await?;
        self.send(
            self.request(
                reqwest::Method::PATCH,
                &self.api(&format!("/issues/{number}")),
            )
            .json(&serde_json::json!({ "state": "closed", "state_reason": reason })),
        )
        .await?;
        Ok(())
    }

    /// 找固定 tag 的 release，沒有就建一個（標成 pre-release，不會變成「最新版」）。
    async fn release(&self, tag: &str) -> Result<serde_json::Value, InstallError> {
        let resp = self
            .request(
                reqwest::Method::GET,
                &self.api(&format!("/releases/tags/{tag}")),
            )
            .send()
            .await
            .map_err(|e| network(tr!("連不上 GitHub", "Can't reach GitHub"), e))?;
        if resp.status().is_success() {
            return resp.json().await.map_err(other);
        }
        if resp.status() != reqwest::StatusCode::NOT_FOUND {
            return self
                .send(self.request(
                    reqwest::Method::GET,
                    &self.api(&format!("/releases/tags/{tag}")),
                ))
                .await?
                .json()
                .await
                .map_err(other);
        }
        self.send(
            self.request(reqwest::Method::POST, &self.api("/releases"))
                .json(&serde_json::json!({
                    "tag_name": tag,
                    "name": "Navetta signed build",
                    "body": "Navetta 簽名站自動上傳的簽名版，請不要刪除。",
                    "prerelease": true,
                    "make_latest": "false",
                })),
        )
        .await?
        .json()
        .await
        .map_err(other)
    }

    /// 先用暫時的檔名上傳，再刪掉舊檔、改名，讓安裝連結失效的時間降到最短。
    /// `note` 有給才更新 release 說明。
    async fn upload(
        &self,
        tag: &str,
        asset: &str,
        content_type: &str,
        bytes: Vec<u8>,
        note: Option<&str>,
    ) -> Result<(), InstallError> {
        let release = self.release(tag).await?;
        let id = release["id"].as_u64().ok_or_else(|| other("release id"))?;
        let upload_url = release["upload_url"]
            .as_str()
            .and_then(|u| u.split('{').next())
            .ok_or_else(|| other("upload_url"))?
            .to_string();
        let temp = format!("upload-{}-{asset}", sideload::now());
        let uploaded: serde_json::Value = self
            .send(
                self.request(reqwest::Method::POST, &format!("{upload_url}?name={temp}"))
                    .header("content-type", content_type)
                    .body(bytes),
            )
            .await?
            .json()
            .await
            .map_err(other)?;
        let new_id = uploaded["id"].as_u64().ok_or_else(|| other("asset id"))?;
        for old in release["assets"].as_array().into_iter().flatten() {
            let name = old["name"].as_str().unwrap_or_default();
            if (name == asset || (name.starts_with("upload-") && name != temp))
                && let Some(old_id) = old["id"].as_u64()
            {
                self.send(self.request(
                    reqwest::Method::DELETE,
                    &self.api(&format!("/releases/assets/{old_id}")),
                ))
                .await?;
            }
        }
        self.send(
            self.request(
                reqwest::Method::PATCH,
                &self.api(&format!("/releases/assets/{new_id}")),
            )
            .json(&serde_json::json!({ "name": asset })),
        )
        .await?;
        if let Some(note) = note {
            self.send(
                self.request(
                    reqwest::Method::PATCH,
                    &self.api(&format!("/releases/{id}")),
                )
                .json(&serde_json::json!({ "body": note })),
            )
            .await?;
        }
        Ok(())
    }
}

fn github(info: &SigningInfo) -> Result<GitHub, InstallError> {
    let token = sideload::secret_entry(TOKEN_KEY)
        .and_then(|e| e.get_password().ok())
        .ok_or_else(|| {
            InstallError::new(
                "github",
                tr!(
                    "簽名站還沒設定 GitHub token",
                    "The signing station has no GitHub token yet"
                ),
            )
        })?;
    Ok(GitHub::new(token, info.repo.clone()))
}

// ───── 簽名 ─────

async fn ensure_loader<'a>(
    app: &AppHandle,
    station: &'a StationState,
    install: &InstallState,
) -> Result<tokio::sync::MutexGuard<'a, Option<Loader>>, InstallError> {
    let mut guard = station.loader.lock().await;
    if guard.is_none() {
        let saved = sideload::saved_account_at(ACCOUNT_KEY).ok_or_else(|| {
            InstallError::new(
                "auth",
                tr!(
                    "簽名站還沒登入 Apple ID",
                    "The signing station isn't signed in to an Apple ID"
                ),
            )
        })?;
        *guard =
            Some(sideload::login_any(app, install.pending(), &saved.email, &saved.password).await?);
    }
    Ok(guard)
}

fn progress(app: &AppHandle, step: &str) {
    let _ = app.emit(PROGRESS, step);
}

/// 把簽好的 `Payload/xxx.app` 包成 IPA。
fn zip_app(app_dir: &Path) -> Result<Vec<u8>, InstallError> {
    use std::io::Write as _;
    let root = app_dir
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| other("signed app path"))?;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    // iPhone 解開 IPA 時照 zip 裡的權限設定；Windows 上的檔案沒有執行權限，
    // 主程式會變成不能執行而裝不起來，所以標成 Unix 並一律給 755。
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .system(zip::System::Unix)
        .unix_permissions(0o755);
    let mut stack = vec![app_dir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).map_err(other)? {
            let path = entry.map_err(other)?.path();
            let rel = path
                .strip_prefix(root)
                .map_err(other)?
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                zip.add_directory(format!("{rel}/"), opts).map_err(other)?;
                stack.push(path);
            } else {
                zip.start_file(rel, opts).map_err(other)?;
                zip.write_all(&std::fs::read(&path).map_err(other)?)
                    .map_err(other)?;
            }
        }
    }
    Ok(zip.finish().map_err(other)?.into_inner())
}

async fn team_of(
    loader: &mut Loader,
) -> Result<isideload::dev::teams::DeveloperTeam, InstallError> {
    loader.get_team().await.map_err(sideload::explain)
}

fn check_team(info: &SigningInfo, team_id: &str) -> Result<(), InstallError> {
    if info.team_id == team_id {
        return Ok(());
    }
    let want = &info.team_id;
    Err(InstallError::new(
        "team",
        tr!(
            "navetta.yaml 設定的 Team ID 是 {want}，但簽名站登入的 Apple ID 是 {team_id}。把 navetta.yaml 改成 {team_id} 並發布新版，或改用正確的 Apple ID。",
            "navetta.yaml says the Team ID is {want}, but the signing station's Apple ID is {team_id}. Change navetta.yaml to {team_id} and publish a new version, or sign in with the right Apple ID."
        ),
    ))
}

/// 下載、簽名、上傳。回傳簽好的版本。
async fn sign_and_upload(
    app: &AppHandle,
    loader: &mut Loader,
    info: &SigningInfo,
) -> Result<(), InstallError> {
    let gh = github(info)?;
    let team = team_of(loader).await?;
    check_team(info, &team.team_id)?;

    progress(app, "download");
    let source = SourceApp {
        name: info.app_name.clone(),
        bundle_id: info.bundle_id.clone(),
        version: info.version.clone(),
        download_url: info.ipa_url.clone(),
        icon_url: None,
        size: None,
    };
    let ipa = sideload::download_ipa(app, &source).await?;

    progress(app, "sign");
    let (signed, _) = loader
        .sign_app(
            ipa,
            Some(team),
            false,
            None::<fn(f32) -> std::future::Ready<()>>,
            None,
            None,
        )
        .await
        .map_err(sideload::explain)?;
    let signed_at = sideload::now();
    // 用描述檔真正的到期時間；讀不到才用簽名時間加 7 天
    let expires_at = std::fs::read(signed.join("embedded.mobileprovision"))
        .ok()
        .and_then(|b| profile_expiry(&b))
        .unwrap_or(signed_at + apps::VALID_FOR);
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        let bytes = zip_app(&signed);
        // 解開的暫存資料夾用完就刪
        if let Some(tmp) = signed.parent().and_then(Path::parent) {
            let _ = std::fs::remove_dir_all(tmp);
        }
        bytes
    })
    .await
    .map_err(other)??;

    progress(app, "upload");
    let (version, until) = (&info.version, crate::background::date_text(expires_at));
    let note = tr!(
        "Navetta 簽名站自動上傳的簽名版，請不要刪除。\n\n版本 {version}，可以用到 {until}。",
        "Signed build uploaded by the Navetta signing station. Please don't delete it.\n\nVersion {version}, valid until {until}."
    );
    gh.upload(
        &info.release_tag,
        &info.asset_name,
        "application/octet-stream",
        bytes,
        Some(&note),
    )
    .await?;
    // IPA 傳好之後才更新 signed.json，App 讀到新的時間時，新的 IPA 一定已經在了
    let status = SignedStatus {
        version: info.version.clone(),
        signed_at,
        expires_at,
    };
    let json = serde_json::to_vec(&status).map_err(other)?;
    gh.upload(
        &info.release_tag,
        SIGNED_STATUS,
        "application/json",
        json,
        None,
    )
    .await?;
    progress(app, "done");
    Ok(())
}

/// 簽一次並記錄結果；`notify_done` 為 true 時發通知（背景排程用）。
async fn sign_now(
    app: &AppHandle,
    station: &StationState,
    install: &InstallState,
    notify_done: bool,
) -> Result<(), InstallError> {
    let mut cfg = load(app);
    let info = fetch_signing(&cfg.page_url).await?;
    cfg.info = Some(info.clone());
    cfg.last_attempt = Some(sideload::now());
    save(app, &cfg);

    let result = async {
        let mut guard = ensure_loader(app, station, install).await?;
        let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
        sign_and_upload(app, loader, &info).await
    }
    .await;

    let mut cfg = load(app);
    match &result {
        Ok(()) => {
            cfg.signed_version = Some(info.version.clone());
            cfg.signed_at = Some(sideload::now());
            cfg.last_error = None;
            if notify_done {
                let (name, date) = (
                    &info.app_name,
                    crate::background::date_text(sideload::now() + apps::VALID_FOR),
                );
                crate::background::notify(
                    app,
                    &tr!("{name} 已重新簽名", "{name} was re-signed"),
                    &tr!(
                        "已上傳到 GitHub，可以用到 {date}。使用者到下載頁按「直接安裝／更新」就會更新。",
                        "Uploaded to GitHub, valid until {date}. Users get it by tapping \"Install or update directly\" on the download page."
                    ),
                );
            }
        }
        Err(e) => {
            cfg.last_error = Some(e.message().lines().next().unwrap_or_default().to_string());
            progress(app, "failed");
        }
    }
    save(app, &cfg);
    result
}

/// 背景排程每 15 分鐘呼叫一次。
pub async fn check(app: &AppHandle) {
    let mut cfg = load(app);
    if !cfg.configured() {
        return;
    }
    let Ok(_busy) = BUSY.try_lock() else { return };
    let now = sideload::now();

    if cfg.checked_at.is_none_or(|t| now - t >= CHECK_EVERY) {
        cfg.checked_at = Some(now);
        if let Ok(info) = fetch_signing(&cfg.page_url).await {
            if let Ok(gh) = github(&info)
                && let Ok(list) = gh.requests().await
            {
                let new: Vec<_> = list
                    .iter()
                    .filter(|r| !cfg.notified.contains(&r.number))
                    .collect();
                if !new.is_empty() {
                    let count = new.len();
                    crate::background::notify(
                        app,
                        &tr!(
                            "有 {count} 支 iPhone 申請登記",
                            "{count} iPhone(s) asked to be registered"
                        ),
                        &tr!(
                            "打開 Navetta 的簽名站核准。",
                            "Open the Navetta signing station to approve them."
                        ),
                    );
                }
                cfg.notified = list.iter().map(|r| r.number).collect();
            }
            cfg.info = Some(info);
        }
        save(app, &cfg);
    }

    if cfg.needs_sign(now) && cfg.may_retry(now) {
        let station: State<'_, StationState> = app.state();
        let install: State<'_, InstallState> = app.state();
        if let Err(e) = sign_now(app, &station, &install, true).await {
            let name = cfg
                .info
                .as_ref()
                .map(|i| i.app_name.clone())
                .unwrap_or_default();
            crate::background::notify(
                app,
                &tr!("{name} 重新簽名失敗", "Couldn't re-sign {name}"),
                e.message().lines().next().unwrap_or_default(),
            );
        }
    }
}

// ───── 給畫面用的指令 ─────

#[derive(Serialize)]
pub struct StationView {
    configured: bool,
    page_url: String,
    email: Option<String>,
    has_token: bool,
    /// 登入的 Apple ID 的 Team ID
    team_id: Option<String>,
    info: Option<SigningInfo>,
    signed_version: Option<String>,
    signed_at: Option<i64>,
    expires_at: Option<i64>,
    last_error: Option<String>,
}

fn view(cfg: &StationConfig) -> StationView {
    StationView {
        configured: cfg.configured(),
        page_url: cfg.page_url.clone(),
        email: sideload::saved_account_at(ACCOUNT_KEY).map(|a| a.email),
        has_token: sideload::secret_entry(TOKEN_KEY).is_some_and(|e| e.get_password().is_ok()),
        team_id: cfg.team_id.clone(),
        info: cfg.info.clone(),
        signed_version: cfg.signed_version.clone(),
        signed_at: cfg.signed_at,
        expires_at: cfg.expires_at(),
        last_error: cfg.last_error.clone(),
    }
}

/// 還沒讀到 signing.json（例如剛設定完才發布新版）時，打開畫面就重新讀一次，
/// 不用等每小時的背景檢查。
#[tauri::command]
pub async fn station_status(app: AppHandle) -> StationView {
    let mut cfg = load(&app);
    if cfg.configured()
        && cfg.info.is_none()
        && let Ok(_busy) = BUSY.try_lock()
        && let Ok(info) = fetch_signing(&cfg.page_url).await
    {
        cfg.info = Some(info);
        save(&app, &cfg);
    }
    view(&cfg)
}

/// 設定簽名站：下載頁網址、GitHub token、專門簽名用的 Apple ID。
/// token 與密碼留空表示沿用已存的。
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn station_setup(
    app: AppHandle,
    install: State<'_, InstallState>,
    station: State<'_, StationState>,
    page_url: String,
    token: String,
    email: String,
    password: String,
) -> Result<StationView, InstallError> {
    let _busy = BUSY.lock().await;
    let page = normalize_page_url(&page_url).ok_or_else(|| {
        InstallError::new(
            "source",
            tr!(
                "請貼上 app 下載頁的網址，例如 https://user.github.io/app/",
                "Paste the app's download page URL, for example https://user.github.io/app/"
            ),
        )
    })?;
    let token = token.trim();
    if !token.is_empty() {
        sideload::secret_entry(TOKEN_KEY)
            .ok_or_else(|| {
                other(tr!(
                    "無法使用系統的認證管理員",
                    "Windows Credential Manager isn't available"
                ))
            })?
            .set_password(token)
            .map_err(other)?;
    }

    let email = email.trim().to_lowercase();
    let mut guard = station.loader.lock().await;
    if !password.is_empty() {
        if email.is_empty() {
            return Err(InstallError::new(
                "auth",
                tr!("請輸入 Apple ID 與密碼", "Enter your Apple ID and password"),
            ));
        }
        let loader = sideload::login_any(&app, install.pending(), &email, &password).await?;
        sideload::remember_account_at(ACCOUNT_KEY, &email, &password)?;
        *guard = Some(loader);
    } else if guard.is_none() {
        let saved = sideload::saved_account_at(ACCOUNT_KEY).ok_or_else(|| {
            InstallError::new(
                "auth",
                tr!(
                    "請輸入專門簽名用的 Apple ID 與密碼",
                    "Enter the Apple ID and password used only for signing"
                ),
            )
        })?;
        *guard = Some(
            sideload::login_any(&app, install.pending(), &saved.email, &saved.password).await?,
        );
    }
    let loader = guard.as_mut().expect("上面一定會放 loader");
    let team = team_of(loader).await?;
    drop(guard);

    let mut cfg = load(&app);
    cfg.page_url = page.clone();
    cfg.team_id = Some(team.team_id.clone());
    // 還沒設定 ios.developer_signing 也先存起來，畫面會顯示 Team ID 讓開發者填
    cfg.info = fetch_signing(&page).await.ok();
    if let Some(info) = &cfg.info {
        github(info)?.requests().await?;
    }
    save(&app, &cfg);
    crate::background::after_first_install(&app);
    Ok(view(&cfg))
}

#[tauri::command]
pub async fn station_sign_now(
    app: AppHandle,
    install: State<'_, InstallState>,
    station: State<'_, StationState>,
) -> Result<StationView, InstallError> {
    let _busy = BUSY.lock().await;
    sign_now(&app, &station, &install, false).await?;
    Ok(view(&load(&app)))
}

#[tauri::command]
pub async fn station_requests(app: AppHandle) -> Result<Vec<UdidRequest>, InstallError> {
    let cfg = load(&app);
    let info = match cfg.info {
        Some(info) => info,
        None => fetch_signing(&cfg.page_url).await?,
    };
    github(&info)?.requests().await
}

/// 核准申請：登記這支 iPhone、馬上重簽上傳，再回覆並關閉 issue。
#[tauri::command]
pub async fn station_approve(
    app: AppHandle,
    install: State<'_, InstallState>,
    station: State<'_, StationState>,
    number: u64,
) -> Result<StationView, InstallError> {
    let _busy = BUSY.lock().await;
    let info = fetch_signing(&load(&app).page_url).await?;
    let gh = github(&info)?;
    // 以 GitHub 上的內容為準，不相信畫面傳來的 UDID
    let request = gh
        .requests()
        .await?
        .into_iter()
        .find(|r| r.number == number)
        .ok_or_else(|| {
            other(tr!(
                "找不到這個申請，可能已經處理過了",
                "This request is gone; it may have been handled already"
            ))
        })?;
    {
        let mut guard = ensure_loader(&app, &station, &install).await?;
        let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
        let team = team_of(loader).await?;
        check_team(&info, &team.team_id)?;
        let label = device_label(&[&request.name, &request.product]);
        loader
            .get_dev_session()
            .ensure_device_registered(&team, &label, &request.udid, None)
            .await
            .map_err(sideload::explain)?;
    }
    // 新登記的裝置要重簽，許可證裡才會有它
    sign_now(&app, &station, &install, false).await?;
    let name = &info.app_name;
    let reply = tr!(
        "✅ 已登記。第一次安裝要把 iPhone 用 USB 接到開發者的電腦裝一次，之後用 Safari 打開下載頁按「直接安裝／更新」就會更新。",
        "✅ Registered. The first install has to be over USB on the developer's PC; after that, open the download page in Safari and tap \"Install or update directly\" to update."
    );
    gh.close(number, &reply, "completed").await?;
    close_duplicates(&gh, &request.udid, number, &reply).await;
    crate::background::notify(
        &app,
        &tr!("已登記新的 iPhone", "Registered a new iPhone"),
        &tr!(
            "{name} 已重新簽名上傳，對方現在可以安裝了。",
            "{name} was re-signed and uploaded; they can install it now."
        ),
    );
    Ok(view(&load(&app)))
}

/// Apple 帳號裡的裝置名稱：只留安全的字元，最多 40 字。
fn device_label(parts: &[&str]) -> String {
    let label: String = parts
        .iter()
        .filter(|s| !s.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_,.()'".contains(*c))
        .take(40)
        .collect();
    if label.trim().is_empty() {
        "iPhone".to_string()
    } else {
        label.trim().to_string()
    }
}

/// 同一支 iPhone 重複送出的申請一起關掉，免得開發者再核准一次。失敗不影響結果。
async fn close_duplicates(gh: &GitHub, udid: &str, except: u64, reply: &str) {
    let Ok(list) = gh.requests().await else {
        return;
    };
    for r in list {
        if r.number != except && r.udid.eq_ignore_ascii_case(udid) {
            let _ = gh.close(r.number, reply, "completed").await;
        }
    }
}

/// 接線安裝：免費開發者帳號第一次裝到 iPhone 一定要用 USB，之後網頁「直接安裝／更新」才能更新。
/// 登記這支 iPhone → 重簽上傳（之後的網頁更新也包含它）→ 用 USB 裝進去。
#[tauri::command]
pub async fn station_usb_install(
    app: AppHandle,
    install: State<'_, InstallState>,
    station: State<'_, StationState>,
    udid: String,
) -> Result<StationView, InstallError> {
    let _busy = BUSY.lock().await;
    let cfg = load(&app);
    let info = fetch_signing(&cfg.page_url).await?;
    let provider = sideload::provider_for(&udid).await?;
    let name = sideload::device_name(&provider).await;
    drop(provider);
    {
        let mut guard = ensure_loader(&app, &station, &install).await?;
        let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
        let team = team_of(loader).await?;
        check_team(&info, &team.team_id)?;
        loader
            .get_dev_session()
            .ensure_device_registered(&team, &device_label(&[&name]), &udid, None)
            .await
            .map_err(sideload::explain)?;
    }
    sign_now(&app, &station, &install, false).await?;

    progress(&app, "install");
    {
        let mut guard = ensure_loader(&app, &station, &install).await?;
        let loader = guard.as_mut().expect("ensure_loader 一定會放 loader");
        // 跟網頁版同一個 bundle id，之後網頁「直接安裝／更新」就是更新這一個
        sideload::sign_and_install(
            &app,
            loader,
            &udid,
            &crate::normalize_source_url(&cfg.page_url),
            &info.bundle_id,
            USB_PROGRESS,
        )
        .await?;
    }
    progress(&app, "done");

    // 這支 iPhone 之前從網頁送的申請也一併結案
    if let Ok(gh) = github(&info) {
        let reply = tr!(
            "✅ 已在開發者的電腦接線安裝。之後用 Safari 打開下載頁按「直接安裝／更新」就會更新。",
            "✅ Installed over USB on the developer's PC. From now on, open the download page in Safari and tap \"Install or update directly\" to update."
        );
        close_duplicates(&gh, &udid, 0, &reply).await;
    }
    Ok(view(&load(&app)))
}

#[tauri::command]
pub async fn station_reject(app: AppHandle, number: u64) -> Result<(), InstallError> {
    let info = fetch_signing(&load(&app).page_url).await?;
    github(&info)?
        .close(
            number,
            &tr!("這次的申請沒有核准。", "This request was not approved."),
            "not_planned",
        )
        .await
}

/// 停用簽名站：刪掉設定、token 與記住的 Apple ID。已上傳的簽名版會留在 GitHub，到期後失效。
#[tauri::command]
pub async fn station_reset(
    app: AppHandle,
    station: State<'_, StationState>,
) -> Result<(), InstallError> {
    let _busy = BUSY.lock().await;
    *station.loader.lock().await = None;
    for key in [ACCOUNT_KEY, TOKEN_KEY] {
        if let Some(e) = sideload::secret_entry(key) {
            let _ = e.delete_credential();
        }
    }
    if let Some(p) = config_path(&app) {
        let _ = std::fs::remove_file(p);
    }
    let _ = app.emit(CHANGED, ());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const UDID: &str = "00008130-0012318E1A10001C";

    #[test]
    fn labels_devices() {
        assert_eq!(
            device_label(&["Liam 的 iPhone", "iPhone16,1"]),
            "Liam 的 iPhone iPhone16,1"
        );
        assert_eq!(device_label(&["", "  "]), "iPhone");
        assert_eq!(device_label(&["<script>"]), "script");
        assert_eq!(device_label(&[&"a".repeat(60)]).len(), 40);
    }

    #[test]
    fn normalizes_page_urls() {
        let want = Some("https://u.github.io/app/".to_string());
        for input in [
            "https://u.github.io/app/",
            "https://u.github.io/app",
            " u.github.io/app ",
            "https://u.github.io/app/index.html",
            "https://u.github.io/app/signing.json",
            "https://u.github.io/app/apps.json?x=1",
        ] {
            assert_eq!(normalize_page_url(input), want, "{input}");
        }
        assert_eq!(normalize_page_url("http://u.github.io/app"), None);
        assert_eq!(normalize_page_url(""), None);
    }

    #[test]
    fn reads_requests() {
        let body = format!(
            "{ISSUE_MARKER}\n有人申請\n\n- udid: {UDID}\n- product: iPhone16,1\n- ios: 18\n- name: Amy\n"
        );
        assert_eq!(
            parse_request(&body),
            Some((UDID.into(), "iPhone16,1".into(), "Amy".into()))
        );
        let no_name = body.replace("- name: Amy", "- name: -");
        assert_eq!(parse_request(&no_name).unwrap().2, "");
        assert_eq!(parse_request(&body.replace(ISSUE_MARKER, "")), None);
        assert_eq!(parse_request(&body.replace(UDID, "nope")), None);
    }

    #[test]
    fn checks_udids() {
        assert!(valid_udid(UDID));
        assert!(valid_udid(&"a".repeat(40)));
        assert!(!valid_udid("00008130-0012318E1A10001"));
        assert!(!valid_udid("zz008130-0012318E1A10001C"));
    }

    #[test]
    fn decides_when_to_sign() {
        let info = SigningInfo {
            app_name: "A".into(),
            bundle_id: "a.b".into(),
            signed_bundle_id: "a.b.T".into(),
            team_id: "T".into(),
            version: "1.0".into(),
            ipa_url: "u".into(),
            repo: "u/r".into(),
            release_tag: "signed".into(),
            asset_name: "signed.ipa".into(),
            signed_ipa_url: "s".into(),
            manifest_url: "m".into(),
            install_url: "i".into(),
            udid_service: None,
        };
        let mut cfg = StationConfig {
            page_url: "https://x/".into(),
            ..Default::default()
        };
        assert!(!cfg.needs_sign(0), "沒有 signing.json 就不簽");
        cfg.info = Some(info);
        assert!(cfg.needs_sign(0), "沒簽過要簽");
        cfg.signed_version = Some("1.0".into());
        cfg.signed_at = Some(0);
        assert!(!cfg.needs_sign(apps::DAY));
        assert!(cfg.needs_sign(5 * apps::DAY), "第 5 天重簽");
        cfg.signed_version = Some("0.9".into());
        assert!(cfg.needs_sign(apps::DAY), "發新版要重簽");
        cfg.last_attempt = Some(100);
        assert!(!cfg.may_retry(200));
        assert!(cfg.may_retry(100 + RETRY_AFTER));
    }

    #[test]
    fn team_must_match() {
        let mut info: SigningInfo = serde_json::from_value(serde_json::json!({
            "app_name": "A", "bundle_id": "a", "signed_bundle_id": "a.T", "team_id": "AAAAAAAAAA",
            "version": "1", "ipa_url": "u", "repo": "u/r", "release_tag": "signed",
            "asset_name": "signed.ipa", "signed_ipa_url": "s", "manifest_url": "m",
            "install_url": "i", "udid_service": null
        }))
        .unwrap();
        assert!(check_team(&info, "AAAAAAAAAA").is_ok());
        info.team_id = "BBBBBBBBBB".into();
        assert!(
            check_team(&info, "AAAAAAAAAA")
                .unwrap_err()
                .message()
                .contains("AAAAAAAAAA")
        );
    }

    #[test]
    fn zips_signed_app() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("Payload/Runner.app");
        std::fs::create_dir_all(app.join("Frameworks")).unwrap();
        std::fs::write(app.join("Info.plist"), b"plist").unwrap();
        std::fs::write(app.join("Frameworks/a.dylib"), b"lib").unwrap();
        let bytes = zip_app(&app).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut names: Vec<_> = (0..zip.len())
            .map(|i| zip.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "Payload/Runner.app/Frameworks/",
                "Payload/Runner.app/Frameworks/a.dylib",
                "Payload/Runner.app/Info.plist"
            ]
        );
        // 主程式與 framework 要能執行
        let file = zip
            .by_name("Payload/Runner.app/Frameworks/a.dylib")
            .unwrap();
        assert_eq!(file.unix_mode().map(|m| m & 0o777), Some(0o755));
    }
}

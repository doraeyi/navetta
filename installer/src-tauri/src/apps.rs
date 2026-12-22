//! 精靈幫忙裝過、要定期續簽的 app 清單，以及讀開發者的 apps.json。
//!
//! 免費 Apple ID 簽的 app 只能用 7 天。精靈記下每個 app 是哪天簽的，
//! 第 5 天起只要 iPhone 連得到就重新簽名，留 2 天緩衝給手機剛好不在家的情況。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::lang::tr;

pub const DAY: i64 = 24 * 60 * 60;
/// 免費簽名的有效期限
pub const VALID_FOR: i64 = 7 * DAY;
/// 簽名後多久開始嘗試續簽
pub const REFRESH_AFTER: i64 = 5 * DAY;
/// 失敗後至少隔多久再試，避免一直打 Apple 的伺服器
pub const RETRY_AFTER: i64 = 30 * 60;
/// 多久去開發者的來源看一次有沒有新版
pub const CHECK_SOURCE_EVERY: i64 = 6 * 60 * 60;
/// 快到期提醒的間隔
pub const WARN_EVERY: i64 = 12 * 60 * 60;

/// 從電腦裡的 IPA 安裝的 app 沒有來源網址，source_url 記成這個值。
pub const LOCAL_SOURCE: &str = "local:";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManagedApp {
    pub udid: String,
    pub device_name: String,
    pub source_url: String,
    /// apps.json 裡的原始 bundle id（裝到手機上會加上開發者團隊 id）
    pub bundle_id: String,
    pub name: String,
    #[serde(default)]
    pub icon_url: Option<String>,
    pub version: String,
    /// 最後一次簽名的時間（Unix 秒）
    pub signed_at: i64,
    #[serde(default)]
    pub last_attempt: Option<i64>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub checked_at: Option<i64>,
    #[serde(default)]
    pub warned_at: Option<i64>,
}

impl ManagedApp {
    pub fn expires_at(&self) -> i64 {
        self.signed_at + VALID_FOR
    }

    pub fn is_expired(&self, now: i64) -> bool {
        now >= self.expires_at()
    }

    /// 已經簽了 5 天以上，該續簽了。
    pub fn needs_refresh(&self, now: i64) -> bool {
        now - self.signed_at >= REFRESH_AFTER
    }

    /// 上次失敗後是否已經隔夠久，可以再試。
    pub fn may_retry(&self, now: i64) -> bool {
        self.last_attempt.is_none_or(|t| now - t >= RETRY_AFTER)
    }

    pub fn is_local(&self) -> bool {
        self.source_url == LOCAL_SOURCE
    }

    /// 本機 IPA 沒有來源可以檢查，只在快到期時續簽。
    pub fn should_check_source(&self, now: i64) -> bool {
        !self.is_local()
            && self
                .checked_at
                .is_none_or(|t| now - t >= CHECK_SOURCE_EVERY)
    }

    /// 剩不到一天、還沒續簽成功時提醒使用者，12 小時內不重複提醒。
    pub fn should_warn(&self, now: i64) -> bool {
        let soon = self.expires_at() - now <= DAY;
        soon && self.warned_at.is_none_or(|t| now - t >= WARN_EVERY)
    }

    fn same(&self, udid: &str, bundle_id: &str) -> bool {
        self.udid == udid && self.bundle_id == bundle_id
    }
}

/// 同一支手機的同一個 app 只留一筆，新的取代舊的。
pub fn upsert(list: &mut Vec<ManagedApp>, app: ManagedApp) {
    match list.iter_mut().find(|a| a.same(&app.udid, &app.bundle_id)) {
        Some(old) => *old = app,
        None => list.push(app),
    }
}

pub fn remove(list: &mut Vec<ManagedApp>, udid: &str, bundle_id: &str) {
    list.retain(|a| !a.same(udid, bundle_id));
}

pub fn find<'a>(list: &'a [ManagedApp], udid: &str, bundle_id: &str) -> Option<&'a ManagedApp> {
    list.iter().find(|a| a.same(udid, bundle_id))
}

// ───── 存檔 ─────

pub fn file_in(dir: &Path) -> PathBuf {
    dir.join("managed-apps.json")
}

pub fn load(path: &Path) -> Vec<ManagedApp> {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, list: &[ManagedApp]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // 先寫暫存檔再改名，寫到一半當機也不會弄壞原本的清單
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(list)?)?;
    std::fs::rename(tmp, path)
}

// ───── 開發者的 apps.json ─────

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SourceApp {
    pub name: String,
    pub bundle_id: String,
    pub version: String,
    pub download_url: String,
    pub icon_url: Option<String>,
    pub size: Option<u64>,
}

/// 讀 SideStore／AltStore 格式的來源。新格式的版本放在 versions[0]，舊格式在 app 本身。
pub fn parse_source(json: &str) -> Result<Vec<SourceApp>, String> {
    let root: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| tr!("來源格式錯誤：{e}", "The app source isn't valid: {e}"))?;
    let apps = root
        .get("apps")
        .and_then(|a| a.as_array())
        .ok_or_else(|| tr!("來源裡沒有 app 清單", "The app source has no app list"))?;
    let text = |v: &serde_json::Value, key: &str| {
        v.get(key)
            .and_then(|x| x.as_str())
            .map(str::to_string)
            .filter(|s| !s.is_empty())
    };
    let list: Vec<SourceApp> = apps
        .iter()
        .filter_map(|app| {
            let latest = app
                .get("versions")
                .and_then(|v| v.as_array())
                .and_then(|v| v.first());
            let pick = |key: &str| latest.and_then(|l| text(l, key)).or_else(|| text(app, key));
            let download_url = pick("downloadURL")?;
            if !download_url.starts_with("https://") {
                return None;
            }
            Some(SourceApp {
                name: text(app, "name")?,
                bundle_id: text(app, "bundleIdentifier")?,
                version: pick("version").unwrap_or_default(),
                download_url,
                icon_url: text(app, "iconURL"),
                size: latest
                    .and_then(|l| l.get("size"))
                    .or_else(|| app.get("size"))
                    .and_then(|s| s.as_u64()),
            })
        })
        .collect();
    if list.is_empty() {
        return Err(tr!(
            "來源裡沒有可以安裝的 app",
            "The app source has no installable apps"
        ));
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(signed_at: i64) -> ManagedApp {
        ManagedApp {
            udid: "U".into(),
            device_name: "iPhone".into(),
            source_url: "https://a.io/apps.json".into(),
            bundle_id: "com.a.app".into(),
            name: "A".into(),
            icon_url: None,
            version: "1.0".into(),
            signed_at,
            last_attempt: None,
            last_error: None,
            checked_at: None,
            warned_at: None,
        }
    }

    #[test]
    fn decides_when_to_refresh() {
        let a = app(0);
        assert!(!a.needs_refresh(4 * DAY));
        assert!(a.needs_refresh(5 * DAY));
        assert!(!a.is_expired(7 * DAY - 1));
        assert!(a.is_expired(7 * DAY));
        assert_eq!(a.expires_at(), 7 * DAY);
    }

    #[test]
    fn waits_between_retries_and_warnings() {
        let mut a = app(0);
        assert!(a.may_retry(10));
        a.last_attempt = Some(100);
        assert!(!a.may_retry(100 + RETRY_AFTER - 1));
        assert!(a.may_retry(100 + RETRY_AFTER));

        assert!(!a.should_warn(5 * DAY));
        assert!(a.should_warn(6 * DAY));
        a.warned_at = Some(6 * DAY);
        assert!(!a.should_warn(6 * DAY + 60));
        assert!(a.should_warn(6 * DAY + WARN_EVERY));
    }

    #[test]
    fn local_apps_refresh_but_never_check_source() {
        let mut a = app(0);
        assert!(a.should_check_source(DAY));
        a.source_url = LOCAL_SOURCE.into();
        assert!(!a.should_check_source(DAY));
        assert!(a.needs_refresh(5 * DAY));
    }

    #[test]
    fn keeps_one_entry_per_device_and_app() {
        let mut list = vec![app(0)];
        upsert(&mut list, app(50));
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].signed_at, 50);
        let mut other = app(0);
        other.udid = "V".into();
        upsert(&mut list, other);
        assert_eq!(list.len(), 2);
        remove(&mut list, "U", "com.a.app");
        assert_eq!(list.len(), 1);
        assert!(find(&list, "V", "com.a.app").is_some());
    }

    #[test]
    fn saves_and_loads() {
        let dir = tempfile::tempdir().unwrap();
        let path = file_in(dir.path());
        assert!(load(&path).is_empty());
        save(&path, &[app(1)]).unwrap();
        assert_eq!(load(&path), vec![app(1)]);
    }

    #[test]
    fn reads_sources() {
        let json = r#"{
          "name": "S",
          "apps": [
            {"name": "YiWallet", "bundleIdentifier": "com.x.y", "iconURL": "https://a.io/i.png",
             "version": "0.0.1", "downloadURL": "https://a.io/old.ipa",
             "versions": [{"version": "0.2.3", "downloadURL": "https://a.io/y.ipa", "size": 31}]},
            {"name": "Old", "bundleIdentifier": "com.x.old", "version": "1.0", "downloadURL": "https://a.io/o.ipa"},
            {"name": "Bad", "bundleIdentifier": "com.x.bad", "downloadURL": "http://a.io/b.ipa"}
          ]
        }"#;
        let apps = parse_source(json).unwrap();
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].version, "0.2.3");
        assert_eq!(apps[0].download_url, "https://a.io/y.ipa");
        assert_eq!(apps[0].size, Some(31));
        assert_eq!(apps[0].icon_url.as_deref(), Some("https://a.io/i.png"));
        assert_eq!(apps[1].download_url, "https://a.io/o.ipa");
        assert!(parse_source(r#"{"apps": []}"#).is_err());
        assert!(parse_source("not json").is_err());
    }
}

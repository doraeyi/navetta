//! 產生 SideStore／AltStore 都讀得懂的 source JSON（`apps.json`）。
//!
//! 格式依 AltStore source v2：app 底下有 `versions` 陣列（新到舊）。
//! 為了相容較舊的 SideStore，同時把最新版寫在 app 層的
//! `version`、`versionDate`、`downloadURL`、`size` 欄位。

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Config, Error};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub name: String,
    pub identifier: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "iconURL", default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint_color: Option<String>,
    pub apps: Vec<SourceApp>,
    #[serde(default)]
    pub news: Vec<Value>,
    /// 保留我們不認得的欄位，避免使用者手動加的東西被洗掉。
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourceApp {
    pub name: String,
    pub bundle_identifier: String,
    pub developer_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub localized_description: String,
    #[serde(rename = "iconURL")]
    pub icon_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint_color: Option<String>,
    #[serde(default)]
    pub screenshots: Vec<String>,
    pub versions: Vec<AppVersion>,
    // 舊版 SideStore 讀的欄位，永遠等於 versions[0]。
    pub version: String,
    pub version_date: String,
    #[serde(rename = "downloadURL")]
    pub download_url: String,
    pub size: u64,
    pub app_permissions: AppPermissions,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppVersion {
    pub version: String,
    pub build_version: String,
    pub date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub localized_description: Option<String>,
    #[serde(rename = "downloadURL")]
    pub download_url: String,
    pub size: u64,
    #[serde(
        rename = "minOSVersion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub min_os_version: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AppPermissions {
    #[serde(default)]
    pub entitlements: Vec<Value>,
    #[serde(default)]
    pub privacy: Map<String, Value>,
}

/// 這次發布的資料，由 workflow 從 GitHub Release 帶進來。
#[derive(Debug, Clone)]
pub struct Release {
    pub version: String,
    pub build: u64,
    /// ISO 8601，例如 `2026-12-06T10:00:00Z`。
    pub date: String,
    pub notes: Option<String>,
    pub ipa_url: String,
    pub ipa_size: u64,
}

/// 下載頁的網址，例如 `https://user.github.io/repo`（不含結尾斜線）。
#[derive(Debug, Clone)]
pub struct SiteUrls {
    pub base: String,
    pub repo: Option<String>,
}

impl SiteUrls {
    pub fn new(base: &str, repo: Option<&str>) -> SiteUrls {
        SiteUrls {
            base: base.trim_end_matches('/').to_string(),
            repo: repo.map(|r| r.trim_end_matches('/').to_string()),
        }
    }

    /// 圖示、截圖在發布時會複製到下載頁的 `assets/` 底下，檔名保持不變。
    pub fn asset(&self, rel: &str) -> String {
        format!("{}/assets/{}", self.base, asset_name(rel))
    }

    pub fn source_json(&self) -> String {
        format!("{}/apps.json", self.base)
    }
}

/// 把 repo 裡的路徑轉成 `assets/` 底下的檔名：`docs/shots/1.png` → `docs-shots-1.png`，
/// 避免不同資料夾裡的同名檔案互相覆蓋。
pub fn asset_name(rel: &str) -> String {
    rel.trim_start_matches("./")
        .trim_start_matches('/')
        .replace(['/', '\\'], "-")
}

/// 用設定、這次的 release，跟上一版的 apps.json 合成新的 source。
/// 舊 source 裡其他 app、news 與不認得的欄位都會保留；同一版號重發會取代舊的那筆。
pub fn build_source(
    cfg: &Config,
    urls: &SiteUrls,
    release: &Release,
    previous: Option<Source>,
    keep_versions: usize,
) -> Result<Source, Error> {
    if keep_versions == 0 {
        return Err(Error::Source("keep_versions 至少要 1".into()));
    }
    let new_version = AppVersion {
        version: release.version.clone(),
        build_version: release.build.to_string(),
        date: release.date.clone(),
        localized_description: release.notes.clone().filter(|n| !n.trim().is_empty()),
        download_url: release.ipa_url.clone(),
        size: release.ipa_size,
        min_os_version: Some(cfg.app.min_ios_version.clone()),
    };

    let mut source = previous.unwrap_or_else(|| Source {
        name: String::new(),
        identifier: String::new(),
        subtitle: None,
        description: None,
        icon_url: None,
        website: None,
        tint_color: None,
        apps: Vec::new(),
        news: Vec::new(),
        extra: Map::new(),
    });

    if !source.identifier.is_empty() && source.identifier != cfg.source_identifier() {
        return Err(Error::Source(format!(
            "舊的 apps.json 識別碼是「{}」，但設定檔是「{}」。改識別碼會讓用戶收不到更新；真的要改請先刪掉舊檔",
            source.identifier,
            cfg.source_identifier()
        )));
    }
    source.name = cfg.source_name().to_string();
    source.identifier = cfg.source_identifier();
    source.subtitle = cfg.app.subtitle.clone();
    source.icon_url = Some(urls.asset(&cfg.app.icon));
    source.website = Some(format!("{}/", urls.base));
    source.tint_color = Some(cfg.app.tint_color.clone());

    let old = source
        .apps
        .iter()
        .position(|a| a.bundle_identifier == cfg.app.bundle_id)
        .map(|i| source.apps.remove(i));

    let (mut versions, extra, permissions) = match old {
        Some(a) => (a.versions, a.extra, a.app_permissions),
        None => (Vec::new(), Map::new(), AppPermissions::default()),
    };
    versions.retain(|v| v.version != new_version.version);
    versions.insert(0, new_version.clone());
    versions.truncate(keep_versions);

    let app = SourceApp {
        name: cfg.app.name.clone(),
        bundle_identifier: cfg.app.bundle_id.clone(),
        developer_name: cfg.app.developer.clone(),
        subtitle: cfg.app.subtitle.clone(),
        localized_description: cfg.app.description.trim_end().to_string(),
        icon_url: urls.asset(&cfg.app.icon),
        tint_color: Some(cfg.app.tint_color.trim_start_matches('#').to_string()),
        screenshots: cfg.app.screenshots.iter().map(|s| urls.asset(s)).collect(),
        version: new_version.version,
        version_date: new_version.date,
        download_url: new_version.download_url,
        size: new_version.size,
        versions,
        app_permissions: permissions,
        extra,
    };
    source.apps.insert(0, app);
    Ok(source)
}

pub fn parse_source(text: &str) -> Result<Source, Error> {
    serde_json::from_str(text).map_err(|e| Error::Source(format!("舊的 apps.json 讀不懂：{e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config::parse(
            r#"
app:
  name: Hello
  bundle_id: dev.openship.hello
  developer: Liam
  subtitle: 打招呼
  description: |
    第一行
  icon: assets/icon.png
  screenshots: [docs/shots/1.png]
"#,
        )
        .unwrap()
    }

    fn rel(v: &str, build: u64) -> Release {
        Release {
            version: v.into(),
            build,
            date: "2026-12-06T00:00:00Z".into(),
            notes: Some(format!("{v} 的更新")),
            ipa_url: format!("https://github.com/u/r/releases/download/v{v}/Hello.ipa"),
            ipa_size: 1234,
        }
    }

    fn urls() -> SiteUrls {
        SiteUrls::new("https://u.github.io/r/", Some("https://github.com/u/r"))
    }

    #[test]
    fn first_release() {
        let s = build_source(&cfg(), &urls(), &rel("1.0.0", 1), None, 10).unwrap();
        assert_eq!(s.identifier, "dev.openship.hello.source");
        assert_eq!(s.website.as_deref(), Some("https://u.github.io/r/"));
        let a = &s.apps[0];
        assert_eq!(a.icon_url, "https://u.github.io/r/assets/assets-icon.png");
        assert_eq!(
            a.screenshots,
            vec!["https://u.github.io/r/assets/docs-shots-1.png"]
        );
        assert_eq!(a.localized_description, "第一行");
        assert_eq!(a.tint_color.as_deref(), Some("3B82F6"));
        assert_eq!(a.version, "1.0.0");
        assert_eq!(a.versions.len(), 1);
        assert_eq!(a.versions[0].min_os_version.as_deref(), Some("13.0"));

        let json = serde_json::to_value(&s).unwrap();
        assert!(json["apps"][0]["downloadURL"].is_string());
        assert!(json["apps"][0]["versions"][0]["buildVersion"] == "1");
        assert!(json["iconURL"].is_string());
    }

    #[test]
    fn history_is_kept_newest_first_and_round_trips() {
        let s1 = build_source(&cfg(), &urls(), &rel("1.0.0", 1), None, 10).unwrap();
        let text = serde_json::to_string(&s1).unwrap();
        let s2 = build_source(
            &cfg(),
            &urls(),
            &rel("1.1.0", 2),
            Some(parse_source(&text).unwrap()),
            10,
        )
        .unwrap();
        let v: Vec<_> = s2.apps[0]
            .versions
            .iter()
            .map(|v| v.version.as_str())
            .collect();
        assert_eq!(v, ["1.1.0", "1.0.0"]);
        assert_eq!(s2.apps[0].version, "1.1.0");

        // 同版號重發：取代舊的，不會重複
        let s3 = build_source(&cfg(), &urls(), &rel("1.1.0", 3), Some(s2), 10).unwrap();
        assert_eq!(s3.apps[0].versions.len(), 2);
        assert_eq!(s3.apps[0].versions[0].build_version, "3");

        // 上限
        let s4 = build_source(&cfg(), &urls(), &rel("1.2.0", 4), Some(s3), 2).unwrap();
        let v: Vec<_> = s4.apps[0]
            .versions
            .iter()
            .map(|v| v.version.as_str())
            .collect();
        assert_eq!(v, ["1.2.0", "1.1.0"]);
    }

    #[test]
    fn keeps_unknown_fields_and_other_apps() {
        let prev = r#"{
          "name": "old", "identifier": "dev.openship.hello.source",
          "featuredApps": ["x"],
          "apps": [
            {"name":"Other","bundleIdentifier":"dev.other","developerName":"o","localizedDescription":"d",
             "iconURL":"i","versions":[],"version":"1","versionDate":"d","downloadURL":"u","size":1,
             "appPermissions":{"entitlements":[],"privacy":{}}},
            {"name":"Hello","bundleIdentifier":"dev.openship.hello","developerName":"o","localizedDescription":"d",
             "iconURL":"i","versions":[],"version":"1","versionDate":"d","downloadURL":"u","size":1,
             "category":"utilities",
             "appPermissions":{"entitlements":[],"privacy":{"NSCameraUsageDescription":"拍照"}}}
          ],
          "news": [{"title":"hi"}]
        }"#;
        let s = build_source(
            &cfg(),
            &urls(),
            &rel("1.0.0", 1),
            Some(parse_source(prev).unwrap()),
            10,
        )
        .unwrap();
        assert_eq!(s.apps.len(), 2);
        assert_eq!(s.apps[0].bundle_identifier, "dev.openship.hello");
        assert_eq!(s.apps[0].extra["category"], "utilities");
        assert_eq!(
            s.apps[0].app_permissions.privacy["NSCameraUsageDescription"],
            "拍照"
        );
        assert_eq!(s.extra["featuredApps"][0], "x");
        assert_eq!(s.news.len(), 1);
    }

    #[test]
    fn refuses_identifier_change() {
        let prev = r#"{"name":"x","identifier":"other.id","apps":[]}"#;
        let err = build_source(
            &cfg(),
            &urls(),
            &rel("1.0.0", 1),
            Some(parse_source(prev).unwrap()),
            10,
        )
        .unwrap_err();
        assert!(err.to_string().contains("other.id"));
    }

    #[test]
    fn empty_notes_are_dropped() {
        let mut r = rel("1.0.0", 1);
        r.notes = Some("  ".into());
        let s = build_source(&cfg(), &urls(), &r, None, 10).unwrap();
        assert!(s.apps[0].versions[0].localized_description.is_none());
    }
}

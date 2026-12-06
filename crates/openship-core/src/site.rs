//! 下載頁要的資料（`site.json`）。下載頁是靜態網站，build 時讀這份檔案。

use serde::Serialize;

use crate::source::{SiteUrls, Source};
use crate::{Config, Platform};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SiteData {
    pub language: String,
    pub app: SiteApp,
    pub latest: SiteVersion,
    pub downloads: Downloads,
    pub repo: Option<RepoInfo>,
    /// 歷史版本，新到舊。
    pub history: Vec<SiteVersion>,
    pub generated_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SiteApp {
    pub name: String,
    pub developer: String,
    pub subtitle: Option<String>,
    pub description: String,
    pub icon: String,
    pub screenshots: Vec<String>,
    pub tint_color: String,
    pub bundle_id: String,
    pub min_ios_version: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SiteVersion {
    pub version: String,
    pub date: String,
    pub notes: Option<String>,
    /// 這一版的 GitHub Release 頁面。
    pub release_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Downloads {
    pub apk: Option<String>,
    pub ipa: Option<String>,
    pub pwa: Option<String>,
    pub source: Option<String>,
    pub sidestore: Option<String>,
    pub altstore: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RepoInfo {
    pub url: String,
    pub commit: Option<String>,
    pub commit_url: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SiteInput {
    pub version: String,
    pub date: String,
    pub notes: Option<String>,
    pub apk_url: Option<String>,
    pub ipa_url: Option<String>,
    pub commit: Option<String>,
    pub generated_at: String,
}

/// 把網址做 percent-encode，給 `sidestore://source?url=` 用。
pub fn encode_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn build_site(
    cfg: &Config,
    urls: &SiteUrls,
    input: &SiteInput,
    source: Option<&Source>,
) -> SiteData {
    let release_url = |v: &str| urls.repo.as_ref().map(|r| format!("{r}/releases/tag/v{v}"));

    let mut downloads = Downloads::default();
    if cfg.has(Platform::Android) {
        downloads.apk = input.apk_url.clone();
    }
    if cfg.has(Platform::Ios) && input.ipa_url.is_some() {
        let src = urls.source_json();
        downloads.ipa = input.ipa_url.clone();
        downloads.sidestore = Some(format!("sidestore://source?url={}", encode_component(&src)));
        downloads.altstore = Some(format!("altstore://source?url={}", encode_component(&src)));
        downloads.source = Some(src);
    }
    if cfg.has(Platform::Web) {
        downloads.pwa = Some(format!("{}/app/", urls.base));
    }

    let latest = SiteVersion {
        version: input.version.clone(),
        date: input.date.clone(),
        notes: input.notes.clone().filter(|n| !n.trim().is_empty()),
        release_url: release_url(&input.version),
    };

    let mut history = vec![latest.clone()];
    if let Some(app) = source.and_then(|s| {
        s.apps
            .iter()
            .find(|a| a.bundle_identifier == cfg.app.bundle_id)
    }) {
        for v in &app.versions {
            if v.version != input.version {
                history.push(SiteVersion {
                    version: v.version.clone(),
                    date: v.date.clone(),
                    notes: v.localized_description.clone(),
                    release_url: release_url(&v.version),
                });
            }
        }
    }

    let repo = urls.repo.as_ref().map(|r| RepoInfo {
        url: r.clone(),
        commit: input.commit.clone(),
        commit_url: input.commit.as_ref().map(|c| format!("{r}/commit/{c}")),
    });

    SiteData {
        language: cfg.site.language.clone(),
        app: SiteApp {
            name: cfg.app.name.clone(),
            developer: cfg.app.developer.clone(),
            subtitle: cfg.app.subtitle.clone(),
            description: cfg.app.description.trim_end().to_string(),
            icon: urls.asset(&cfg.app.icon),
            screenshots: cfg.app.screenshots.iter().map(|s| urls.asset(s)).collect(),
            tint_color: cfg.app.tint_color.clone(),
            bundle_id: cfg.app.bundle_id.clone(),
            min_ios_version: cfg.app.min_ios_version.clone(),
        },
        latest,
        downloads,
        repo,
        history,
        generated_at: input.generated_at.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{Release, build_source};

    fn cfg(platforms: &str) -> Config {
        Config::parse(&format!(
            "app:\n  name: Hello\n  bundle_id: dev.openship.hello\n  developer: Liam\n  description: hi\n  icon: icon.png\nplatforms: {platforms}\n"
        ))
        .unwrap()
    }

    fn input(v: &str) -> SiteInput {
        SiteInput {
            version: v.into(),
            date: "2026-12-06T00:00:00Z".into(),
            notes: Some("更新".into()),
            apk_url: Some("https://x/app.apk".into()),
            ipa_url: Some("https://x/app.ipa".into()),
            commit: Some("abc123".into()),
            generated_at: "now".into(),
        }
    }

    #[test]
    fn encodes_urls() {
        assert_eq!(
            encode_component("https://u.github.io/r/apps.json"),
            "https%3A%2F%2Fu.github.io%2Fr%2Fapps.json"
        );
    }

    #[test]
    fn all_platforms() {
        let urls = SiteUrls::new("https://u.github.io/r", Some("https://github.com/u/r"));
        let c = cfg("[android, ios, web]");
        let rel = |v: &str| Release {
            version: v.into(),
            build: 1,
            date: "d".into(),
            notes: None,
            ipa_url: "i".into(),
            ipa_size: 1,
        };
        let s1 = build_source(&c, &urls, &rel("1.0.0"), None, 10).unwrap();
        let s2 = build_source(&c, &urls, &rel("1.1.0"), Some(s1), 10).unwrap();
        let d = build_site(&c, &urls, &input("1.1.0"), Some(&s2));
        assert_eq!(
            d.downloads.pwa.as_deref(),
            Some("https://u.github.io/r/app/")
        );
        assert_eq!(
            d.downloads.source.as_deref(),
            Some("https://u.github.io/r/apps.json")
        );
        assert!(
            d.downloads
                .sidestore
                .as_deref()
                .unwrap()
                .starts_with("sidestore://source?url=https%3A")
        );
        assert_eq!(
            d.latest.release_url.as_deref(),
            Some("https://github.com/u/r/releases/tag/v1.1.0")
        );
        let h: Vec<_> = d.history.iter().map(|v| v.version.as_str()).collect();
        assert_eq!(h, ["1.1.0", "1.0.0"]);
        assert_eq!(
            d.repo.unwrap().commit_url.as_deref(),
            Some("https://github.com/u/r/commit/abc123")
        );
    }

    #[test]
    fn missing_platforms_have_no_links() {
        let urls = SiteUrls::new("https://u.github.io/r", None);
        let d = build_site(&cfg("[android]"), &urls, &input("1.0.0"), None);
        assert!(d.downloads.apk.is_some());
        assert!(
            d.downloads.ipa.is_none()
                && d.downloads.sidestore.is_none()
                && d.downloads.pwa.is_none()
        );
        assert!(d.repo.is_none());
        assert!(d.latest.release_url.is_none());
    }
}

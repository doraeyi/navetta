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
    /// 主要的 APK：沒分架構時是唯一那個，分架構時是 arm64-v8a（現在絕大多數手機）。
    pub apk: Option<String>,
    /// 依架構分開打包時的每一個 APK，常用的排前面。沒分架構時是空的。
    pub apk_variants: Vec<ApkVariant>,
    pub ipa: Option<String>,
    pub pwa: Option<String>,
    pub source: Option<String>,
    pub sidestore: Option<String>,
    pub altstore: Option<String>,
    /// 開發者簽名模式的 `itms-services://` 安裝連結
    pub ota: Option<String>,
    /// 還沒登記的 iPhone 申請登記 UDID 的網址
    pub udid_request: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ApkVariant {
    /// Android ABI 名稱，例如 `arm64-v8a`。
    pub abi: String,
    pub url: String,
}

/// 下載頁上架構的排列順序：先給絕大多數手機用的 arm64，再來是舊手機、模擬器。
const ABI_ORDER: [&str; 3] = ["arm64-v8a", "armeabi-v7a", "x86_64"];

fn abi_rank(abi: &str) -> usize {
    ABI_ORDER
        .iter()
        .position(|a| *a == abi)
        .unwrap_or(ABI_ORDER.len())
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
    /// 依架構分開打包的 APK：（ABI, 網址）。
    pub apk_variants: Vec<(String, String)>,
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
        let mut variants: Vec<ApkVariant> = input
            .apk_variants
            .iter()
            .map(|(abi, url)| ApkVariant {
                abi: abi.clone(),
                url: url.clone(),
            })
            .collect();
        variants.sort_by(|a, b| {
            abi_rank(&a.abi)
                .cmp(&abi_rank(&b.abi))
                .then(a.abi.cmp(&b.abi))
        });
        downloads.apk = input
            .apk_url
            .clone()
            .or_else(|| variants.first().map(|v| v.url.clone()));
        downloads.apk_variants = variants;
    }
    if cfg.has(Platform::Ios) && input.ipa_url.is_some() {
        let src = urls.source_json();
        downloads.ipa = input.ipa_url.clone();
        downloads.sidestore = Some(format!("sidestore://source?url={}", encode_component(&src)));
        downloads.altstore = Some(format!("altstore://source?url={}", encode_component(&src)));
        downloads.source = Some(src);
        if let Some(info) = input
            .ipa_url
            .as_deref()
            .and_then(|ipa| crate::signing::build_signing(cfg, urls, &input.version, ipa))
        {
            downloads.ota = Some(info.install_url);
            downloads.udid_request = info.udid_service;
        }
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
            apk_variants: vec![],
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

    #[test]
    fn developer_signing_adds_install_link() {
        let urls = SiteUrls::new("https://u.github.io/r", Some("https://github.com/u/r"));
        let mut c = cfg("[ios]");
        let d = build_site(&c, &urls, &input("1.0.0"), None);
        assert!(d.downloads.ota.is_none() && d.downloads.udid_request.is_none());
        c.ios.developer_signing = Some(crate::config::DeveloperSigning {
            team_id: "GXS9LHUPCB".into(),
            release_tag: "signed".into(),
            udid_service: Some("https://udid.example.dev".into()),
        });
        let d = build_site(&c, &urls, &input("1.0.0"), None);
        assert!(d.downloads.ota.unwrap().starts_with("itms-services://"));
        assert_eq!(
            d.downloads.udid_request.as_deref(),
            Some("https://udid.example.dev")
        );
    }

    #[test]
    fn split_apks_default_to_arm64() {
        let urls = SiteUrls::new("https://u.github.io/r", None);
        let mut i = input("1.0.0");
        i.apk_url = None;
        i.apk_variants = ["x86_64", "armeabi-v7a", "arm64-v8a"]
            .iter()
            .map(|abi| (abi.to_string(), format!("https://x/app-{abi}.apk")))
            .collect();
        let d = build_site(&cfg("[android]"), &urls, &i, None);
        assert_eq!(
            d.downloads.apk.as_deref(),
            Some("https://x/app-arm64-v8a.apk")
        );
        let abis: Vec<_> = d
            .downloads
            .apk_variants
            .iter()
            .map(|v| v.abi.as_str())
            .collect();
        assert_eq!(abis, ["arm64-v8a", "armeabi-v7a", "x86_64"]);

        // 沒有 Android 平台時不列 APK
        let d = build_site(&cfg("[ios]"), &urls, &i, None);
        assert!(d.downloads.apk.is_none() && d.downloads.apk_variants.is_empty());
    }

    #[test]
    fn single_apk_has_no_variants() {
        let urls = SiteUrls::new("https://u.github.io/r", None);
        let d = build_site(&cfg("[android]"), &urls, &input("1.0.0"), None);
        assert_eq!(d.downloads.apk.as_deref(), Some("https://x/app.apk"));
        assert!(d.downloads.apk_variants.is_empty());
    }
}

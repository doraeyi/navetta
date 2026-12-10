//! 開發者簽名模式：簽名站每週把 IPA 重簽後放到固定的 GitHub Release，
//! 下載頁放一份寫死 IPA 網址的 manifest，iPhone 點 `itms-services://` 連結就能直接安裝。
//!
//! 這裡產生兩個檔案，都放在下載頁根目錄：
//! - `manifest.plist`：iPhone 安裝時讀的清單
//! - `signing.json`：簽名站讀的設定（要簽哪個 IPA、上傳到哪個 release）

use serde::{Deserialize, Serialize};

use crate::Config;
use crate::site::encode_component;
use crate::source::SiteUrls;

/// 簽好的 IPA 在 release 裡的檔名，固定不變，manifest 才能寫死網址。
pub const SIGNED_ASSET: &str = "signed.ipa";
pub const MANIFEST_FILE: &str = "manifest.plist";
pub const SIGNING_FILE: &str = "signing.json";
/// 簽名站跟簽好的 IPA 一起上傳到同一個 release，App 裡的 openship_update 套件讀它判斷有沒有新的簽名。
pub const SIGNED_STATUS: &str = "signed.json";

/// `signed.json` 的內容：release 裡那份簽名版是哪一版、什麼時候到期。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SignedStatus {
    pub version: String,
    /// Unix 秒數
    pub signed_at: i64,
    /// 描述檔的到期時間，Unix 秒數
    pub expires_at: i64,
}

/// 從 `embedded.mobileprovision` 讀出描述檔的到期時間（Unix 秒數）。
/// 檔案是 CMS 簽章包著一份 XML plist，只取 plist 那段來解析。
pub fn profile_expiry(provision: &[u8]) -> Option<i64> {
    let start = find(provision, b"<?xml")?;
    let end = find(&provision[start..], b"</plist>")? + start + b"</plist>".len();
    let dict: plist::Dictionary = plist::from_bytes(&provision[start..end]).ok()?;
    let date = dict.get("ExpirationDate")?.as_date()?;
    let since = std::time::SystemTime::from(date)
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    i64::try_from(since.as_secs()).ok()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SigningInfo {
    pub app_name: String,
    /// 原始的 bundle id
    pub bundle_id: String,
    /// 免費簽名後的 bundle id：`<bundle_id>.<team_id>`
    pub signed_bundle_id: String,
    pub team_id: String,
    pub version: String,
    /// 這一版沒簽名的 IPA，簽名站從這裡下載
    pub ipa_url: String,
    /// GitHub repo，`owner/name`
    pub repo: String,
    pub release_tag: String,
    pub asset_name: String,
    /// 簽好的 IPA 的固定網址
    pub signed_ipa_url: String,
    pub manifest_url: String,
    /// `itms-services://` 安裝連結
    pub install_url: String,
    pub udid_service: Option<String>,
}

/// 從 `https://github.com/owner/name` 取出 `owner/name`。
pub fn repo_slug(repo_url: &str) -> Option<String> {
    let rest = repo_url
        .trim_end_matches('/')
        .strip_prefix("https://github.com/")?;
    let mut parts = rest.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    (parts.next().is_none() && !owner.is_empty() && !name.is_empty())
        .then(|| format!("{owner}/{name}"))
}

pub fn install_link(manifest_url: &str) -> String {
    format!(
        "itms-services://?action=download-manifest&url={}",
        encode_component(manifest_url)
    )
}

/// 有設定開發者簽名、也知道 GitHub repo 時才會有。
pub fn build_signing(
    cfg: &Config,
    urls: &SiteUrls,
    version: &str,
    ipa_url: &str,
) -> Option<SigningInfo> {
    let ds = cfg.ios.developer_signing.as_ref()?;
    let repo_url = urls.repo.as_ref()?;
    let repo = repo_slug(repo_url)?;
    let manifest_url = format!("{}/{MANIFEST_FILE}", urls.base);
    Some(SigningInfo {
        app_name: cfg.app.name.clone(),
        bundle_id: cfg.app.bundle_id.clone(),
        signed_bundle_id: ds.signed_bundle_id(&cfg.app.bundle_id),
        team_id: ds.team_id.clone(),
        version: version.to_string(),
        ipa_url: ipa_url.to_string(),
        signed_ipa_url: format!(
            "{repo_url}/releases/download/{}/{SIGNED_ASSET}",
            ds.release_tag
        ),
        repo,
        release_tag: ds.release_tag.clone(),
        asset_name: SIGNED_ASSET.to_string(),
        install_url: install_link(&manifest_url),
        manifest_url,
        udid_service: ds
            .udid_service
            .as_ref()
            .map(|u| u.trim_end_matches('/').to_string()),
    })
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// iPhone 安裝時讀的 manifest。
pub fn manifest_plist(info: &SigningInfo) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>items</key>
  <array>
    <dict>
      <key>assets</key>
      <array>
        <dict>
          <key>kind</key>
          <string>software-package</string>
          <key>url</key>
          <string>{ipa}</string>
        </dict>
      </array>
      <key>metadata</key>
      <dict>
        <key>bundle-identifier</key>
        <string>{bundle}</string>
        <key>bundle-version</key>
        <string>{version}</string>
        <key>kind</key>
        <string>software</string>
        <key>title</key>
        <string>{title}</string>
      </dict>
    </dict>
  </array>
</dict>
</plist>
"#,
        ipa = xml(&info.signed_ipa_url),
        bundle = xml(&info.signed_bundle_id),
        version = xml(&info.version),
        title = xml(&info.app_name),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_profile_expiry() {
        let mut bytes = vec![0x30, 0x82, 0xff];
        bytes.extend_from_slice(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CreationDate</key><date>2026-12-03T02:00:00Z</date>
<key>ExpirationDate</key><date>2026-12-10T02:00:00Z</date>
</dict></plist>"#,
        );
        bytes.extend_from_slice(&[0xa0, 0x82, 0x00]);
        assert_eq!(profile_expiry(&bytes), Some(1_796_868_000));
        assert_eq!(profile_expiry(b"no plist here"), None);
    }

    #[test]
    fn signed_status_round_trips() {
        let s = SignedStatus {
            version: "0.2.6".into(),
            signed_at: 1,
            expires_at: 2,
        };
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, r#"{"version":"0.2.6","signed_at":1,"expires_at":2}"#);
    }

    fn cfg(extra: &str) -> Config {
        Config::parse(&format!(
            "app:\n  name: A & B\n  bundle_id: dev.openship.hello\n  developer: Liam\n  description: hi\n  icon: icon.png\n{extra}"
        ))
        .unwrap()
    }

    const SIGNING: &str = "ios:\n  developer_signing:\n    team_id: GXS9LHUPCB\n    udid_service: https://udid.example.dev/\n";

    #[test]
    fn reads_repo_slug() {
        assert_eq!(repo_slug("https://github.com/u/r").as_deref(), Some("u/r"));
        assert_eq!(repo_slug("https://github.com/u/r/").as_deref(), Some("u/r"));
        assert_eq!(repo_slug("https://github.com/u"), None);
        assert_eq!(repo_slug("https://gitlab.com/u/r"), None);
        assert_eq!(repo_slug("https://github.com/u/r/x"), None);
    }

    #[test]
    fn builds_signing_info() {
        let urls = SiteUrls::new("https://u.github.io/r", Some("https://github.com/u/r"));
        let info = build_signing(&cfg(SIGNING), &urls, "1.2.0", "https://x/app.ipa").unwrap();
        assert_eq!(info.signed_bundle_id, "dev.openship.hello.GXS9LHUPCB");
        assert_eq!(info.repo, "u/r");
        assert_eq!(
            info.signed_ipa_url,
            "https://github.com/u/r/releases/download/signed/signed.ipa"
        );
        assert_eq!(info.manifest_url, "https://u.github.io/r/manifest.plist");
        assert_eq!(
            info.install_url,
            "itms-services://?action=download-manifest&url=https%3A%2F%2Fu.github.io%2Fr%2Fmanifest.plist"
        );
        assert_eq!(
            info.udid_service.as_deref(),
            Some("https://udid.example.dev")
        );

        let plist = manifest_plist(&info);
        assert!(plist.contains("<string>dev.openship.hello.GXS9LHUPCB</string>"));
        assert!(plist.contains("<string>A &amp; B</string>"));
        assert!(plist.contains("<string>1.2.0</string>"));
    }

    #[test]
    fn needs_config_and_repo() {
        let urls = SiteUrls::new("https://u.github.io/r", Some("https://github.com/u/r"));
        assert!(build_signing(&cfg(""), &urls, "1", "i").is_none());
        let no_repo = SiteUrls::new("https://u.github.io/r", None);
        assert!(build_signing(&cfg(SIGNING), &no_repo, "1", "i").is_none());
    }
}

//! `navetta.yaml`：使用者 repo 根目錄的唯一設定檔。
//! workflow、source 產生器、下載頁都從這裡讀資料，避免同一件事設定兩次。

use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::Error;

pub const CONFIG_FILE: &str = "navetta.yaml";
/// 改名前的設定檔名稱，舊專案不用改檔名也能用。
pub const LEGACY_CONFIG_FILE: &str = "openship.yaml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Android,
    Ios,
    Web,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Platform::Android => "android",
            Platform::Ios => "ios",
            Platform::Web => "web",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub app: AppInfo,
    #[serde(default = "default_platforms")]
    pub platforms: Vec<Platform>,
    #[serde(default)]
    pub source: SourceInfo,
    #[serde(default)]
    pub site: SiteInfo,
    #[serde(default)]
    pub flutter: FlutterInfo,
    #[serde(default)]
    pub android: AndroidInfo,
    #[serde(default)]
    pub ios: IosInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppInfo {
    pub name: String,
    /// iOS bundle identifier，例如 `dev.example.hello`。
    pub bundle_id: String,
    /// Android 套件名稱，沒填就沿用 bundle_id。
    #[serde(default)]
    pub android_package: Option<String>,
    pub developer: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    pub description: String,
    /// 相對於 repo 根目錄的圖示路徑（建議 512×512 PNG）。
    pub icon: String,
    #[serde(default)]
    pub screenshots: Vec<String>,
    #[serde(default = "default_tint")]
    pub tint_color: String,
    #[serde(default = "default_min_ios")]
    pub min_ios_version: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceInfo {
    /// SideStore 裡顯示的來源名稱，預設是 app 名稱。
    #[serde(default)]
    pub name: Option<String>,
    /// 來源識別碼，預設是 `<bundle_id>.source`。
    #[serde(default)]
    pub identifier: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteInfo {
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for SiteInfo {
    fn default() -> Self {
        SiteInfo {
            language: default_language(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AndroidInfo {
    /// 依 CPU 架構分開打包 APK（arm64-v8a、armeabi-v7a、x86_64）。
    /// 每個檔案只含一種架構的原生程式庫，大小約是單一 APK 的三分之一。
    #[serde(default)]
    pub split_per_abi: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IosInfo {
    /// 開發者簽名模式：開發者電腦上的 Navetta 簽名站每週用開發者的 Apple ID 重簽。
    /// 每支 iPhone 第一次在簽名站接線安裝，之後在下載頁點一下就會更新。
    /// 沒設定就只有安裝精靈與 SideStore。
    #[serde(default)]
    pub developer_signing: Option<DeveloperSigning>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeveloperSigning {
    /// 簽名用 Apple ID 的 Team ID（10 碼，簽名站登入後會顯示）。
    /// 免費簽名會把 bundle id 改成 `<bundle_id>.<team_id>`，安裝連結要用這個。
    pub team_id: String,
    /// 放簽好 IPA 的 GitHub Release tag，簽名站每次覆蓋裡面的檔案。
    #[serde(default = "default_signed_tag")]
    pub release_tag: String,
    /// 選用：收集 UDID 的小服務網址（Navetta 的 udid-service），讓用戶先從網頁送出登記申請。
    /// 第一次安裝本來就要接線，接線安裝會自動登記，所以通常不需要。
    #[serde(default)]
    pub udid_service: Option<String>,
}

impl DeveloperSigning {
    /// 免費簽名後的 bundle id。
    pub fn signed_bundle_id(&self, bundle_id: &str) -> String {
        format!("{bundle_id}.{}", self.team_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlutterInfo {
    /// Flutter 專案相對於 repo 根目錄的位置。
    #[serde(default = "default_project_dir")]
    pub project_dir: String,
}

impl Default for FlutterInfo {
    fn default() -> Self {
        FlutterInfo {
            project_dir: default_project_dir(),
        }
    }
}

fn default_platforms() -> Vec<Platform> {
    vec![Platform::Android, Platform::Ios, Platform::Web]
}
fn default_tint() -> String {
    "#3B82F6".into()
}
fn default_min_ios() -> String {
    "13.0".into()
}
fn default_language() -> String {
    "zh-TW".into()
}
fn default_signed_tag() -> String {
    "signed".into()
}
fn default_project_dir() -> String {
    ".".into()
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, Error> {
        let cfg: Config = serde_yaml::from_str(text).map_err(|e| Error::Config(e.to_string()))?;
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Config, Error> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| Error::Config(format!("讀不到 {}：{e}", path.display())))?;
        Config::parse(&text)
    }

    /// 從目前目錄往上找 `navetta.yaml`；同一層沒有時也接受改名前的 `openship.yaml`。
    pub fn find(start: &Path) -> Option<PathBuf> {
        start.ancestors().find_map(|d| {
            [CONFIG_FILE, LEGACY_CONFIG_FILE]
                .iter()
                .map(|name| d.join(name))
                .find(|p| p.is_file())
        })
    }

    pub fn android_package(&self) -> &str {
        self.app
            .android_package
            .as_deref()
            .unwrap_or(&self.app.bundle_id)
    }

    pub fn source_name(&self) -> &str {
        self.source.name.as_deref().unwrap_or(&self.app.name)
    }

    pub fn source_identifier(&self) -> String {
        self.source
            .identifier
            .clone()
            .unwrap_or_else(|| format!("{}.source", self.app.bundle_id))
    }

    /// 檔名用的短名稱：`Hello Navetta!` → `hello-navetta`；全是非英數字時用 bundle id 最後一段。
    pub fn slug(&self) -> String {
        let mut out = String::new();
        for c in self.app.name.chars() {
            if c.is_ascii_alphanumeric() {
                out.push(c.to_ascii_lowercase());
            } else if !out.ends_with('-') {
                out.push('-');
            }
        }
        let out = out.trim_matches('-').to_string();
        if out.is_empty() {
            self.app
                .bundle_id
                .rsplit('.')
                .next()
                .unwrap_or("app")
                .to_ascii_lowercase()
        } else {
            out
        }
    }

    pub fn has(&self, p: Platform) -> bool {
        self.platforms.contains(&p)
    }

    /// 檢查格式；`root` 有給的話也會確認圖示與截圖檔案存在。
    /// 回傳所有問題，而不是遇到第一個就停，讓使用者一次改完。
    pub fn validate(&self, root: Option<&Path>) -> Vec<String> {
        let mut problems = Vec::new();
        let reverse_dns = Regex::new(r"^[A-Za-z][A-Za-z0-9-]*(\.[A-Za-z0-9-]+)+$").unwrap();
        let android_pkg = Regex::new(r"^[a-zA-Z][a-zA-Z0-9_]*(\.[a-zA-Z][a-zA-Z0-9_]*)+$").unwrap();
        let hex = Regex::new(r"^#[0-9A-Fa-f]{6}$").unwrap();
        let ios_ver = Regex::new(r"^\d+(\.\d+){0,2}$").unwrap();

        if self.app.name.trim().is_empty() {
            problems.push("app.name 不能是空的".into());
        }
        if self.app.developer.trim().is_empty() {
            problems.push("app.developer 不能是空的".into());
        }
        if !reverse_dns.is_match(&self.app.bundle_id) {
            problems.push(format!(
                "app.bundle_id「{}」格式不對，要像 dev.example.hello",
                self.app.bundle_id
            ));
        }
        if self.has(Platform::Android) && !android_pkg.is_match(self.android_package()) {
            problems.push(format!(
                "Android 套件名稱「{}」格式不對：每段要以英文字母開頭，只能有英數與底線（不能有 -）。可用 app.android_package 另外指定",
                self.android_package()
            ));
        }
        if !hex.is_match(&self.app.tint_color) {
            problems.push(format!(
                "app.tint_color「{}」要是 #RRGGBB",
                self.app.tint_color
            ));
        }
        if !ios_ver.is_match(&self.app.min_ios_version) {
            problems.push(format!(
                "app.min_ios_version「{}」要像 13.0",
                self.app.min_ios_version
            ));
        }
        if self.platforms.is_empty() {
            problems.push("platforms 至少要有一個（android、ios、web）".into());
        }
        if let Some(ds) = &self.ios.developer_signing {
            let team = Regex::new(r"^[A-Z0-9]{10}$").unwrap();
            let tag = Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*$").unwrap();
            if !self.has(Platform::Ios) {
                problems.push("ios.developer_signing 要搭配 platforms 裡的 ios".into());
            }
            if !team.is_match(&ds.team_id) {
                problems.push(format!(
                    "ios.developer_signing.team_id「{}」要是 10 碼大寫英數，例如 ABCDE12345",
                    ds.team_id
                ));
            }
            if !tag.is_match(&ds.release_tag) || ds.release_tag.starts_with('v') {
                problems.push(format!(
                    "ios.developer_signing.release_tag「{}」格式不對，也不能用 v 開頭（會跟版本 tag 混在一起）",
                    ds.release_tag
                ));
            }
            if let Some(url) = &ds.udid_service
                && !url.starts_with("https://")
            {
                problems.push(format!(
                    "ios.developer_signing.udid_service「{url}」要是 https:// 開頭的網址"
                ));
            }
        }
        let mut seen = std::collections::HashSet::new();
        for p in &self.platforms {
            if !seen.insert(*p) {
                problems.push(format!("platforms 裡的 {} 重複了", p.as_str()));
            }
        }
        if let Some(root) = root {
            let check = |rel: &str, label: &str, problems: &mut Vec<String>| {
                if !root.join(rel).is_file() {
                    problems.push(format!("{label}「{rel}」找不到檔案"));
                }
            };
            check(&self.app.icon, "app.icon", &mut problems);
            for s in &self.app.screenshots {
                check(s, "app.screenshots", &mut problems);
            }
            let project = root.join(&self.flutter.project_dir);
            if !project.join("pubspec.yaml").is_file() {
                problems.push(format!(
                    "flutter.project_dir「{}」底下沒有 pubspec.yaml",
                    self.flutter.project_dir
                ));
            }
            problems.extend(self.check_native_ids(&project));
        }
        problems
    }

    /// 設定檔裡的 bundle id 必須跟原生專案一致：SideStore 用它比對已安裝的 app，
    /// 不一致的話用戶永遠收不到更新。
    pub fn check_native_ids(&self, project: &Path) -> Vec<String> {
        let mut problems = Vec::new();
        if self.has(Platform::Ios) {
            let pbx = project.join("ios/Runner.xcodeproj/project.pbxproj");
            if let Ok(text) = std::fs::read_to_string(&pbx) {
                let re = Regex::new(r"PRODUCT_BUNDLE_IDENTIFIER = ([^;]+);").unwrap();
                let ids: std::collections::BTreeSet<String> = re
                    .captures_iter(&text)
                    .map(|c| c[1].trim().trim_matches('"').to_string())
                    .filter(|id| !id.ends_with(".RunnerTests"))
                    .collect();
                if !ids.is_empty() && !ids.contains(&self.app.bundle_id) {
                    problems.push(format!(
                        "app.bundle_id 是「{}」，但 iOS 專案用的是「{}」，兩邊要一樣",
                        self.app.bundle_id,
                        ids.into_iter().collect::<Vec<_>>().join("、")
                    ));
                }
            }
        }
        if self.has(Platform::Android) {
            for name in ["build.gradle.kts", "build.gradle"] {
                let Ok(text) = std::fs::read_to_string(project.join("android/app").join(name))
                else {
                    continue;
                };
                let re = Regex::new(r#"applicationId\s*=?\s*["']([^"']+)["']"#).unwrap();
                if let Some(c) = re.captures(&text)
                    && &c[1] != self.android_package()
                {
                    problems.push(format!(
                        "Android 套件名稱是「{}」，但 android/app/{name} 的 applicationId 是「{}」，兩邊要一樣",
                        self.android_package(),
                        &c[1]
                    ));
                }
                break;
            }
        }
        problems
    }
}

/// `navetta init` 寫出的範本。
pub const TEMPLATE: &str = r##"# Navetta 設定檔：workflow、SideStore source 與下載頁都從這裡讀資料。
app:
  name: My App
  # iOS bundle id，反向網域格式
  bundle_id: dev.example.myapp
  # Android 套件名稱，跟 bundle_id 一樣就不用填
  # android_package: dev.example.myapp
  developer: Your Name
  subtitle: 一句話介紹這個 app
  description: |
    這裡寫比較長的介紹，會出現在下載頁與 SideStore 裡。
  icon: assets/icon.png
  screenshots: []
  tint_color: "#3B82F6"
  min_ios_version: "13.0"

# 要發布的平台：android、ios、web（web 會做成 PWA）
platforms: [android, ios, web]

source:
  # SideStore 裡顯示的來源名稱，預設是 app 名稱
  # name: My App
  # identifier: dev.example.myapp.source

site:
  # 下載頁語言：zh-TW 或 en
  language: zh-TW

flutter:
  # Flutter 專案在 repo 裡的位置
  project_dir: .

android:
  # true：依 CPU 架構分開打包 APK，每個檔案小很多；下載頁預設給 arm64-v8a，其他架構列在下方
  split_per_abi: false

# ios:
#   # 開發者簽名模式：你的電腦上的 Navetta 簽名站每週重簽；每支 iPhone 第一次在簽名站接線安裝，
#   # 之後用戶在下載頁點一下就會更新
#   developer_signing:
#     team_id: ABCDE12345          # 簽名站登入後顯示的 Team ID
#     release_tag: signed          # 放簽好 IPA 的 release
"##;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Config {
        Config::parse(
            r#"
app:
  name: Hello
  bundle_id: dev.navetta.hello
  developer: Liam
  description: hi
  icon: icon.png
"#,
        )
        .unwrap()
    }

    #[test]
    fn finds_new_and_legacy_config_names() {
        let dir = tempfile::tempdir().unwrap();
        let sub = dir.path().join("app");
        std::fs::create_dir(&sub).unwrap();
        assert_eq!(Config::find(&sub), None);
        std::fs::write(dir.path().join(LEGACY_CONFIG_FILE), "x").unwrap();
        assert_eq!(
            Config::find(&sub),
            Some(dir.path().join(LEGACY_CONFIG_FILE))
        );
        std::fs::write(dir.path().join(CONFIG_FILE), "x").unwrap();
        assert_eq!(Config::find(&sub), Some(dir.path().join(CONFIG_FILE)));
    }

    #[test]
    fn defaults_are_filled() {
        let c = sample();
        assert_eq!(
            c.platforms,
            vec![Platform::Android, Platform::Ios, Platform::Web]
        );
        assert_eq!(c.source_identifier(), "dev.navetta.hello.source");
        assert_eq!(c.source_name(), "Hello");
        assert_eq!(c.android_package(), "dev.navetta.hello");
        assert_eq!(c.site.language, "zh-TW");
        assert!(c.validate(None).is_empty());
    }

    #[test]
    fn native_ids_must_match() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path();
        std::fs::create_dir_all(p.join("ios/Runner.xcodeproj")).unwrap();
        std::fs::create_dir_all(p.join("android/app")).unwrap();
        std::fs::write(
            p.join("ios/Runner.xcodeproj/project.pbxproj"),
            "PRODUCT_BUNDLE_IDENTIFIER = dev.navetta.hello;\nPRODUCT_BUNDLE_IDENTIFIER = dev.navetta.hello.RunnerTests;",
        )
        .unwrap();
        std::fs::write(
            p.join("android/app/build.gradle.kts"),
            "applicationId = \"dev.navetta.hello\"",
        )
        .unwrap();
        let mut c = sample();
        assert!(c.check_native_ids(p).is_empty());

        c.app.bundle_id = "dev.other.app".into();
        let problems = c.check_native_ids(p);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("iOS"));
        assert!(problems[1].contains("applicationId"));

        // Groovy 寫法、沒有原生資料夾都要能處理
        std::fs::remove_file(p.join("android/app/build.gradle.kts")).unwrap();
        std::fs::write(
            p.join("android/app/build.gradle"),
            "applicationId 'dev.other.app'",
        )
        .unwrap();
        assert_eq!(c.check_native_ids(p).len(), 1);
        assert!(c.check_native_ids(&p.join("nope")).is_empty());
    }

    #[test]
    fn slugs() {
        let mut c = sample();
        c.app.name = "Hello  Navetta!".into();
        assert_eq!(c.slug(), "hello-navetta");
        c.app.name = "記帳本".into();
        assert_eq!(c.slug(), "hello");
    }

    #[test]
    fn template_parses_and_validates() {
        let c = Config::parse(TEMPLATE).unwrap();
        assert!(c.validate(None).is_empty(), "{:?}", c.validate(None));
    }

    #[test]
    fn reports_every_problem() {
        let mut c = sample();
        c.app.bundle_id = "bad".into();
        c.app.tint_color = "blue".into();
        c.platforms = vec![Platform::Web, Platform::Web];
        let p = c.validate(None);
        assert_eq!(p.len(), 3, "{p:?}");
    }

    #[test]
    fn android_package_rejects_dash() {
        let mut c = sample();
        c.app.bundle_id = "dev.open-ship.hello".into();
        let p = c.validate(None);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("Android"));
        c.platforms = vec![Platform::Ios];
        assert!(c.validate(None).is_empty());
    }

    #[test]
    fn developer_signing() {
        let mut c = sample();
        assert!(c.ios.developer_signing.is_none());
        c = Config::parse(
            "app:
  name: Hello
  bundle_id: dev.navetta.hello
  developer: Liam
  description: hi
  icon: icon.png
ios:
  developer_signing:
    team_id: GXS9LHUPCB
",
        )
        .unwrap();
        let ds = c.ios.developer_signing.clone().unwrap();
        assert_eq!(ds.release_tag, "signed");
        assert_eq!(
            ds.signed_bundle_id("dev.navetta.hello"),
            "dev.navetta.hello.GXS9LHUPCB"
        );
        assert!(c.validate(None).is_empty(), "{:?}", c.validate(None));

        c.ios.developer_signing = Some(DeveloperSigning {
            team_id: "abc".into(),
            release_tag: "v1".into(),
            udid_service: Some("http://x".into()),
        });
        c.platforms = vec![Platform::Android];
        assert_eq!(c.validate(None).len(), 4, "{:?}", c.validate(None));
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let err = Config::parse("app:\n  name: x\n  nme: y\n").unwrap_err();
        assert!(err.to_string().contains("nme"));
    }

    #[test]
    fn checks_files_when_root_given() {
        let dir = tempfile::tempdir().unwrap();
        let c = sample();
        let p = c.validate(Some(dir.path()));
        assert!(p.iter().any(|m| m.contains("icon.png")));
        assert!(p.iter().any(|m| m.contains("pubspec.yaml")));
        std::fs::write(dir.path().join("icon.png"), b"x").unwrap();
        std::fs::write(dir.path().join("pubspec.yaml"), b"name: x").unwrap();
        assert!(c.validate(Some(dir.path())).is_empty());
    }
}

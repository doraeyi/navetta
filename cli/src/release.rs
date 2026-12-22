//! 發布流程用的指令：version、source、site。主要給 workflow 呼叫，本機也能跑來預覽。

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;
use navetta_core::site::{SiteInput, build_site};
use navetta_core::source::{Release, SiteUrls, Source, asset_name, build_source, parse_source};
use navetta_core::version::{Version, check_build_number, sync_project};

use crate::{github_output, load_config};

#[derive(Args)]
pub struct VersionArgs {
    /// git tag，例如 v1.2.3；預設讀 GITHUB_REF_NAME
    #[arg(long, env = "GITHUB_REF_NAME")]
    tag: String,
    /// 指定 build number（1～2100000000），預設由版本號算出
    #[arg(long)]
    build: Option<u64>,
    /// 把版本寫進 Flutter 專案（pubspec、Info.plist、build.gradle）
    #[arg(long)]
    sync: bool,
}

pub fn version(config: Option<&PathBuf>, a: VersionArgs) -> Result<()> {
    let v = Version::parse_tag(&a.tag)?;
    let build = match a.build {
        Some(b) => check_build_number(b)?,
        None => v.default_build_number()?,
    };
    let name = v.name();
    if a.sync {
        let (cfg, root) = load_config(config)?;
        let dir = root.join(&cfg.flutter.project_dir);
        let changed = sync_project(&dir, &name, build)?;
        for f in &changed {
            eprintln!("已更新 {}", f.display());
        }
    }
    println!("{name}+{build}");
    github_output(&[
        ("version", name),
        ("build", build.to_string()),
        ("prerelease", v.pre.is_some().to_string()),
    ])
}

#[derive(Args)]
pub struct SourceArgs {
    /// 這一版的版本號，例如 1.2.3（`navetta version` 印出的 + 前面那段）
    #[arg(long)]
    version: String,
    /// 這一版的 build number（`navetta version` 印出的 + 後面那段）
    #[arg(long)]
    build: u64,
    /// IPA 的下載網址（GitHub Release 資產）
    #[arg(long)]
    ipa_url: String,
    /// 本機的 IPA 檔，用來算檔案大小
    #[arg(long)]
    ipa: PathBuf,
    /// 下載頁網址，例如 https://user.github.io/repo
    #[arg(long)]
    site_url: String,
    /// 上一版的 apps.json；檔案不存在就當作第一次發布
    #[arg(long)]
    previous: Option<PathBuf>,
    /// 更新說明的檔案（Markdown 純文字）
    #[arg(long)]
    notes_file: Option<PathBuf>,
    /// 發布時間（ISO 8601），預設現在
    #[arg(long)]
    date: Option<String>,
    /// 最多保留幾個歷史版本
    #[arg(long, default_value_t = 30)]
    keep: usize,
    /// 產生的 apps.json 要存到哪裡
    #[arg(long, short, default_value = "apps.json")]
    out: PathBuf,
}

pub fn read_previous(path: Option<&Path>) -> Result<Option<Source>> {
    let Some(p) = path else { return Ok(None) };
    if !p.is_file() {
        eprintln!("沒有舊的 apps.json（{}），當作第一次發布", p.display());
        return Ok(None);
    }
    let text = std::fs::read_to_string(p)?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(parse_source(&text)?))
}

fn read_notes(path: Option<&Path>) -> Result<Option<String>> {
    path.map(|p| std::fs::read_to_string(p).with_context(|| format!("讀不到 {}", p.display())))
        .transpose()
        .map(|n| n.map(|s| s.trim().to_string()))
}

fn now() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn source(config: Option<&PathBuf>, a: SourceArgs) -> Result<()> {
    if a.keep == 0 {
        bail!("--keep 至少要 1（最新這一版一定會留著）");
    }
    let (cfg, _) = load_config(config)?;
    let size = std::fs::metadata(&a.ipa)
        .with_context(|| format!("讀不到 IPA：{}", a.ipa.display()))?
        .len();
    if size == 0 {
        bail!("IPA 是空檔案：{}", a.ipa.display());
    }
    let release = Release {
        version: a.version,
        build: a.build,
        date: a.date.unwrap_or_else(now),
        notes: read_notes(a.notes_file.as_deref())?,
        ipa_url: a.ipa_url,
        ipa_size: size,
    };
    let urls = SiteUrls::new(&a.site_url, None);
    let previous = read_previous(a.previous.as_deref())?;
    let src = build_source(&cfg, &urls, &release, previous, a.keep)?;
    write_json(&a.out, &src)?;
    println!(
        "已產生 {}（{} 個歷史版本）",
        a.out.display(),
        src.apps[0].versions.len()
    );
    Ok(())
}

#[derive(Args)]
pub struct SiteArgs {
    /// 這一版的版本號，例如 1.2.3
    #[arg(long)]
    version: String,
    /// 下載頁網址，例如 https://user.github.io/repo
    #[arg(long)]
    site_url: String,
    /// GitHub repo 網址，例如 https://github.com/user/repo
    #[arg(long)]
    repo_url: Option<String>,
    /// 這一版的 commit SHA，下載頁會連到它（要同時給 --repo-url）
    #[arg(long)]
    commit: Option<String>,
    /// 主要的 APK 下載網址（GitHub Release 資產）；沒給就用 --apk-variant 的第一個
    #[arg(long)]
    apk_url: Option<String>,
    /// 依架構分開打包的 APK，格式 ABI=網址，可重複，例如 --apk-variant arm64-v8a=https://…
    #[arg(long = "apk-variant", value_name = "ABI=URL")]
    apk_variants: Vec<String>,
    /// IPA 的下載網址（GitHub Release 資產）；不給就當作這一版沒有 iOS
    #[arg(long)]
    ipa_url: Option<String>,
    /// 這次產生的 apps.json，用來列出歷史版本
    #[arg(long)]
    source: Option<PathBuf>,
    /// 更新說明的檔案（Markdown 純文字）
    #[arg(long)]
    notes_file: Option<PathBuf>,
    /// 發布時間（ISO 8601），預設現在
    #[arg(long)]
    date: Option<String>,
    /// 把圖示與截圖複製到這個資料夾（下載頁的 assets/）
    #[arg(long)]
    assets_out: Option<PathBuf>,
    /// 產生的 site.json 要存到哪裡
    #[arg(long, short, default_value = "site.json")]
    out: PathBuf,
    /// 有設定 ios.developer_signing 時，把 manifest.plist 與 signing.json 寫到這個資料夾（下載頁根目錄）
    #[arg(long)]
    signing_out: Option<PathBuf>,
}

pub fn site(config: Option<&PathBuf>, a: SiteArgs) -> Result<()> {
    let (cfg, root) = load_config(config)?;
    let urls = SiteUrls::new(&a.site_url, a.repo_url.as_deref());
    let source = read_previous(a.source.as_deref())?;
    let date = a.date.unwrap_or_else(now);
    let input = SiteInput {
        version: a.version,
        date: date.clone(),
        notes: read_notes(a.notes_file.as_deref())?,
        apk_url: a.apk_url,
        apk_variants: a
            .apk_variants
            .iter()
            .map(|v| parse_apk_variant(v))
            .collect::<Result<_>>()?,
        ipa_url: a.ipa_url,
        commit: a.commit,
        generated_at: date,
    };
    let data = build_site(&cfg, &urls, &input, source.as_ref());
    write_json(&a.out, &data)?;

    if let Some(dir) = &a.signing_out {
        let info = input
            .ipa_url
            .as_deref()
            .and_then(|ipa| navetta_core::signing::build_signing(&cfg, &urls, &input.version, ipa));
        match info {
            Some(info) => {
                std::fs::create_dir_all(dir)?;
                std::fs::write(
                    dir.join(navetta_core::signing::MANIFEST_FILE),
                    navetta_core::signing::manifest_plist(&info),
                )?;
                write_json(&dir.join(navetta_core::signing::SIGNING_FILE), &info)?;
                println!("已產生開發者簽名的 manifest.plist 與 signing.json");
                let pubspec = root.join(&cfg.flutter.project_dir).join("pubspec.yaml");
                if let Some(hint) = update_hint(std::fs::read_to_string(pubspec).ok().as_deref()) {
                    // 在 GitHub Actions 上用 notice，會顯示在這次執行的摘要頁
                    if std::env::var_os("GITHUB_ACTIONS").is_some() {
                        println!("::notice title=App 內更新提醒::{hint}");
                    } else {
                        println!("提示：{hint}");
                    }
                }
            }
            None if cfg.ios.developer_signing.is_some() => {
                eprintln!(
                    "有設定 ios.developer_signing，但缺少 IPA 網址或 GitHub repo 網址，略過安裝連結"
                )
            }
            None => {}
        }
    }

    if let Some(dir) = a.assets_out {
        std::fs::create_dir_all(&dir)?;
        for rel in std::iter::once(&cfg.app.icon).chain(cfg.app.screenshots.iter()) {
            let from = root.join(rel);
            let to = dir.join(asset_name(rel));
            std::fs::copy(&from, &to).with_context(|| format!("複製 {} 失敗", from.display()))?;
        }
    }
    println!("已產生 {}", a.out.display());
    Ok(())
}

/// `arm64-v8a=https://…` → (ABI, 網址)
fn parse_apk_variant(s: &str) -> Result<(String, String)> {
    match s.split_once('=') {
        Some((abi, url)) if !abi.trim().is_empty() && !url.trim().is_empty() => {
            Ok((abi.trim().to_string(), url.trim().to_string()))
        }
        _ => bail!("--apk-variant 要寫成 ABI=網址，例如 arm64-v8a=https://…，收到「{s}」"),
    }
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    std::fs::write(path, text).with_context(|| format!("寫不進 {}", path.display()))
}

const UPDATE_PACKAGE: &str = "navetta_update";
/// 改名前的套件名稱，用它的 app 也不用再提示。
const LEGACY_UPDATE_PACKAGE: &str = "openship_update";
const UPDATE_DOCS: &str = "https://doraeyi.github.io/navetta/zh-TW/dev/in-app-update/";

/// 開發者簽名的 Flutter app 還沒接 navetta_update 時，提醒可以接。接了之後就不再出現。
fn update_hint(pubspec: Option<&str>) -> Option<String> {
    let pubspec = pubspec?;
    let uses = pubspec.lines().map(str::trim_start).any(|l| {
        [UPDATE_PACKAGE, LEGACY_UPDATE_PACKAGE]
            .iter()
            .any(|p| l.starts_with(&format!("{p}:")))
    });
    (!uses).then(|| {
        format!(
            "在 app 裡接上 {UPDATE_PACKAGE} 套件，簽名站重簽或發新版時，app 會自己提醒使用者更新，不用記得回下載頁。做法：{UPDATE_DOCS}"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::{parse_apk_variant, update_hint};

    #[test]
    fn hints_update_package_until_used() {
        let plain = "name: app\ndependencies:\n  flutter:\n    sdk: flutter\n";
        assert!(update_hint(Some(plain)).unwrap().contains("navetta_update"));
        let with = format!("{plain}  navetta_update: ^0.1.0\n");
        assert_eq!(update_hint(Some(&with)), None);
        let legacy = format!("{plain}  openship_update: ^0.1.0\n");
        assert_eq!(update_hint(Some(&legacy)), None);
        assert_eq!(update_hint(None), None);
    }

    #[test]
    fn apk_variant_args() {
        assert_eq!(
            parse_apk_variant("arm64-v8a=https://x/a.apk?x=1").unwrap(),
            ("arm64-v8a".into(), "https://x/a.apk?x=1".into())
        );
        assert!(parse_apk_variant("arm64-v8a").is_err());
        assert!(parse_apk_variant("=https://x").is_err());
    }
}

//! `navetta`：Navetta 的命令列工具。
//! 雲端 workflow 用它同步版本、產生 source 與下載頁資料；開發者在本機用它檢查設定、
//! 產生 iPhone 配對檔，以及（實驗性）在 Windows 上直接編譯並裝到 iPhone。

mod dev;
mod device;
mod release;

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use navetta_core::config::{CONFIG_FILE, Config, LEGACY_CONFIG_FILE, TEMPLATE};

#[derive(Parser)]
#[command(
    name = "navetta",
    version,
    about = "一次推 tag，同時發布 Android、iOS 與 PWA"
)]
struct Cli {
    /// navetta.yaml 的位置，預設從目前目錄往上找
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 在目前目錄建立 navetta.yaml 範本
    Init {
        /// 已經有設定檔也覆蓋
        #[arg(long)]
        force: bool,
    },
    /// 檢查 navetta.yaml 與它引用的檔案
    Validate,
    /// 從 tag 算出版本號與 build number，可同步寫進 Flutter 專案
    Version(release::VersionArgs),
    /// 產生 SideStore／AltStore source（apps.json）
    Source(release::SourceArgs),
    /// 產生下載頁資料（site.json）並複製圖示、截圖
    Site(release::SiteArgs),
    /// 列出 USB 連接的 iPhone
    Devices,
    /// 產生 SideStore 用的配對檔
    Pair(device::PairArgs),
    /// 本機開發（實驗性）
    Dev {
        #[command(subcommand)]
        target: dev::DevTarget,
    },
    /// 檢查本機開發環境
    Doctor,
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("錯誤：{e:#}");
        std::process::exit(1);
    }
}

/// repo 根目錄裡實際用的設定檔名稱：新的 navetta.yaml，或改名前的 openship.yaml。
fn config_name(root: &std::path::Path) -> &'static str {
    if !root.join(CONFIG_FILE).is_file() && root.join(LEGACY_CONFIG_FILE).is_file() {
        LEGACY_CONFIG_FILE
    } else {
        CONFIG_FILE
    }
}

/// 找到並讀入設定檔，回傳設定與 repo 根目錄。
pub fn load_config(explicit: Option<&PathBuf>) -> Result<(Config, PathBuf)> {
    let path = match explicit {
        Some(p) => p.clone(),
        None => {
            let cwd = std::env::current_dir()?;
            Config::find(&cwd)
                .with_context(|| format!("找不到 {CONFIG_FILE}。先執行 `navetta init` 建立一份"))?
        }
    };
    let cfg = Config::load(&path)?;
    let root = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    Ok((cfg, root))
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Init { force } => {
            init(std::path::Path::new("."), force)?;
            println!(
                "已建立 {CONFIG_FILE}，填好 app 名稱、bundle id 與圖示後執行 `navetta validate`"
            );
            Ok(())
        }
        Command::Validate => {
            let (cfg, root) = load_config(cli.config.as_ref())?;
            let problems = cfg.validate(Some(&root));
            let name = config_name(&root);
            if name == LEGACY_CONFIG_FILE {
                println!(
                    "提示：{LEGACY_CONFIG_FILE} 是改名前的檔名，還是讀得到；想改的話直接改成 {CONFIG_FILE}"
                );
            }
            if problems.is_empty() {
                println!("✔ {name} 沒有問題（平台：{}）", platforms(&cfg));
                github_output(&[
                    (
                        "platforms",
                        cfg.platforms
                            .iter()
                            .map(|p| p.as_str())
                            .collect::<Vec<_>>()
                            .join(","),
                    ),
                    ("project_dir", cfg.flutter.project_dir.clone()),
                    ("slug", cfg.slug()),
                    ("app_name", cfg.app.name.clone()),
                    ("android_split", cfg.android.split_per_abi.to_string()),
                ])
            } else {
                for p in &problems {
                    eprintln!("✘ {p}");
                }
                bail!("{name} 有 {} 個問題", problems.len())
            }
        }
        Command::Version(a) => release::version(cli.config.as_ref(), a),
        Command::Source(a) => release::source(cli.config.as_ref(), a),
        Command::Site(a) => release::site(cli.config.as_ref(), a),
        Command::Devices => device::devices(),
        Command::Pair(a) => device::pair(a),
        Command::Dev { target } => dev::run(cli.config.as_ref(), target),
        Command::Doctor => dev::doctor(),
    }
}

/// 在 `dir` 建立設定檔範本。已經有 navetta.yaml，或還在用改名前的 openship.yaml 時，
/// 沒加 --force 就不寫：新建的範本會優先被讀到，等於默默蓋掉原本的設定。
fn init(dir: &std::path::Path, force: bool) -> Result<PathBuf> {
    let path = dir.join(CONFIG_FILE);
    if !force {
        if path.exists() {
            bail!("{CONFIG_FILE} 已經存在；要覆蓋請加 --force");
        }
        if dir.join(LEGACY_CONFIG_FILE).is_file() {
            bail!(
                "這裡已經有改名前的 {LEGACY_CONFIG_FILE}，不用重新建立；想換新檔名的話直接把它改名成 {CONFIG_FILE}。真的要另外建一份新的範本請加 --force（之後會改讀新的 {CONFIG_FILE}）"
            );
        }
    }
    std::fs::write(&path, TEMPLATE)?;
    Ok(path)
}

fn platforms(cfg: &Config) -> String {
    cfg.platforms
        .iter()
        .map(|p| p.as_str())
        .collect::<Vec<_>>()
        .join("、")
}

/// 在 GitHub Actions 裡把結果寫進 `$GITHUB_OUTPUT`，讓後面的步驟讀得到。
pub fn github_output(pairs: &[(&str, String)]) -> Result<()> {
    let Ok(path) = std::env::var("GITHUB_OUTPUT") else {
        return Ok(());
    };
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    for (k, v) in pairs {
        if v.contains('\n') {
            writeln!(f, "{k}<<NAVETTA_EOF\n{v}\nNAVETTA_EOF")?;
        } else {
            writeln!(f, "{k}={v}")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_writes_template() {
        let dir = tempfile::tempdir().unwrap();
        let path = init(dir.path(), false).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), TEMPLATE);
    }

    #[test]
    fn init_keeps_existing_config() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(CONFIG_FILE), "mine").unwrap();
        assert!(init(dir.path(), false).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.path().join(CONFIG_FILE)).unwrap(),
            "mine"
        );
        init(dir.path(), true).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.path().join(CONFIG_FILE)).unwrap(),
            TEMPLATE
        );
    }

    #[test]
    fn init_does_not_shadow_legacy_config() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(LEGACY_CONFIG_FILE), "mine").unwrap();
        let err = init(dir.path(), false).unwrap_err().to_string();
        assert!(err.contains(LEGACY_CONFIG_FILE));
        assert!(!dir.path().join(CONFIG_FILE).exists());
        init(dir.path(), true).unwrap();
        assert!(dir.path().join(CONFIG_FILE).is_file());
    }
}

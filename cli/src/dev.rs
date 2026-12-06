//! 階段 3（實驗性）：在 Windows 上直接編譯並裝到 iPhone。
//!
//! 這裡不重寫編譯或簽名，只是包裝兩個既有工具，統一參數與錯誤訊息：
//! - Flutter 專案 → xcross（原生 Windows，不需要 WSL）
//! - SwiftPM 專案 → xtool（Windows 上透過 WSL 執行）
//!
//! iOS SDK 一律由使用者自己用 Apple ID 下載 Xcode.xip 後交給工具解開；
//! OpenShip 不下載、不附帶任何 Apple 檔案。

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};
use clap::{Subcommand, ValueEnum};
use openship_core::usbmuxd;

use crate::load_config;

#[derive(Subcommand)]
pub enum DevTarget {
    /// 編譯並安裝到 USB 連接的 iPhone
    Ios {
        /// 裝 release 版（不開熱重載，裝完可以拔線使用）
        #[arg(long)]
        release: bool,
        /// 指定裝置 UDID
        #[arg(long)]
        udid: Option<String>,
        /// 走 Wi‑Fi（需要 iOS 17 以上並開啟開發者模式）
        #[arg(long)]
        wifi: bool,
        /// 強制使用某個工具；預設看專案類型自動選
        #[arg(long, value_enum)]
        tool: Option<Tool>,
        /// 只印出會執行的指令，不實際執行
        #[arg(long)]
        dry_run: bool,
        /// `--` 後面的參數原封不動交給 xcross／xtool
        #[arg(last = true)]
        extra: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Tool {
    Xcross,
    Xtool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

pub fn detect_tool(dir: &Path) -> Option<Tool> {
    if dir.join("pubspec.yaml").is_file() {
        Some(Tool::Xcross)
    } else if dir.join("Package.swift").is_file() {
        Some(Tool::Xtool)
    } else {
        None
    }
}

/// 把 Windows 路徑轉成 WSL 裡的路徑：`D:\a\b` → `/mnt/d/a/b`。
pub fn to_wsl_path(p: &Path) -> Option<String> {
    let s = p.to_string_lossy().replace('\\', "/");
    let s = s.strip_prefix("//?/").unwrap_or(&s).to_string();
    let mut chars = s.chars();
    let drive = chars.next()?;
    if !drive.is_ascii_alphabetic() || chars.next()? != ':' {
        return None;
    }
    Some(format!(
        "/mnt/{}{}",
        drive.to_ascii_lowercase(),
        chars.as_str()
    ))
}

fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

pub struct Options<'a> {
    pub release: bool,
    pub udid: Option<&'a str>,
    pub wifi: bool,
    pub extra: &'a [String],
}

pub fn plan(tool: Tool, dir: &Path, o: &Options, windows: bool) -> Result<Plan> {
    let Options {
        release,
        udid,
        wifi,
        extra,
    } = *o;
    match tool {
        Tool::Xcross => {
            let mut args = vec!["flutter".to_string()];
            if release {
                // install 走 usbmuxd，不需要先開 tunnel。
                args.push("install".into());
                args.push("--release".into());
            } else {
                args.push("run".into());
            }
            if let Some(u) = udid {
                args.push("-u".into());
                args.push(u.into());
            }
            if wifi {
                args.push("--wifi".into());
            }
            args.extend(extra.iter().cloned());
            Ok(Plan {
                program: "xcross".into(),
                args,
                cwd: dir.to_path_buf(),
            })
        }
        Tool::Xtool => {
            if wifi || release || udid.is_some() {
                bail!(
                    "xtool 的 --wifi／--release／--udid 參數還沒統一，請改用 `--` 直接傳給 xtool，例如 `openship dev ios -- --help`"
                );
            }
            let mut cmd = String::from("xtool dev");
            for a in extra {
                cmd.push(' ');
                cmd.push_str(&sh_quote(a));
            }
            if windows {
                // 已經是 `D:\...` 這種絕對路徑就直接轉；相對路徑才補上目前目錄
                let wsl_dir = to_wsl_path(dir).or_else(|| {
                    std::path::absolute(dir)
                        .ok()
                        .and_then(|abs| to_wsl_path(&abs))
                });
                let Some(wsl_dir) = wsl_dir else {
                    bail!("無法把 {} 轉成 WSL 路徑", dir.display());
                };
                Ok(Plan {
                    program: "wsl".into(),
                    args: vec![
                        "-e".into(),
                        "bash".into(),
                        "-lc".into(),
                        format!("cd {} && {cmd}", sh_quote(&wsl_dir)),
                    ],
                    cwd: dir.to_path_buf(),
                })
            } else {
                let mut args = vec!["dev".to_string()];
                args.extend(extra.iter().cloned());
                Ok(Plan {
                    program: "xtool".into(),
                    args,
                    cwd: dir.to_path_buf(),
                })
            }
        }
    }
}

pub fn run(config: Option<&PathBuf>, target: DevTarget) -> Result<()> {
    let DevTarget::Ios {
        release,
        udid,
        wifi,
        tool,
        dry_run,
        extra,
    } = target;
    let dir = match load_config(config) {
        Ok((cfg, root)) => root.join(&cfg.flutter.project_dir),
        Err(_) => std::env::current_dir()?,
    };
    let tool = match tool.or_else(|| detect_tool(&dir)) {
        Some(t) => t,
        None => bail!(
            "{} 不是 Flutter（pubspec.yaml）或 SwiftPM（Package.swift）專案",
            dir.display()
        ),
    };
    let windows = cfg!(windows);
    let opts = Options {
        release,
        udid: udid.as_deref(),
        wifi,
        extra: &extra,
    };
    let plan = plan(tool, &dir, &opts, windows)?;

    eprintln!("⚠ openship dev 是實驗性功能，正式發布請推 tag 走雲端編譯。");
    eprintln!("> {} {}", plan.program, plan.args.join(" "));
    if dry_run {
        return Ok(());
    }

    match tool {
        Tool::Xcross if find_program("xcross").is_none() => bail!(
            "找不到 xcross。安裝方式：\n  irm https://raw.githubusercontent.com/arxdeus/xcross/main/install.ps1 | iex\n  xcross setup\n  xcross sdk install <你自己下載的 Xcode.xip>\n詳見 docs 的「Windows 本機開發」"
        ),
        Tool::Xtool if windows && find_program("wsl").is_none() => {
            bail!("xtool 在 Windows 上要透過 WSL 執行，請先執行 `wsl --install`")
        }
        _ => {}
    }
    if tool == Tool::Xcross && !release && !wifi {
        eprintln!(
            "提示：iOS 17 以上要先在系統管理員 PowerShell 執行 `xcross tunnel`，熱重載才連得上。"
        );
    }
    if tool == Tool::Xtool && windows {
        eprintln!(
            "提示：iPhone 要先用 usbipd 接進 WSL：`usbipd list` 找到 Apple 裝置，再 `usbipd attach --wsl --busid <BUSID>`。"
        );
    }

    let status = Command::new(&plan.program)
        .args(&plan.args)
        .current_dir(&plan.cwd)
        .status()?;
    if !status.success() {
        bail!("{} 結束碼 {}", plan.program, status.code().unwrap_or(-1));
    }
    Ok(())
}

/// 在 PATH 裡找執行檔（Windows 會試 .exe／.cmd／.bat）。
pub fn find_program(name: &str) -> Option<PathBuf> {
    let exts: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat", ""]
    } else {
        &[""]
    };
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|dir| {
        exts.iter()
            .map(|e| dir.join(format!("{name}{e}")))
            .find(|p| p.is_file())
    })
}

struct Check {
    name: &'static str,
    ok: bool,
    detail: String,
    hint: &'static str,
}

fn output_line(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).replace('\0', "");
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(String::from)
}

pub fn doctor() -> Result<()> {
    let mut checks = Vec::new();
    let mut tool = |name, program: &str, hint| {
        let found = find_program(program);
        checks.push(Check {
            name,
            ok: found.is_some(),
            detail: found
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "找不到".into()),
            hint,
        });
    };
    tool(
        "Flutter",
        "flutter",
        "https://docs.flutter.dev/get-started/install/windows",
    );
    tool(
        "xcross（Flutter iOS 本機編譯）",
        "xcross",
        "irm https://raw.githubusercontent.com/arxdeus/xcross/main/install.ps1 | iex，再執行 xcross setup",
    );
    tool(
        "Swift（xcross 需要）",
        "swift",
        "xcross setup 會引導安裝；需要 Swift 6.4 以上",
    );
    if cfg!(windows) {
        tool("WSL（xtool 需要）", "wsl", "wsl --install");
        tool(
            "usbipd（把 iPhone 接進 WSL）",
            "usbipd",
            "winget install usbipd",
        );
    }

    let device = match usbmuxd::list_devices() {
        Ok(list) => Check {
            name: "Apple 裝置服務",
            ok: true,
            detail: format!("正常，偵測到 {} 支 iPhone", list.len()),
            hint: "",
        },
        Err(e) => Check {
            name: "Apple 裝置服務",
            ok: false,
            detail: e.to_string(),
            hint: "安裝 iTunes 或 Microsoft Store 的「Apple 裝置」app",
        },
    };
    checks.push(device);

    if cfg!(windows) && find_program("wsl").is_some() {
        let xtool = output_line("wsl", &["-e", "bash", "-lc", "command -v xtool"]);
        checks.push(Check {
            name: "xtool（WSL 內）",
            ok: xtool.is_some(),
            detail: xtool.unwrap_or_else(|| "找不到".into()),
            hint: "依 https://xtool.sh/documentation/xtooldocs/installation-linux 在 WSL 裡安裝",
        });
    }

    let mut missing = 0;
    for c in &checks {
        println!(
            "{} {:<28} {}",
            if c.ok { "✔" } else { "✘" },
            c.name,
            c.detail
        );
        if !c.ok {
            missing += 1;
            println!("    → {}", c.hint);
        }
    }
    println!();
    println!("Flutter 專案需要：Flutter、xcross、Swift、Apple 裝置服務。");
    println!("SwiftPM 專案需要：WSL、usbipd、WSL 內的 xtool。");
    println!(
        "兩種都需要你自己用 Apple ID 下載 Xcode.xip 給工具解出 iOS SDK，OpenShip 不提供任何 Apple 檔案。"
    );
    if missing > 0 {
        println!("（有 {missing} 項沒過，用不到的那條路線可以忽略）");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wsl_paths() {
        assert_eq!(
            to_wsl_path(Path::new(r"D:\project\app")).as_deref(),
            Some("/mnt/d/project/app")
        );
        assert_eq!(
            to_wsl_path(Path::new(r"\\?\C:\x")).as_deref(),
            Some("/mnt/c/x")
        );
        assert_eq!(to_wsl_path(Path::new("/home/x")), None);
    }

    fn opts<'a>(
        release: bool,
        udid: Option<&'a str>,
        wifi: bool,
        extra: &'a [String],
    ) -> Options<'a> {
        Options {
            release,
            udid,
            wifi,
            extra,
        }
    }

    #[test]
    fn xcross_plans() {
        let d = Path::new("app");
        let p = plan(Tool::Xcross, d, &opts(false, None, false, &[]), true).unwrap();
        assert_eq!(
            (p.program.as_str(), p.args.join(" ")),
            ("xcross", "flutter run".into())
        );
        let extra = vec!["--verbose".to_string()];
        let p = plan(Tool::Xcross, d, &opts(true, Some("U1"), true, &extra), true).unwrap();
        assert_eq!(
            p.args.join(" "),
            "flutter install --release -u U1 --wifi --verbose"
        );
    }

    #[test]
    fn xtool_plans() {
        let extra = vec!["--x".to_string()];
        let p = plan(
            Tool::Xtool,
            Path::new(r"D:\it's"),
            &opts(false, None, false, &extra),
            true,
        )
        .unwrap();
        assert_eq!(p.program, "wsl");
        assert_eq!(p.args[3], r"cd '/mnt/d/it'\''s' && xtool dev '--x'");
        let p = plan(
            Tool::Xtool,
            Path::new("/x"),
            &opts(false, None, false, &[]),
            false,
        )
        .unwrap();
        assert_eq!(
            (p.program.as_str(), p.args.join(" ")),
            ("xtool", "dev".into())
        );
        assert!(
            plan(
                Tool::Xtool,
                Path::new("/x"),
                &opts(true, None, false, &[]),
                false
            )
            .is_err()
        );
    }

    #[test]
    fn detects_project_type() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(detect_tool(dir.path()), None);
        std::fs::write(dir.path().join("Package.swift"), "").unwrap();
        assert_eq!(detect_tool(dir.path()), Some(Tool::Xtool));
        std::fs::write(dir.path().join("pubspec.yaml"), "").unwrap();
        assert_eq!(detect_tool(dir.path()), Some(Tool::Xcross));
    }
}

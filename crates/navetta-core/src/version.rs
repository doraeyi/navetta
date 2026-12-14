//! 從 git tag 讀版本號，同步寫進 Flutter 專案。
//!
//! Flutter 的 Info.plist 與 build.gradle 預設引用 pubspec 的版本
//! （`$(FLUTTER_BUILD_NAME)`、`flutter.versionName`），所以主要改 pubspec；
//! 如果使用者把版本寫死在原生檔案裡，也一併改回引用 Flutter 的變數。

use std::path::{Path, PathBuf};

use regex::Regex;

use crate::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl Version {
    /// 接受 `v1.2.3`、`1.2.3`、`v1.2.3-beta.1`，也接受 `refs/tags/v1.2.3`。
    pub fn parse_tag(tag: &str) -> Result<Version, Error> {
        let t = tag.trim().trim_start_matches("refs/tags/");
        let t = t.strip_prefix('v').unwrap_or(t);
        let re = Regex::new(r"^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$").unwrap();
        let caps = re.captures(t).ok_or_else(|| {
            Error::Version(format!("tag「{tag}」不是 v主.次.修 的格式，例如 v1.2.3"))
        })?;
        let n = |i: usize| -> Result<u64, Error> {
            caps[i]
                .parse()
                .map_err(|_| Error::Version(format!("tag「{tag}」的數字太大")))
        };
        Ok(Version {
            major: n(1)?,
            minor: n(2)?,
            patch: n(3)?,
            pre: caps.get(4).map(|m| m.as_str().to_string()),
        })
    }

    /// 給人看的版本，例如 `1.2.3` 或 `1.2.3-beta.1`。
    pub fn name(&self) -> String {
        match &self.pre {
            Some(p) => format!("{}.{}.{}-{p}", self.major, self.minor, self.patch),
            None => format!("{}.{}.{}", self.major, self.minor, self.patch),
        }
    }

    /// 沒有指定 build number 時的預設值：主×1,000,000 + 次×1,000 + 修。
    /// 版本越新數字越大，Android 才能覆蓋安裝。
    pub fn default_build_number(&self) -> Result<u64, Error> {
        if self.minor >= 1000 || self.patch >= 1000 || self.major >= 2100 {
            return Err(Error::Version(
                "版本號太大，無法自動算出 build number，請用 --build 指定".into(),
            ));
        }
        let build = self.major * 1_000_000 + self.minor * 1_000 + self.patch;
        if build == 0 {
            return Err(Error::Version(
                "版本 0.0.0 算出的 build number 是 0，Android 不接受；請改用 v0.0.1 以上的版本，或用 --build 指定".into(),
            ));
        }
        Ok(build)
    }
}

/// Android 的 versionCode 上限（Google Play 規定）。
pub const MAX_BUILD_NUMBER: u64 = 2_100_000_000;

/// 檢查手動指定的 build number：Android 的 versionCode 必須是 1 到 2,100,000,000。
pub fn check_build_number(build: u64) -> Result<u64, Error> {
    if build == 0 || build > MAX_BUILD_NUMBER {
        return Err(Error::Version(format!(
            "build number 必須是 1 到 {MAX_BUILD_NUMBER} 之間的整數（Android versionCode 的限制），目前是 {build}"
        )));
    }
    Ok(build)
}

/// 改 pubspec.yaml 的 `version:`，沒有這行就加在 `name:` 後面。
pub fn update_pubspec(text: &str, version: &str, build: u64) -> Result<String, Error> {
    let line = format!("version: {version}+{build}");
    let re = Regex::new(r"(?m)^version:[^\r\n]*").unwrap();
    if re.is_match(text) {
        return Ok(re.replace(text, line.as_str()).into_owned());
    }
    let name = Regex::new(r"(?m)^name:[^\r\n]*").unwrap();
    let m = name.find(text).ok_or_else(|| {
        Error::Version("pubspec.yaml 裡沒有 name:，看起來不是 Flutter 專案".into())
    })?;
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + line.len() + 2);
    out.push_str(&text[..m.end()]);
    out.push_str(newline);
    out.push_str(&line);
    out.push_str(&text[m.end()..]);
    Ok(out)
}

/// Info.plist：版本欄位寫死的話改回 Flutter 變數。
pub fn fix_info_plist(text: &str) -> String {
    let mut out = text.to_string();
    for (key, var) in [
        ("CFBundleShortVersionString", "$(FLUTTER_BUILD_NAME)"),
        ("CFBundleVersion", "$(FLUTTER_BUILD_NUMBER)"),
    ] {
        let re = Regex::new(&format!(r"(<key>{key}</key>\s*<string>)([^<]*)(</string>)")).unwrap();
        out = re
            .replace(&out, |c: &regex::Captures| {
                format!("{}{}{}", &c[1], var, &c[3])
            })
            .into_owned();
    }
    out
}

/// build.gradle(.kts)：versionCode／versionName 寫死的話改回 flutter 變數。
pub fn fix_gradle(text: &str, kotlin_dsl: bool) -> String {
    let (code, name) = if kotlin_dsl {
        (
            "versionCode = flutter.versionCode",
            "versionName = flutter.versionName",
        )
    } else {
        (
            "versionCode flutter.versionCode",
            "versionName flutter.versionName",
        )
    };
    let code_re = Regex::new(r"(?m)^(\s*)versionCode\b[^\r\n]*").unwrap();
    let name_re = Regex::new(r"(?m)^(\s*)versionName\b[^\r\n]*").unwrap();
    let out = code_re.replace_all(text, |c: &regex::Captures| format!("{}{code}", &c[1]));
    name_re
        .replace_all(&out, |c: &regex::Captures| format!("{}{name}", &c[1]))
        .into_owned()
}

/// 對整個 Flutter 專案做同步，回傳有改到的檔案。
pub fn sync_project(project_dir: &Path, version: &str, build: u64) -> Result<Vec<PathBuf>, Error> {
    let mut changed = Vec::new();
    let mut apply =
        |path: PathBuf, f: &dyn Fn(&str) -> Result<String, Error>| -> Result<(), Error> {
            if !path.is_file() {
                return Ok(());
            }
            let old = std::fs::read_to_string(&path)?;
            let new = f(&old)?;
            if new != old {
                std::fs::write(&path, new)?;
                changed.push(path);
            }
            Ok(())
        };

    let pubspec = project_dir.join("pubspec.yaml");
    if !pubspec.is_file() {
        return Err(Error::Version(format!("{} 不存在", pubspec.display())));
    }
    apply(pubspec, &|t| update_pubspec(t, version, build))?;
    apply(project_dir.join("ios/Runner/Info.plist"), &|t| {
        Ok(fix_info_plist(t))
    })?;
    apply(project_dir.join("android/app/build.gradle"), &|t| {
        Ok(fix_gradle(t, false))
    })?;
    apply(project_dir.join("android/app/build.gradle.kts"), &|t| {
        Ok(fix_gradle(t, true))
    })?;
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tags() {
        let v = Version::parse_tag("refs/tags/v1.20.3").unwrap();
        assert_eq!(v.name(), "1.20.3");
        assert_eq!(v.default_build_number().unwrap(), 1_020_003);
        let v = Version::parse_tag("2.0.0-beta.1").unwrap();
        assert_eq!(v.name(), "2.0.0-beta.1");
        assert!(Version::parse_tag("v1.2").is_err());
        assert!(Version::parse_tag("release-1").is_err());
    }

    #[test]
    fn build_number_range() {
        // 0.0.0 算出 0，Android 不接受
        assert!(
            Version::parse_tag("v0.0.0")
                .unwrap()
                .default_build_number()
                .is_err()
        );
        assert_eq!(
            Version::parse_tag("v0.0.1")
                .unwrap()
                .default_build_number()
                .unwrap(),
            1
        );
        assert!(check_build_number(0).is_err());
        assert_eq!(check_build_number(1).unwrap(), 1);
        assert_eq!(
            check_build_number(MAX_BUILD_NUMBER).unwrap(),
            MAX_BUILD_NUMBER
        );
        assert!(check_build_number(MAX_BUILD_NUMBER + 1).is_err());
        // 自動算出的最大值也在範圍內
        let max = Version::parse_tag("v2099.999.999")
            .unwrap()
            .default_build_number()
            .unwrap();
        assert!(check_build_number(max).is_ok());
    }

    #[test]
    fn build_numbers_increase() {
        let a = Version::parse_tag("v1.9.999")
            .unwrap()
            .default_build_number()
            .unwrap();
        let b = Version::parse_tag("v1.10.0")
            .unwrap()
            .default_build_number()
            .unwrap();
        assert!(b > a);
        assert!(
            Version::parse_tag("v1.1000.0")
                .unwrap()
                .default_build_number()
                .is_err()
        );
    }

    #[test]
    fn pubspec_replace_and_insert() {
        let t = "name: hello\ndescription: x\nversion: 1.0.0+1\n";
        assert_eq!(
            update_pubspec(t, "1.2.3", 7).unwrap(),
            "name: hello\ndescription: x\nversion: 1.2.3+7\n"
        );
        let t = "name: hello\r\ndescription: x\r\n";
        assert_eq!(
            update_pubspec(t, "1.2.3", 7).unwrap(),
            "name: hello\r\nversion: 1.2.3+7\r\ndescription: x\r\n"
        );
        assert!(update_pubspec("foo: bar\n", "1.0.0", 1).is_err());
    }

    #[test]
    fn plist_literal_versions_are_restored() {
        let t = "<key>CFBundleShortVersionString</key>\n\t<string>1.0</string>\n<key>CFBundleVersion</key><string>3</string>";
        let out = fix_info_plist(t);
        assert!(out.contains("<string>$(FLUTTER_BUILD_NAME)</string>"));
        assert!(out.contains("<string>$(FLUTTER_BUILD_NUMBER)</string>"));
        assert_eq!(fix_info_plist(&out), out);
    }

    #[test]
    fn gradle_literal_versions_are_restored() {
        let t = "    defaultConfig {\n        versionCode 3\n        versionName \"1.0\"\n    }";
        let out = fix_gradle(t, false);
        assert!(out.contains("        versionCode flutter.versionCode\n"));
        assert!(out.contains("        versionName flutter.versionName\n"));
        let kts = fix_gradle("        versionCode = 3\n", true);
        assert_eq!(kts, "        versionCode = flutter.versionCode\n");
    }

    #[test]
    fn sync_touches_only_what_changes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(root.join("pubspec.yaml"), "name: a\nversion: 0.0.1+1\n").unwrap();
        std::fs::create_dir_all(root.join("android/app")).unwrap();
        std::fs::write(
            root.join("android/app/build.gradle.kts"),
            "versionCode = flutter.versionCode\n",
        )
        .unwrap();
        let changed = sync_project(root, "1.0.0", 1_000_000).unwrap();
        assert_eq!(changed, vec![root.join("pubspec.yaml")]);
        assert!(sync_project(&root.join("nope"), "1.0.0", 1).is_err());
    }
}

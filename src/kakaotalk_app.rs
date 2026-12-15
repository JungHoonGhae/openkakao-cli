//! Locate a KakaoTalk installation without depending on its localized app name,
//! and capture version-pinned bundle metadata for diagnostics and evidence bundles.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const BUNDLE_ID: &str = "com.kakao.KakaoTalkMac";
const APP_NAMES: [&str; 2] = ["KakaoTalk.app", "카카오톡.app"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledApp {
    pub path: PathBuf,
    pub version: String,
    pub build: String,
    pub bundle_id: String,
    pub info_plist_sha256: String,
    pub macos_version: Option<String>,
    pub locale: Option<String>,
}

fn sha256_file(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let digest = Sha256::digest(&bytes);
    Some(hex::encode(digest))
}

fn detect_macos_version() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
        (!version.is_empty()).then_some(version)
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

fn detect_locale() -> Option<String> {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(var) {
            let trimmed = value.trim();
            if !trimmed.is_empty() && trimmed != "C" && trimmed != "POSIX" {
                return Some(trimmed.split('.').next().unwrap_or(trimmed).to_string());
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("/usr/bin/defaults")
            .args(["read", "-g", "AppleLocale"])
            .output()
            .ok()?;
        if output.status.success() {
            let locale = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !locale.is_empty() {
                return Some(locale);
            }
        }
    }
    None
}

/// Search `roots` for a bundle carrying KakaoTalk's bundle identifier and
/// extract version-pinned metadata (`Info.plist` SHA-256, build, OS, locale).
pub fn find_in(roots: &[&Path]) -> Option<InstalledApp> {
    for root in roots {
        for name in APP_NAMES {
            let path = root.join(name);
            let plist_path = path.join("Contents/Info.plist");
            let Ok(dict) = plist::from_file::<_, plist::Dictionary>(&plist_path) else {
                continue;
            };
            if dict.get("CFBundleIdentifier").and_then(|v| v.as_string()) != Some(BUNDLE_ID) {
                continue;
            }
            let version = dict
                .get("CFBundleShortVersionString")
                .and_then(|v| v.as_string())
                .unwrap_or("unknown")
                .to_string();
            let build = dict
                .get("CFBundleVersion")
                .and_then(|v| v.as_string())
                .unwrap_or("unknown")
                .to_string();
            let info_plist_sha256 = sha256_file(&plist_path).unwrap_or_default();
            return Some(InstalledApp {
                path,
                version,
                build,
                bundle_id: BUNDLE_ID.to_string(),
                info_plist_sha256,
                macos_version: detect_macos_version(),
                locale: detect_locale(),
            });
        }
    }
    None
}

pub fn installed_app() -> Option<InstalledApp> {
    let mut roots = vec![PathBuf::from("/Applications")];
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join("Applications"));
    }
    let paths: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    find_in(&paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_localized_bundle_and_rejects_other_app_identity() {
        let dir = tempfile::tempdir().unwrap();
        for (name, id) in [
            ("KakaoTalk.app", "example.impostor"),
            ("카카오톡.app", BUNDLE_ID),
        ] {
            let contents = dir.path().join(name).join("Contents");
            std::fs::create_dir_all(&contents).unwrap();
            let mut dict = plist::Dictionary::new();
            dict.insert("CFBundleIdentifier".into(), id.into());
            dict.insert("CFBundleShortVersionString".into(), "26.8.0".into());
            dict.insert("CFBundleVersion".into(), "1204".into());
            plist::to_file_xml(contents.join("Info.plist"), &dict).unwrap();
        }
        let app = find_in(&[dir.path()]).unwrap();
        assert_eq!(app.path, dir.path().join("카카오톡.app"));
        assert_eq!(app.version, "26.8.0");
        assert_eq!(app.build, "1204");
        assert_eq!(app.info_plist_sha256.len(), 64);
    }
}

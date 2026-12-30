use anyhow::Result;
use owo_colors::OwoColorize;

use crate::ax_send::AxCheckStatus;
use crate::config::OpenKakaoConfig;
use crate::error::ErrorCode;
use crate::state::safety_snapshot;
use crate::util::{color_enabled, VERSION};

struct Check {
    name: String,
    status: CheckStatus,
    detail: String,
    code: Option<&'static str>,
    fix: Option<String>,
}

impl Default for Check {
    fn default() -> Self {
        Self {
            name: String::new(),
            status: CheckStatus::Ok,
            detail: String::new(),
            code: None,
            fix: None,
        }
    }
}

enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

const HOMEBREW_FORMULA: &str = "junghoonghae/openkakao/openkakao-cli";
const HOMEBREW_TAP: &str = "junghoonghae/openkakao";

/// Whether Homebrew's trust store (`brew trust`, Homebrew 7+) trusts this
/// formula or its tap. Unparseable data counts as untrusted.
fn homebrew_trusts_formula(trust_json: &str) -> bool {
    let Ok(trust) = serde_json::from_str::<serde_json::Value>(trust_json) else {
        return false;
    };
    let listed = |key: &str, wanted: &str| {
        trust[key]
            .as_array()
            .is_some_and(|entries| entries.iter().any(|entry| entry.as_str() == Some(wanted)))
    };
    listed("trustedformulae", HOMEBREW_FORMULA) || listed("trustedtaps", HOMEBREW_TAP)
}

/// `brew trust` guidance, only when this binary was installed from the tap.
fn homebrew_check() -> Option<Check> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    if !exe.to_string_lossy().contains("/Cellar/openkakao-cli/") {
        return None;
    }
    let trust_path = std::env::var_os("XDG_CONFIG_HOME")
        .map(|dir| std::path::PathBuf::from(dir).join("homebrew/trust.json"))
        .or_else(|| dirs::home_dir().map(|home| home.join(".homebrew/trust.json")))?;
    let trusted = std::fs::read_to_string(&trust_path)
        .map(|data| homebrew_trusts_formula(&data))
        .unwrap_or(false);
    Some(Check {
        name: "Homebrew tap trust".into(),
        status: if trusted {
            CheckStatus::Ok
        } else {
            CheckStatus::Warn
        },
        detail: if trusted {
            format!("{HOMEBREW_FORMULA} is trusted")
        } else {
            format!(
                "{HOMEBREW_FORMULA} is not in {}; Homebrew 7+ refuses to install or upgrade untrusted tap formulae",
                trust_path.display()
            )
        },
        code: (!trusted).then_some("homebrew_untrusted_tap"),
        fix: (!trusted).then(|| format!("brew trust --formula {HOMEBREW_FORMULA}")),
    })
}

/// AX readiness checks shared with `init`.
fn ax_checks(chat: Option<&str>) -> Vec<Check> {
    crate::ax_send::diagnose(chat)
        .into_iter()
        .map(|check| Check {
            name: check.name.into(),
            status: match check.status {
                AxCheckStatus::Ok => CheckStatus::Ok,
                AxCheckStatus::Warn => CheckStatus::Warn,
                AxCheckStatus::Fail => CheckStatus::Fail,
            },
            detail: check.detail,
            code: check.code.map(ErrorCode::as_str),
            fix: check.code.map(|code| code.fix().to_string()),
        })
        .collect()
}

/// Print AX readiness for `init` and report whether any check failed.
pub(crate) fn print_ax_checks(json: bool) -> (bool, Vec<serde_json::Value>) {
    let checks = ax_checks(None);
    let failed = checks
        .iter()
        .any(|check| matches!(check.status, CheckStatus::Fail));
    if !json {
        print_checks(&checks);
    }
    (failed, checks.iter().map(check_json).collect())
}

fn check_json(c: &Check) -> serde_json::Value {
    let mut item = serde_json::json!({
        "check": c.name,
        "status": match c.status {
            CheckStatus::Ok => "ok",
            CheckStatus::Warn => "warn",
            CheckStatus::Fail => "fail",
        },
        "detail": c.detail,
    });
    if let Some(code) = c.code {
        item["code"] = code.into();
    }
    if let Some(fix) = &c.fix {
        item["fix"] = fix.clone().into();
    }
    item
}

fn print_checks(checks: &[Check]) {
    for c in checks {
        let (icon, color_fn): (&str, fn(&str) -> String) = match c.status {
            CheckStatus::Ok => {
                if color_enabled() {
                    ("OK", |s: &str| format!("{}", s.green()))
                } else {
                    ("OK", |s: &str| s.to_string())
                }
            }
            CheckStatus::Warn => {
                if color_enabled() {
                    ("WARN", |s: &str| format!("{}", s.yellow()))
                } else {
                    ("WARN", |s: &str| s.to_string())
                }
            }
            CheckStatus::Fail => {
                if color_enabled() {
                    ("FAIL", |s: &str| format!("{}", s.red()))
                } else {
                    ("FAIL", |s: &str| s.to_string())
                }
            }
        };
        println!("  [{}] {}: {}", color_fn(icon), c.name, c.detail);
        if let Some(fix) = &c.fix {
            println!("         fix: {fix}");
        }
    }
}

#[derive(Debug)]
pub struct StrictDoctorFailure;

impl std::fmt::Display for StrictDoctorFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("doctor --strict found one or more failing checks")
    }
}

impl std::error::Error for StrictDoctorFailure {}

pub struct DoctorOptions<'a> {
    pub json: bool,
    pub chat: Option<&'a str>,
    pub ax_only: bool,
    pub strict: bool,
}

/// Settings in the user's config that only removed features read.
fn ignored_config_keys() -> Vec<&'static str> {
    crate::config::config_path()
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| crate::removed::config_keys_in(&text))
        .unwrap_or_default()
}

fn has_failing_checks(checks: &[Check]) -> bool {
    checks
        .iter()
        .any(|check| matches!(check.status, CheckStatus::Fail))
}

pub fn cmd_doctor(opts: DoctorOptions<'_>, config: &OpenKakaoConfig) -> Result<()> {
    let DoctorOptions {
        json,
        chat,
        ax_only,
        strict,
    } = opts;
    let mut checks: Vec<Check> = Vec::new();
    let safety = safety_snapshot(
        config.safety.min_hook_interval_secs.unwrap_or(2),
        config.safety.min_webhook_interval_secs.unwrap_or(2),
    )?;

    checks.push(Check {
        name: "State file".into(),
        status: CheckStatus::Ok,
        detail: safety.path.clone(),
        ..Default::default()
    });
    checks.push(Check {
        name: "Safety guards".into(),
        status: if safety.last_guard_reason.is_some() {
            CheckStatus::Warn
        } else {
            CheckStatus::Ok
        },
        detail: format!(
            "hook={}s, webhook={}s, hook_timeout={}s, webhook_timeout={}s, insecure_webhooks={}, last_guard={}",
            config.safety.min_hook_interval_secs.unwrap_or(2),
            config.safety.min_webhook_interval_secs.unwrap_or(2),
            config.safety.hook_timeout_secs.unwrap_or(20),
            config.safety.webhook_timeout_secs.unwrap_or(10),
            if config.safety.allow_insecure_webhooks { "allowed" } else { "blocked" },
            safety.last_guard_reason.as_deref().unwrap_or("none")
        ),
        ..Default::default()
    });

    let ignored = ignored_config_keys();
    if !ignored.is_empty() {
        checks.push(Check {
            name: "Removed settings".into(),
            status: CheckStatus::Warn,
            detail: format!("config.toml still has {}; ignored", ignored.join(", ")),
            fix: Some("Delete them from ~/.config/openkakao/config.toml".into()),
            ..Default::default()
        });
    }

    // 1. KakaoTalk.app installed version
    if let Some(app) = openkakao_cli::kakaotalk_app::installed_app() {
        checks.push(Check {
            name: "KakaoTalk.app".into(),
            status: CheckStatus::Ok,
            detail: format!(
                "v{} ({}) at {}",
                app.version,
                app.bundle_id,
                app.path.display()
            ),
            ..Default::default()
        });
    } else {
        checks.push(Check {
            name: "KakaoTalk.app".into(),
            status: CheckStatus::Fail,
            detail: "No KakaoTalk bundle with the expected identifier in /Applications or ~/Applications".into(),
            ..Default::default()
        });
    }

    // 2. KakaoTalk process running
    let skip_live_ax = std::env::var_os("OPENKAKAO_SKIP_LIVE_AX").is_some();
    if skip_live_ax {
        checks.push(Check {
            name: "KakaoTalk process".into(),
            status: CheckStatus::Warn,
            detail: "Skipped (OPENKAKAO_SKIP_LIVE_AX is set)".into(),
            ..Default::default()
        });
    } else {
        let pgrep_output = std::process::Command::new("pgrep")
            .args(["-x", "KakaoTalk"])
            .output();
        match pgrep_output {
            Ok(output) if output.status.success() => {
                let pids = String::from_utf8_lossy(&output.stdout).trim().to_string();
                checks.push(Check {
                    name: "KakaoTalk process".into(),
                    status: CheckStatus::Ok,
                    detail: format!("Running (PID: {})", pids.replace('\n', ", ")),
                    ..Default::default()
                });
            }
            _ => {
                checks.push(Check {
                    name: "KakaoTalk process".into(),
                    status: CheckStatus::Warn,
                    detail: "Not running. Start it with `open -g -b com.kakao.KakaoTalkMac`."
                        .into(),
                    ..Default::default()
                });
            }
        }
    }

    // 2b. AX path: permission, sign-in, main window (on any Space),
    // windows reached on other Spaces, chat-list search field, and (with
    // --chat) the open chat window.
    // Read-only: nothing is pressed, opened, or raised.
    if skip_live_ax {
        checks.push(Check {
            name: "Accessibility".into(),
            status: CheckStatus::Warn,
            detail: "Skipped (OPENKAKAO_SKIP_LIVE_AX is set)".into(),
            ..Default::default()
        });
    } else {
        checks.extend(ax_checks(chat));
    }
    checks.push(Check {
        name: "AX send gate".into(),
        status: if config.safety.allow_ax_send
            && !config.safety.allowed_send_chats.is_empty()
            && config.safety.device_owner_auth_grace_secs == 0
        {
            CheckStatus::Ok
        } else {
            // A grace window lets local processes send without a prompt.
            CheckStatus::Warn
        },
        detail: {
            let mut detail = format!(
                "allow_ax_send={}, {} allowlisted chat(s), device-owner auth grace {}s",
                config.safety.allow_ax_send,
                config.safety.allowed_send_chats.len(),
                config.safety.device_owner_auth_grace_secs
            );
            if let Some(left) = openkakao_cli::human_auth::device_owner_auth_grace_left() {
                detail.push_str(&format!(
                    " ({}s left before the next prompt)",
                    left.as_secs()
                ));
            }
            detail
        },
        fix: if !config.safety.allow_ax_send || config.safety.allowed_send_chats.is_empty() {
            Some("openkakao-cli init --allow-chat \"<exact chat name>\"".to_string())
        } else if config.safety.device_owner_auth_grace_secs > 0 {
            Some(
                "device_owner_auth_grace_secs is on: within the window any local process can send to allowlisted chats without a prompt. Set it to 0 unless every process on this Mac is yours."
                    .to_string(),
            )
        } else {
            None
        },
        ..Default::default()
    });
    checks.extend(homebrew_check());

    // 2c. Notification access (notif-watch receive path)
    let notif = crate::commands::notif_watch::check_access();
    checks.push(Check {
        name: "Notification access (notif-watch)".into(),
        // Warn (not Fail) either way — notif-watch is one optional receive path.
        status: if notif.db_readable && notif.kakao_registered && notif.schema_compatible {
            CheckStatus::Ok
        } else {
            CheckStatus::Warn
        },
        detail: notif.detail,
        ..Default::default()
    });

    let has_fail = has_failing_checks(&checks);

    // Output
    if json {
        let items: Vec<serde_json::Value> = checks.iter().map(check_json).collect();
        let out = serde_json::json!({
            "ok": !has_fail,
            "ax_only": ax_only,
            "checks": items,
            "safety_state": safety,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("openkakao-cli doctor (v{})", VERSION);
        println!();
        print_checks(&checks);

        println!();
        println!("  Tip: --chat \"<name>\" also inspects that open chat window; --strict exits 1 on any failure.");
    }

    if strict && has_fail {
        return Err(StrictDoctorFailure.into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homebrew_trust_accepts_the_formula_or_its_tap() {
        assert!(homebrew_trusts_formula(
            r#"{"trustedformulae": ["junghoonghae/openkakao/openkakao-cli"], "trustedtaps": []}"#
        ));
        assert!(homebrew_trusts_formula(
            r#"{"trustedformulae": [], "trustedtaps": ["junghoonghae/openkakao"]}"#
        ));
        assert!(!homebrew_trusts_formula(
            r#"{"trustedformulae": ["someone/else/openkakao-cli"]}"#
        ));
        assert!(!homebrew_trusts_formula("not json"));
    }

    #[test]
    fn check_json_includes_code_and_fix_only_when_present() {
        let plain = check_json(&Check {
            name: "x".into(),
            detail: "fine".into(),
            ..Default::default()
        });
        assert!(plain.get("code").is_none() && plain.get("fix").is_none());
        let coded = check_json(&Check {
            name: "y".into(),
            status: CheckStatus::Warn,
            code: Some("chat_list_filtered"),
            fix: Some("clear it".into()),
            ..Default::default()
        });
        assert_eq!(coded["status"], "warn");
        assert_eq!(coded["code"], "chat_list_filtered");
        assert_eq!(coded["fix"], "clear it");
    }

    #[test]
    fn has_failing_checks_distinguishes_warn_from_fail() {
        let ok_warn = vec![
            Check {
                name: "a".into(),
                status: CheckStatus::Ok,
                detail: "ok".into(),
                ..Default::default()
            },
            Check {
                name: "b".into(),
                status: CheckStatus::Warn,
                detail: "warn".into(),
                ..Default::default()
            },
        ];
        assert!(!has_failing_checks(&ok_warn));

        let with_fail = vec![
            Check {
                name: "a".into(),
                status: CheckStatus::Ok,
                detail: "ok".into(),
                ..Default::default()
            },
            Check {
                name: "c".into(),
                status: CheckStatus::Fail,
                detail: "fail".into(),
                ..Default::default()
            },
        ];
        assert!(has_failing_checks(&with_fail));
    }
}

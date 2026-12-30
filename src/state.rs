use std::fs;
use std::io::Write;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpenKakaoState {
    pub last_hook_at: Option<String>,
    pub last_webhook_at: Option<String>,
    pub last_guard_reason: Option<String>,
    pub last_guard_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SafetySnapshot {
    pub path: String,
    pub last_hook_at: Option<String>,
    pub last_webhook_at: Option<String>,
    pub last_guard_reason: Option<String>,
    pub last_guard_at: Option<String>,
    pub hook_available_in_secs: Option<u64>,
    pub webhook_available_in_secs: Option<u64>,
}

pub fn state_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not resolve home directory")?;
    Ok(home.join(".config").join("openkakao").join("state.json"))
}

pub fn load_state() -> Result<OpenKakaoState> {
    let path = state_path()?;
    if !path.exists() {
        return Ok(OpenKakaoState::default());
    }

    let data =
        fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    let state: OpenKakaoState = serde_json::from_str(&data)
        .with_context(|| format!("Failed to parse {}", path.display()))?;
    Ok(state)
}

pub fn save_state(state: &OpenKakaoState) -> Result<PathBuf> {
    let path = state_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create {}", parent.display()))?;
    }

    let data = serde_json::to_string_pretty(state).context("Failed to serialize state")?;

    #[cfg(unix)]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&path)
            .with_context(|| format!("Failed to create {}", path.display()))?
    };
    #[cfg(not(unix))]
    let mut file =
        fs::File::create(&path).with_context(|| format!("Failed to create {}", path.display()))?;

    file.write_all(data.as_bytes())
        .with_context(|| format!("Failed to write {}", path.display()))?;

    Ok(path)
}

fn parse_ts(value: Option<&str>) -> Option<DateTime<Utc>> {
    value
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc))
}

fn now_string() -> String {
    Utc::now().to_rfc3339()
}

fn rate_limit_remaining_secs(last_attempt: Option<&str>, minimum_secs: i64) -> Result<Option<u64>> {
    let now = Utc::now();
    let Some(last) = parse_ts(last_attempt) else {
        return Ok(None);
    };
    let remaining = (last + Duration::seconds(minimum_secs) - now).num_seconds();
    if remaining > 0 {
        Ok(Some(remaining as u64))
    } else {
        Ok(None)
    }
}

fn rate_limit_with_config(last_attempt: Option<&str>, minimum_secs: u64) -> Result<Option<u64>> {
    rate_limit_remaining_secs(last_attempt, minimum_secs as i64)
}

pub fn hook_remaining_secs(minimum_secs: u64) -> Result<Option<u64>> {
    rate_limit_with_config(load_state()?.last_hook_at.as_deref(), minimum_secs)
}

pub fn webhook_remaining_secs(minimum_secs: u64) -> Result<Option<u64>> {
    rate_limit_with_config(load_state()?.last_webhook_at.as_deref(), minimum_secs)
}

pub fn mark_hook_attempt() -> Result<()> {
    mutate_state(|state| state.last_hook_at = Some(now_string()))
}

pub fn mark_webhook_attempt() -> Result<()> {
    mutate_state(|state| state.last_webhook_at = Some(now_string()))
}

pub fn record_guard(reason: &str) -> Result<()> {
    mutate_state(|state| {
        state.last_guard_reason = Some(reason.to_string());
        state.last_guard_at = Some(now_string());
    })
}

pub fn safety_snapshot(min_hook_secs: u64, min_webhook_secs: u64) -> Result<SafetySnapshot> {
    let state = load_state()?;
    Ok(SafetySnapshot {
        path: state_path()?.display().to_string(),
        last_hook_at: state.last_hook_at,
        last_webhook_at: state.last_webhook_at,
        last_guard_reason: state.last_guard_reason,
        last_guard_at: state.last_guard_at,
        hook_available_in_secs: hook_remaining_secs(min_hook_secs)?,
        webhook_available_in_secs: webhook_remaining_secs(min_webhook_secs)?,
    })
}

fn mutate_state(mutator: impl FnOnce(&mut OpenKakaoState)) -> Result<()> {
    let mut state = load_state()?;
    mutator(&mut state);
    save_state(&state)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_written_by_older_versions_still_loads() {
        let state: OpenKakaoState = serde_json::from_str(
            r#"{"last_relogin_at": "2026-01-01T00:00:00Z", "consecutive_failures": 3,
                "last_unattended_send_at": null, "last_hook_at": "2026-01-02T00:00:00Z"}"#,
        )
        .unwrap();
        assert_eq!(state.last_hook_at.as_deref(), Some("2026-01-02T00:00:00Z"));
    }

    #[test]
    fn rate_limit_reports_remaining_time() {
        let now = Utc::now();
        let last = (now - Duration::seconds(30)).to_rfc3339();
        let remaining = rate_limit_remaining_secs(Some(&last), 60).unwrap();
        assert!(remaining.is_some());
        assert!(remaining.unwrap() <= 30);
    }
}

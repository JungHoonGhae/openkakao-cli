//! Events, filters, hooks and webhooks shared by `ax-watch` and `notif-watch`.

use std::time::Duration;

use anyhow::Result;
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;

use crate::state::{
    hook_remaining_secs, mark_hook_attempt, mark_webhook_attempt, record_guard,
    webhook_remaining_secs,
};
use crate::util::message_type_label;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookFormat {
    Raw,
    Slack,
    Discord,
}

impl WebhookFormat {
    pub fn from_str_opt(s: Option<&str>) -> Result<Self> {
        match s {
            None | Some("raw") => Ok(Self::Raw),
            Some("slack") => Ok(Self::Slack),
            Some("discord") => Ok(Self::Discord),
            Some(other) => anyhow::bail!(
                "Unknown webhook format '{}'. Expected: raw, slack, discord",
                other
            ),
        }
    }
}

#[derive(Debug, Clone)]
pub struct WatchHookConfig {
    pub command: Option<String>,
    pub webhook_url: Option<String>,
    pub webhook_headers: Vec<(String, String)>,
    pub webhook_signing_secret: Option<String>,
    pub webhook_format: WebhookFormat,
    pub chat_names: Vec<String>,
    pub keywords: Vec<String>,
    pub fail_fast: bool,
    pub min_hook_interval_secs: u64,
    pub min_webhook_interval_secs: u64,
    pub hook_timeout_secs: u64,
    pub webhook_timeout_secs: u64,
}

#[derive(Debug, Clone)]
pub struct WatchMessageEvent {
    pub event_type: &'static str,
    pub received_at: String,
    pub method: String,
    pub chat_id: i64,
    pub chat_name: String,
    pub log_id: i64,
    pub author_id: i64,
    pub author_nickname: String,
    pub message_type: i32,
    pub message: String,
    pub attachment: String,
    pub unread: i32,
}

impl WatchMessageEvent {
    pub fn as_json(&self) -> Value {
        serde_json::json!({
            "content_trust": "untrusted_external",
            "untrusted_fields": ["chat_name", "author_nickname", "message"],
            "event_type": self.event_type,
            "received_at": self.received_at,
            "method": self.method,
            "chat_id": self.chat_id,
            "chat_name": self.chat_name,
            "log_id": self.log_id,
            "author_id": self.author_id,
            "author_nickname": self.author_nickname,
            "message_type": self.message_type,
            "message": self.message,
            "attachment": self.attachment,
            "unread": self.unread,
        })
    }
}

pub fn watch_hook_matches(config: &WatchHookConfig, event: &WatchMessageEvent) -> bool {
    if !config.chat_names.is_empty() && !config.chat_names.contains(&event.chat_name) {
        return false;
    }

    if !config.keywords.is_empty() {
        let haystack = event.message.to_lowercase();
        if !config
            .keywords
            .iter()
            .any(|keyword| haystack.contains(&keyword.to_lowercase()))
        {
            return false;
        }
    }

    true
}

pub fn parse_webhook_header(header: &str) -> Result<(String, String)> {
    let (name, value) = header
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("invalid webhook header, expected 'Name: Value'"))?;
    let name = name.trim();
    let value = value.trim();
    if name.is_empty() || value.is_empty() {
        anyhow::bail!("invalid webhook header, expected non-empty name and value");
    }
    Ok((name.to_string(), value.to_string()))
}

pub fn build_webhook_signature(secret: &str, timestamp: &str, payload: &[u8]) -> Result<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .map_err(|e| anyhow::anyhow!("failed to initialize webhook signer: {}", e))?;
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(payload);
    Ok(format!(
        "sha256={}",
        hex::encode(mac.finalize().into_bytes())
    ))
}

fn is_loopback_host(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

pub fn validate_webhook_url(webhook_url: &str, allow_insecure_webhooks: bool) -> Result<()> {
    let url = reqwest::Url::parse(webhook_url)
        .map_err(|e| anyhow::anyhow!("invalid webhook URL '{}': {}", webhook_url, e))?;
    match url.scheme() {
        "https" => Ok(()),
        "http" => {
            let host = url.host_str().unwrap_or_default();
            if is_loopback_host(host) || allow_insecure_webhooks {
                Ok(())
            } else {
                anyhow::bail!(
                    "refusing insecure webhook URL '{}'; use https or localhost, or opt in via config safety.allow_insecure_webhooks = true",
                    webhook_url
                )
            }
        }
        other => anyhow::bail!(
            "unsupported webhook URL scheme '{}'; use https or localhost http",
            other
        ),
    }
}

/// Execute a local hook command asynchronously using tokio::process::Command
/// with proper async timeout instead of polling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkDelivery {
    Delivered,
    RateLimited { remaining_secs: u64 },
}

pub async fn run_watch_command_hook_async(
    config: &WatchHookConfig,
    event: &WatchMessageEvent,
) -> Result<SinkDelivery> {
    let command = config
        .command
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("missing hook command"))?;
    if let Some(remaining) = hook_remaining_secs(config.min_hook_interval_secs)? {
        record_guard("hook_rate_limited")?;
        eprintln!(
            "[guard/hook] Skipping local hook for chat {} log {}: {}s rate-limit remaining.",
            event.chat_id, event.log_id, remaining
        );
        return Ok(SinkDelivery::RateLimited {
            remaining_secs: remaining,
        });
    }
    mark_hook_attempt()?;
    let payload = serde_json::to_vec_pretty(&event.as_json())?;

    let mut child = tokio::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .env("OPENKAKAO_EVENT_TYPE", event.event_type)
        .env("OPENKAKAO_CHAT_ID", event.chat_id.to_string())
        .env("OPENKAKAO_CHAT_NAME", &event.chat_name)
        .env("OPENKAKAO_LOG_ID", event.log_id.to_string())
        .env("OPENKAKAO_AUTHOR_ID", event.author_id.to_string())
        .env("OPENKAKAO_AUTHOR_NICKNAME", &event.author_nickname)
        .env("OPENKAKAO_MESSAGE_TYPE", event.message_type.to_string())
        .env(
            "OPENKAKAO_MESSAGE_TYPE_LABEL",
            message_type_label(event.message_type),
        )
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .spawn()?;

    if let Some(mut stdin) = child.stdin.take() {
        use tokio::io::AsyncWriteExt;
        if let Err(error) = stdin.write_all(&payload).await {
            let _ = child.kill().await;
            return Err(anyhow::anyhow!(
                "failed to write the complete event payload to hook stdin: {error}"
            ));
        }
    }

    let timeout = Duration::from_secs(config.hook_timeout_secs.max(1));
    match tokio::time::timeout(timeout, child.wait()).await {
        Ok(Ok(status)) if status.success() => Ok(SinkDelivery::Delivered),
        Ok(Ok(status)) => Err(anyhow::anyhow!(
            "hook command exited with status {}",
            status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "terminated by signal".to_string())
        )),
        Ok(Err(e)) => Err(anyhow::anyhow!("hook command failed: {}", e)),
        Err(_) => {
            let _ = child.kill().await;
            Err(anyhow::anyhow!(
                "hook command timed out after {}s",
                config.hook_timeout_secs
            ))
        }
    }
}

pub fn run_watch_webhook(
    config: &WatchHookConfig,
    event: &WatchMessageEvent,
) -> Result<SinkDelivery> {
    let webhook_url = config
        .webhook_url
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("missing webhook url"))?;
    if let Some(remaining) = webhook_remaining_secs(config.min_webhook_interval_secs)? {
        record_guard("webhook_rate_limited")?;
        eprintln!(
            "[guard/webhook] Skipping webhook for chat {} log {}: {}s rate-limit remaining.",
            event.chat_id, event.log_id, remaining
        );
        return Ok(SinkDelivery::RateLimited {
            remaining_secs: remaining,
        });
    }
    mark_webhook_attempt()?;
    let payload_json = match &config.webhook_format {
        WebhookFormat::Slack => {
            serde_json::json!({
                "text": format!(
                    "*[{}]* {}: {}",
                    event.chat_name, event.author_nickname, event.message
                ),
                "blocks": [
                    {
                        "type": "section",
                        "text": {
                            "type": "mrkdwn",
                            "text": format!(
                                "*{}* in _{}_\n{}",
                                event.author_nickname, event.chat_name, event.message
                            )
                        }
                    },
                    {
                        "type": "context",
                        "elements": [
                            {
                                "type": "mrkdwn",
                                "text": format!(
                                    "chat:{} | log:{} | type:{}",
                                    event.chat_id, event.log_id,
                                    message_type_label(event.message_type)
                                )
                            }
                        ]
                    }
                ]
            })
        }
        WebhookFormat::Discord => {
            serde_json::json!({
                "content": format!(
                    "**[{}]** {}: {}",
                    event.chat_name, event.author_nickname, event.message
                ),
                "embeds": [
                    {
                        "title": format!("Message in {}", event.chat_name),
                        "description": event.message,
                        "color": 16764229,
                        "fields": [
                            {"name": "Author", "value": &event.author_nickname, "inline": true},
                            {"name": "Type", "value": message_type_label(event.message_type), "inline": true},
                            {"name": "Chat ID", "value": event.chat_id.to_string(), "inline": true}
                        ],
                        "timestamp": &event.received_at
                    }
                ]
            })
        }
        WebhookFormat::Raw => event.as_json(),
    };
    let payload = serde_json::to_vec(&payload_json)?;
    let client = build_webhook_client(config.webhook_timeout_secs)?;
    let mut request = client
        .post(webhook_url)
        .header("Content-Type", "application/json");

    for (name, value) in &config.webhook_headers {
        request = request.header(name, value);
    }

    if let Some(secret) = &config.webhook_signing_secret {
        let timestamp = chrono::Utc::now().timestamp().to_string();
        let signature = build_webhook_signature(secret, &timestamp, &payload)?;
        request = request
            .header("X-OpenKakao-Timestamp", &timestamp)
            .header("X-OpenKakao-Signature", signature);
    }

    let response = request.body(payload).send()?;
    if response.status().is_success() {
        Ok(SinkDelivery::Delivered)
    } else {
        Err(anyhow::anyhow!(
            "webhook returned non-success status {}",
            response.status()
        ))
    }
}

fn build_webhook_client(timeout_secs: u64) -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(timeout_secs.max(1)))
        // Validation applies to the configured destination only. Following a
        // redirect could leak the payload or caller-supplied headers to an
        // unvalidated host/scheme, so webhook redirects are fail-closed.
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}

/// Emit one local-watch event to every configured sink, then apply the shared
/// emit→hook→webhook→fail_fast policy used by `ax-watch` and `notif-watch`.
///
/// - `json`: print the event as NDJSON to stdout; otherwise write `human_line`
///   (already formatted by the caller) to stderr.
/// - `has_sinks`: whether a command hook or webhook is configured.
/// - `source_label`: prefixes error lines, e.g. `[ax-watch] hook failed: …`.
///
/// Returns `Err` only when a sink fails **and** `fail_fast` is set. Otherwise
/// failures are reported to callers so durable receivers can defer their
/// acknowledgement while ordinary watch loops keep running.
#[derive(Debug, Default)]
pub struct DispatchReport {
    pub sink_errors: Vec<String>,
}

impl DispatchReport {
    pub fn is_success(&self) -> bool {
        self.sink_errors.is_empty()
    }

    pub fn error_summary(&self) -> String {
        self.sink_errors.join("; ")
    }
}

pub async fn dispatch_event(
    event: &WatchMessageEvent,
    hook_config: &WatchHookConfig,
    has_sinks: bool,
    json: bool,
    human_line: &str,
    source_label: &str,
) -> Result<DispatchReport> {
    let mut report = DispatchReport::default();
    if json {
        let serialized = event.as_json().to_string();
        if crate::util::quarantine_enabled() {
            println!(
                "{}",
                openkakao_cli::redaction::quarantine_untrusted(&serialized)
            );
        } else {
            println!("{serialized}");
        }
    } else if crate::util::quarantine_enabled() {
        eprintln!(
            "{}",
            openkakao_cli::redaction::quarantine_untrusted(human_line)
        );
    } else {
        eprintln!("{human_line}");
    }

    if has_sinks && watch_hook_matches(hook_config, event) {
        if hook_config.command.is_some() {
            match run_watch_command_hook_async(hook_config, event).await {
                Ok(SinkDelivery::Delivered) => {}
                Ok(SinkDelivery::RateLimited { remaining_secs }) => {
                    report
                        .sink_errors
                        .push(format!("hook rate-limited for {remaining_secs}s"));
                }
                Err(e) => {
                    eprintln!("[{source_label}] hook failed: {e}");
                    if hook_config.fail_fast {
                        return Err(e);
                    }
                    report.sink_errors.push(format!("hook: {e}"));
                }
            }
        }
        if hook_config.webhook_url.is_some() {
            let cfg = hook_config.clone();
            let ev = event.clone();
            match tokio::task::spawn_blocking(move || run_watch_webhook(&cfg, &ev))
                .await
                .unwrap_or_else(|e| Err(anyhow::anyhow!(e)))
            {
                Ok(SinkDelivery::Delivered) => {}
                Ok(SinkDelivery::RateLimited { remaining_secs }) => {
                    report
                        .sink_errors
                        .push(format!("webhook rate-limited for {remaining_secs}s"));
                }
                Err(e) => {
                    eprintln!("[{source_label}] webhook failed: {e}");
                    if hook_config.fail_fast {
                        return Err(e);
                    }
                    report.sink_errors.push(format!("webhook: {e}"));
                }
            }
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn default_test_hook_config() -> WatchHookConfig {
        WatchHookConfig {
            command: None,
            webhook_url: None,
            webhook_headers: vec![],
            webhook_signing_secret: None,
            webhook_format: WebhookFormat::Raw,
            chat_names: vec![],
            keywords: vec![],
            fail_fast: false,
            min_hook_interval_secs: 0,
            min_webhook_interval_secs: 0,
            hook_timeout_secs: 10,
            webhook_timeout_secs: 10,
        }
    }

    fn default_test_event() -> WatchMessageEvent {
        WatchMessageEvent {
            event_type: "test",
            received_at: String::new(),
            method: "ax".to_string(),
            chat_id: 0,
            chat_name: String::new(),
            log_id: 0,
            author_id: 0,
            author_nickname: String::new(),
            message_type: 1,
            message: String::new(),
            attachment: String::new(),
            unread: 0,
        }
    }

    #[test]
    fn chat_names_filter_matches_exact_name() {
        let mut config = default_test_hook_config();
        config.chat_names = vec!["정훈".to_string()];
        let mut event = default_test_event();
        event.chat_name = "정훈".to_string();
        assert!(watch_hook_matches(&config, &event));
        event.chat_name = "누군가".to_string();
        assert!(!watch_hook_matches(&config, &event));
    }

    #[test]
    fn empty_chat_names_filter_passes_everything() {
        let config = default_test_hook_config(); // chat_names empty
        let mut event = default_test_event();
        event.chat_name = "아무개".to_string();
        assert!(watch_hook_matches(&config, &event));
    }

    #[test]
    fn webhook_client_does_not_follow_redirects() {
        let redirect_target = TcpListener::bind("127.0.0.1:0").unwrap();
        redirect_target.set_nonblocking(true).unwrap();
        let target_url = format!("http://{}/leak", redirect_target.local_addr().unwrap());

        let redirect_server = TcpListener::bind("127.0.0.1:0").unwrap();
        let redirect_url = format!("http://{}/hook", redirect_server.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = redirect_server.accept().unwrap();
            let mut request = [0u8; 4096];
            let _ = stream.read(&mut request).unwrap();
            write!(
                stream,
                "HTTP/1.1 302 Found\r\nLocation: {target_url}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
        });

        let response = build_webhook_client(1)
            .unwrap()
            .post(redirect_url)
            .body("sensitive payload")
            .send()
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FOUND);
        server.join().unwrap();

        thread::sleep(Duration::from_millis(50));
        let error = redirect_target.accept().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::WouldBlock);
    }
}

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;

use crate::config::SendConfig;

pub static NO_COLOR: AtomicBool = AtomicBool::new(false);
pub static QUARANTINE_OUTPUT: AtomicBool = AtomicBool::new(false);

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Appended under every outgoing message unless `--no-prefix`,
/// `[send] signature = ""` or a `[send] no_signature_chats` entry;
/// `[send] signature` replaces the text.
pub const DEFAULT_SIGNATURE: &str = "⌞ₛₑₙₜ ᵥᵢₐ ₒₚₑₙₖₐₖₐₒ";

pub fn color_enabled() -> bool {
    !NO_COLOR.load(Ordering::Relaxed)
}

pub fn quarantine_enabled() -> bool {
    QUARANTINE_OUTPUT.load(Ordering::Relaxed)
}

/// Only the Accessibility code prints debug output, so it is macOS-only too.
#[cfg(target_os = "macos")]
pub fn debug_enabled() -> bool {
    std::env::var("OPENKAKAO_CLI_DEBUG").is_ok() || std::env::var("OPENKAKAO_RS_DEBUG").is_ok()
}

/// Invisible marker at the end of every message openkakao sends (zero-width
/// space, invisible separator, zero-width space): KakaoTalk keeps it in the
/// bubble and in its export, so tool-sent messages stay recognisable (and
/// out of `style` samples) when no signature is shown. `[send] watermark =
/// false` drops it.
pub const WATERMARK: &str = "\u{200B}\u{2063}\u{200B}";

pub fn format_outgoing_message(message: &str, signature: Option<&str>, watermark: bool) -> String {
    let mut text = match signature.map(str::trim) {
        Some(signature) if !signature.is_empty() => format!("{message}\n\n{signature}"),
        _ => message.to_string(),
    };
    if watermark && !text.ends_with(WATERMARK) {
        text.push_str(WATERMARK);
    }
    text
}

/// A message as it goes out, and why it is (not) signed.
pub struct Outgoing {
    pub text: String,
    pub signature: bool,
    pub watermark: bool,
    /// `no_prefix_flag`, `no_signature_chats`, `global_signature_off`
    /// (`[send] signature = ""` or `default_prefix = false`) or `default`.
    pub reason: &'static str,
}

impl Outgoing {
    /// The one place that decides signature and watermark. `chat` is the
    /// target's display name.
    pub fn new(message: &str, send: &SendConfig, no_prefix: bool, chat: &str) -> Self {
        let listed = crate::ax_send::is_allowlisted(&send.no_signature_chats, chat);
        let signature = (!no_prefix && !listed && send.default_prefix != Some(false))
            .then(|| send.signature.as_deref().unwrap_or(DEFAULT_SIGNATURE))
            .filter(|signature| !signature.trim().is_empty());
        let watermark = !no_prefix && send.watermark != Some(false);
        Self {
            text: format_outgoing_message(message, signature, watermark),
            signature: signature.is_some(),
            watermark,
            reason: match (no_prefix, listed, signature) {
                (true, ..) => "no_prefix_flag",
                (_, true, _) => "no_signature_chats",
                (.., None) => "global_signature_off",
                _ => "default",
            },
        }
    }

    /// The `--dry-run` line on stderr.
    pub fn print_preview(&self) {
        let yes_no = |on| if on { "yes" } else { "no" };
        eprintln!(
            "[dry-run] signature: {}, watermark: {} ({})",
            yes_no(self.signature),
            yes_no(self.watermark),
            self.reason
        );
    }

    /// Adds the signature decision to a `--dry-run` JSON object.
    pub fn add_to_json(&self, preview: &mut serde_json::Value) {
        preview["signature"] = self.signature.into();
        preview["watermark"] = self.watermark.into();
        preview["signature_reason"] = self.reason.into();
    }
}

pub fn message_type_label(message_type: i32) -> &'static str {
    match message_type {
        1 => "text",
        2 => "photo",
        3 => "video",
        5 => "contact",
        12 => "voice",
        14 => "emoticon",
        16 => "live",
        18 => "search",
        22 => "map",
        23 => "profile",
        26 => "file",
        27 => "multi-photo",
        71 | 72 => "poll",
        _ => "unknown",
    }
}

pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut truncated = s.chars().take(max_chars).collect::<String>();
        truncated.push_str("...");
        truncated
    }
}

/// Escape characters that can forge terminal/log output while preserving
/// ordinary Unicode text. Structured JSON and webhook payloads should keep the
/// original value; this is only for human-readable terminal rendering.
pub fn escape_terminal_text(value: &str) -> String {
    openkakao_cli::redaction::escape_terminal_text(value)
}

pub fn confirm() -> Result<bool> {
    use std::io::{self, Write};
    io::stderr().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().eq_ignore_ascii_case("y"))
}

pub fn require_permission(enabled: bool, purpose: &str, hint: &str) -> Result<()> {
    if enabled {
        return Ok(());
    }

    anyhow::bail!("{} requires explicit opt-in. {}", purpose, hint)
}

pub fn validate_outbound_message(message: &str) -> Result<()> {
    if message.trim().is_empty() {
        anyhow::bail!("refusing to send an empty or whitespace-only message");
    }
    Ok(())
}

pub fn output_json<T: serde::Serialize>(data: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(data)?);
    Ok(())
}

/// Emit JSON containing untrusted third-party KakaoTalk content. When
/// `--quarantine-output` is enabled, wraps the serialized output in
/// `<UNTRUSTED_KAKAOTALK_DATA>` boundaries with closing tags and Bidi controls
/// neutralized.
pub fn output_untrusted_json<T: serde::Serialize>(data: &T) -> Result<()> {
    let serialized = serde_json::to_string_pretty(data)?;
    if quarantine_enabled() {
        println!(
            "{}",
            openkakao_cli::redaction::quarantine_untrusted(&serialized)
        );
    } else {
        println!("{serialized}");
    }
    Ok(())
}

/// Emit human-readable text containing untrusted third-party KakaoTalk content.
/// When `--quarantine-output` is enabled, wraps it in `<UNTRUSTED_KAKAOTALK_DATA>`
/// boundaries with closing tags and Bidi controls neutralized.
pub fn output_untrusted_text(text: &str) {
    if quarantine_enabled() {
        println!("{}", openkakao_cli::redaction::quarantine_untrusted(text));
    } else {
        println!("{text}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_text_escapes_line_and_direction_controls() {
        assert_eq!(
            escape_terminal_text("정상\n위조\u{1b}[2J\u{202e}txt"),
            "정상\\u{a}위조\\u{1b}[2J\\u{202e}txt"
        );
    }
}

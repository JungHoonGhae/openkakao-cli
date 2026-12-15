//! Centralized redaction, PII/token masking, terminal control escaping, and
//! untrusted-output quarantine boundaries.
//!
//! All third-party KakaoTalk content (messages, chat titles, sender names,
//! drafts, search queries, unrecognized dialogs) is treated as untrusted data.

use crate::ax_tree::{member_count, preview_send_count, AxTreeNode, AxWindowSnapshot};

pub const QUARANTINE_OPEN_TAG: &str = "<UNTRUSTED_KAKAOTALK_DATA>";
pub const QUARANTINE_CLOSE_TAG: &str = "</UNTRUSTED_KAKAOTALK_DATA>";
pub const REDACTION_POLICY_ID: &str = "allowlist_ui_chrome_v1";

/// Explicit allowlist of standard KakaoTalk macOS and AppKit UI chrome labels
/// safe to preserve in structural Evidence Bundles. Everything outside this
/// allowlist is redacted fail-closed.
const ALLOWED_UI_CHROME: &[&str] = &[
    // Window / tab / navigation chrome
    "Main Window",
    "카카오톡",
    "KakaoTalk",
    "로그인",
    "Login",
    "Log In",
    "친구",
    "채팅",
    "더보기",
    "검색",
    "chatrooms",
    "friends",
    "save-panel",
    // Composer & toolbar chrome
    "전송",
    "Send",
    "메시지 입력",
    "답장 메시지 입력",
    "댓글 메시지 입력",
    "수정 메시지 입력",
    "파일전송",
    "파일전송 ⌘O",
    "이모티콘",
    "메뉴",
    "닫기",
    "취소",
    "Cancel",
    "확인",
    "OK",
    "열기",
    "Open",
    "저장",
    "다른 이름으로 저장",
    "공유",
    "프로필",
    "편집",
    "완료",
    // Context menus, sheets, and message-card chrome
    "답장",
    "댓글",
    "수정",
    "수정됨",
    "삭제",
    "모든 대화 상대에게서 삭제",
    "나에게서만 삭제",
    "리액션",
    "복사하기",
    "오려두기",
    "붙여넣기",
    "채팅방 열기",
    "채팅방 설정",
    "채팅방 나가기",
    "읽음 처리",
    "텍스트 파일로 저장",
    "파일",
    "파일 전송",
    "사진",
    "동영상",
    "업로드 중",
    "Uploading",
    "uploading",
    "사이드바",
    "목록 보기",
    "데스크탑",
    "데스크톱",
    "Desktop",
    "문서",
    "Documents",
    "다운로드",
    "Downloads",
    "뒤로",
    "앞으로",
    "메시지 수정",
    "생일인 친구",
    "즐겨찾는 친구",
    "친구 정보",
    "채팅하기",
    "채널 차단",
    "[사진]",
    "[파일]",
    "[알 수 없음]",
];

const ALLOWED_WINDOW_TITLES: &[&str] = &["카카오톡", "KakaoTalk", "로그인", "Login", "Log In"];

/// Whether `character` is a terminal control or Unicode bidirectional override
/// character that can spoof visual layout or forge terminal logs.
pub fn is_unsafe_terminal_char(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

/// Escape characters that can forge terminal/log output while preserving
/// ordinary Unicode text.
pub fn escape_terminal_text(value: &str) -> String {
    value
        .chars()
        .flat_map(|character| {
            if is_unsafe_terminal_char(character) {
                character.escape_unicode().collect::<Vec<_>>()
            } else {
                vec![character]
            }
        })
        .collect()
}

/// Whether `text` is a recognized, non-PII KakaoTalk or AppKit UI chrome label.
pub fn is_allowed_ui_chrome(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    ALLOWED_UI_CHROME.contains(&trimmed)
        || member_count(trimmed).is_some()
        || preview_send_count(trimmed).is_some()
        || (trimmed.starts_with("파일전송") && trimmed.ends_with("⌘O"))
}

/// Redact a general UI string using the fail-closed UI chrome allowlist.
/// Structural reply/comment banners (`"<name>에게 답장"` / `"<name>에게 댓글"`)
/// have the sender name stripped while keeping the structural suffix.
pub fn redact_ui_text(text: &str, kind: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if is_allowed_ui_chrome(trimmed) {
        return trimmed.to_string();
    }
    if trimmed.ends_with("에게 답장") {
        return "<REDACTED_USER>에게 답장".to_string();
    }
    if trimmed.ends_with("에게 댓글") {
        return "<REDACTED_USER>에게 댓글".to_string();
    }
    format!("<REDACTED_{kind} len={}>", text.chars().count())
}

/// Redact a window title: only fixed KakaoTalk shell/login titles are kept;
/// every chat room title is redacted.
pub fn redact_window_title(title: &str) -> String {
    let trimmed = title.trim();
    if ALLOWED_WINDOW_TITLES.contains(&trimmed) {
        trimmed.to_string()
    } else {
        format!("<REDACTED_TITLE len={}>", title.chars().count())
    }
}

fn redact_identifier(id: &str) -> String {
    let trimmed = id.trim();
    if trimmed == "Main Window"
        || (!trimmed.is_empty()
            && trimmed.len() <= 64
            && trimmed
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')))
    {
        trimmed.to_string()
    } else {
        format!("<REDACTED_ID len={}>", id.chars().count())
    }
}

/// Recursively redact an `AxTreeNode` fail-closed for local Evidence Bundles.
/// Every `AXTextArea.value` and every non-allowlisted text/title/description
/// is replaced with a length-tagged placeholder while preserving structural
/// roles, frames, states, actions, and allowlisted KakaoTalk UI chrome.
pub fn redact_tree(node: &AxTreeNode) -> AxTreeNode {
    let role = node.role.as_str();
    let title = node.title.as_deref().map(|t| {
        if role == "AXWindow" {
            redact_window_title(t)
        } else {
            redact_ui_text(t, "TITLE")
        }
    });
    let description = node
        .description
        .as_deref()
        .map(|d| redact_ui_text(d, "DESC"));
    let help = node.help.as_deref().map(|h| {
        if is_allowed_ui_chrome(h) {
            h.trim().to_string()
        } else {
            format!("<REDACTED_HELP len={}>", h.chars().count())
        }
    });
    let value = node.value.as_deref().map(|v| {
        if v.is_empty() {
            String::new()
        } else if role == "AXTextArea" || role == "AXTextField" {
            format!("<REDACTED_VALUE len={}>", v.chars().count())
        } else {
            redact_ui_text(v, "TEXT")
        }
    });
    let identifier = node.identifier.as_deref().map(redact_identifier);

    AxTreeNode {
        id: node.id,
        role: node.role.clone(),
        subrole: node.subrole.clone(),
        identifier,
        title,
        description,
        value,
        help,
        enabled: node.enabled,
        value_settable: node.value_settable,
        actions: node.actions.clone(),
        frame: node.frame,
        default_button_id: node.default_button_id,
        cancel_button_id: node.cancel_button_id,
        children: node.children.iter().map(redact_tree).collect(),
    }
}

/// Redact a top-level window snapshot fail-closed.
pub fn redact_window(window: &AxWindowSnapshot) -> AxWindowSnapshot {
    AxWindowSnapshot {
        title: window.title.as_deref().map(redact_window_title),
        identifier: window.identifier.as_deref().map(redact_identifier),
        subrole: window.subrole.clone(),
        minimized: window.minimized,
        on_active_space: window.on_active_space,
        root: redact_tree(&window.root),
    }
}

fn is_redaction_separator(c: char) -> bool {
    c.is_whitespace() || is_unsafe_terminal_char(c) || matches!(c, '{' | '}' | '\\' | '<' | '>')
}

/// Length in bytes of an ANSI CSI sequence (`ESC [` ... final byte) at the
/// start of `s`, if present.
fn ansi_csi_prefix_len(s: &str) -> usize {
    let bytes = s.as_bytes();
    if bytes.len() < 3 || bytes[0] != 0x1b || bytes[1] != b'[' {
        return 0;
    }
    let mut idx = 2;
    while idx < bytes.len() && (0x20..=0x3f).contains(&bytes[idx]) {
        idx += 1;
    }
    if idx < bytes.len() && (0x40..=0x7e).contains(&bytes[idx]) {
        idx + 1
    } else {
        0
    }
}

/// Mask common PII and secret token patterns (emails, phone numbers, long
/// opaque bearer/hex tokens) in free-form diagnostic or dialog text.
pub fn redact_pii_and_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while !rest.is_empty() {
        let csi_len = ansi_csi_prefix_len(rest);
        if csi_len > 0 {
            out.push_str(&rest[..csi_len]);
            rest = &rest[csi_len..];
            continue;
        }
        let sep_len = rest
            .char_indices()
            .take_while(|(_, c)| is_redaction_separator(*c))
            .last()
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(0);
        if sep_len > 0 {
            out.push_str(&rest[..sep_len]);
            rest = &rest[sep_len..];
            continue;
        }
        let tok_len = rest
            .char_indices()
            .take_while(|(_, c)| !is_redaction_separator(*c))
            .last()
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(rest.len());
        let token = &rest[..tok_len];
        out.push_str(&mask_word(token));
        rest = &rest[tok_len..];
    }
    out
}

fn mask_word(word: &str) -> String {
    let trim_chars: &[char] = &[',', '.', ';', ':', ')', '(', ']', '[', '"', '\'', '!', '?'];
    let trimmed = word.trim_matches(trim_chars);
    if trimmed.is_empty() {
        return word.to_string();
    }
    let replacement = if looks_like_email(trimmed) {
        Some("<REDACTED_EMAIL>")
    } else if looks_like_phone(trimmed) {
        Some("<REDACTED_PHONE>")
    } else if looks_like_secret_token(trimmed) {
        Some("<REDACTED_TOKEN>")
    } else {
        None
    };
    match replacement {
        Some(mask) => word.replacen(trimmed, mask, 1),
        None => word.to_string(),
    }
}

fn looks_like_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !s.contains('/')
}

fn looks_like_phone(s: &str) -> bool {
    let digits = s.bytes().filter(u8::is_ascii_digit).count();
    if !(9..=15).contains(&digits) {
        return false;
    }
    let allowed_chars = s
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'(' | b')' | b'.'));
    let has_separator_or_prefix =
        s.starts_with('+') || s.contains('-') || s.starts_with("010") || s.starts_with("02");
    allowed_chars && has_separator_or_prefix
}

fn looks_like_secret_token(s: &str) -> bool {
    // Strip common `key=value` prefix when checking embedded tokens.
    let candidate = s.rsplit_once('=').map_or(s, |(_, v)| v);
    if candidate.len() < 24 {
        return false;
    }
    let is_token_charset = candidate
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'+' | b'/'));
    let has_digit = candidate.bytes().any(|b| b.is_ascii_digit());
    let has_alpha = candidate.bytes().any(|b| b.is_ascii_alphabetic());
    // Avoid masking file paths with multiple slashes.
    let slash_count = candidate.bytes().filter(|&b| b == b'/').count();
    is_token_charset && has_digit && has_alpha && slash_count <= 1
}

/// Sanitize unrecognized dialog text for error reporting: mask PII/tokens,
/// escape control/Bidi chars, and bound length.
pub fn sanitize_dialog_text(raw: &str, max_chars: usize) -> String {
    let masked = redact_pii_and_tokens(raw);
    let escaped = escape_terminal_text(&masked);
    if escaped.chars().count() <= max_chars {
        escaped
    } else {
        let mut truncated: String = escaped.chars().take(max_chars).collect();
        truncated.push_str("...");
        truncated
    }
}

/// Redacted diagnostic detail for a non-empty chat-list search query in `doctor`.
pub fn format_redacted_search_filter(term: &str) -> String {
    format!(
        "filtered (query_len={}); only matching rows are listed",
        term.chars().count()
    )
}

/// Redacted diagnostic detail for an unsent draft in `doctor`.
pub fn format_redacted_draft_warning(draft: &str) -> String {
    format!(
        "holds a {}-character draft (redacted); sends refuse to touch it unless --discard-draft",
        draft.chars().count()
    )
}

/// Wrap untrusted third-party KakaoTalk output in `<UNTRUSTED_KAKAOTALK_DATA>`
/// boundaries, neutralizing any embedded boundary tags (case-insensitive),
/// Bidi override characters, and ESC sequences so untrusted chat content
/// cannot break out of the quarantine envelope.
pub fn quarantine_untrusted(payload: &str) -> String {
    let mut cleaned = String::with_capacity(payload.len());
    for ch in payload.chars() {
        if ch == '\x1b'
            || matches!(
                ch,
                '\u{061c}'
                    | '\u{200e}'
                    | '\u{200f}'
                    | '\u{202a}'..='\u{202e}'
                    | '\u{2066}'..='\u{2069}'
            )
        {
            for escaped in ch.escape_unicode() {
                cleaned.push(escaped);
            }
        } else {
            cleaned.push(ch);
        }
    }
    let neutralized = replace_case_insensitive(
        &replace_case_insensitive(
            &cleaned,
            QUARANTINE_CLOSE_TAG,
            "&lt;/UNTRUSTED_KAKAOTALK_DATA&gt;",
        ),
        QUARANTINE_OPEN_TAG,
        "&lt;UNTRUSTED_KAKAOTALK_DATA&gt;",
    );
    format!("{QUARANTINE_OPEN_TAG}\n{neutralized}\n{QUARANTINE_CLOSE_TAG}")
}

fn replace_case_insensitive(haystack: &str, needle: &str, replacement: &str) -> String {
    let needle_lower = needle.to_ascii_lowercase();
    let needle_len = needle.len();
    if needle_len == 0 || haystack.len() < needle_len {
        return haystack.to_string();
    }
    let mut result = String::with_capacity(haystack.len());
    let mut i = 0;
    while i < haystack.len() {
        if i + needle_len <= haystack.len()
            && haystack.is_char_boundary(i + needle_len)
            && haystack[i..i + needle_len].to_ascii_lowercase() == needle_lower
        {
            result.push_str(replacement);
            i += needle_len;
        } else {
            let ch = haystack[i..].chars().next().unwrap();
            result.push(ch);
            i += ch.len_utf8();
        }
    }
    result
}

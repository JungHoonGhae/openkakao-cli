//! Pure, cross-platform Accessibility (AX) tree intermediate representation and
//! selector/classification logic.
//!
//! This module contains zero macOS FFI dependencies so that all KakaoTalk UI
//! parsing, window/dialog/sheet classification, composer inspection, and
//! delivery/drift verification run identically on Linux and macOS CI against
//! synthetic JSON fixtures.

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::error::{coded, ErrorCode};

pub const MAIN_WINDOW_IDENTIFIER: &str = "Main Window";
pub const SEND_BUTTON_TITLE: &str = "전송";
pub const PHOTO_BUBBLE_PLACEHOLDER: &str = "[사진]";
pub const FILE_BUBBLE_PLACEHOLDER: &str = "[파일]";
pub const UNKNOWN_BUBBLE_PLACEHOLDER: &str = "[알 수 없음]";
pub const WATERMARK: &str = "\u{200B}\u{2063}\u{200B}";
pub const CANCEL_TITLES: &[&str] = &["취소", "Cancel"];
pub const OPEN_TITLES: &[&str] = &["열기", "Open"];
pub const FOLDED_BUBBLE_MIN_UTF16: usize = 400;
pub const RESTING_CURSOR_IDLE_SECS: u64 = 2;

/// Bounding rectangle of an AX element in global display coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct AxFrame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl AxFrame {
    pub fn center_x(&self) -> f64 {
        self.x + self.width / 2.0
    }

    pub fn center(&self) -> Option<(f64, f64)> {
        let finite = [self.x, self.y, self.width, self.height]
            .iter()
            .all(|v| v.is_finite());
        (finite && self.width >= 1.0 && self.height >= 1.0)
            .then(|| (self.x + self.width / 2.0, self.y + self.height / 2.0))
    }
}

/// Pure, serializable snapshot of an Accessibility UI element and its subtree.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AxTreeNode {
    #[serde(default)]
    pub id: u64,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subrole: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Whether `AXValue` is settable (distinguishes editable composer from
    /// read-only preview text areas without live IPC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_settable: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<AxFrame>,
    /// Optional sheet-level `AXDefaultButton` node id (set on `AXSheet`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_button_id: Option<u64>,
    /// Optional sheet-level `AXCancelButton` node id (set on `AXSheet`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_button_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<AxTreeNode>,
}

impl AxTreeNode {
    /// First descendant (pre-order, self included) with the given role.
    pub fn find_first(&self, target_role: &str) -> Option<&AxTreeNode> {
        if self.role == target_role {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find_first(target_role) {
                return Some(found);
            }
        }
        None
    }

    /// All descendants (pre-order, self included) with the given role.
    pub fn find_all<'a>(&'a self, target_role: &str, out: &mut Vec<&'a AxTreeNode>) {
        if self.role == target_role {
            out.push(self);
        }
        for child in &self.children {
            child.find_all(target_role, out);
        }
    }

    /// Lookup a node in this subtree by its assigned snapshot `id`.
    pub fn find_by_id(&self, target_id: u64) -> Option<&AxTreeNode> {
        if self.id == target_id {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find_by_id(target_id) {
                return Some(found);
            }
        }
        None
    }

    pub fn any(&self, matches: &dyn Fn(&AxTreeNode) -> bool) -> bool {
        matches(self) || self.children.iter().any(|child| child.any(matches))
    }

    pub fn count(&self) -> usize {
        1 + self.children.iter().map(AxTreeNode::count).sum::<usize>()
    }

    pub fn center_x(&self) -> Option<f64> {
        self.frame.map(|frame| frame.center_x())
    }

    pub fn static_texts(&self) -> Vec<String> {
        let mut texts = Vec::new();
        self.find_all("AXStaticText", &mut texts);
        texts.into_iter().filter_map(|t| t.value.clone()).collect()
    }
}

fn default_true() -> bool {
    true
}

/// Top-level window metadata + optional captured subtree snapshot.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AxWindowSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subrole: Option<String>,
    #[serde(default)]
    pub minimized: bool,
    #[serde(default = "default_true")]
    pub on_active_space: bool,
    pub root: AxTreeNode,
}

/// What the composer is doing, from its `AXDescription` (KakaoTalk 26.9+:
/// `메시지 입력`, `답장 메시지 입력`, `댓글 메시지 입력`, `수정 메시지 입력`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComposerMode {
    Normal,
    Reply,
    Edit,
    Unknown,
}

/// What `local-delete` removes, named as KakaoTalk names the bubble-menu item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeleteScope {
    Everyone,
    Me,
}

impl DeleteScope {
    pub fn menu_item(self) -> &'static str {
        match self {
            Self::Everyone => "모든 대화 상대에게서 삭제",
            Self::Me => "나에게서만 삭제",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Everyone => "everyone",
            Self::Me => "me",
        }
    }
}

/// One button of a sheet, as seen when classifying alerts and attachment previews.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetButton {
    pub title: Option<String>,
    pub enabled: bool,
    pub is_default: bool,
    pub is_cancel: bool,
}

/// Result of classifying an `AXSheet` attached to a chat window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatSheetDecision {
    /// Lone enabled 확인/OK alert that may be dismissed safely.
    AckOnly { ok_button_id: u64, text: String },
    /// Interactive question or unrecognized sheet; must fail with `ChatDialogOpen`.
    BlockingDialog { text: String },
}

/// Resolved element IDs and state inside an open chat window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatWindowMatch {
    pub input_field_id: u64,
    pub message_table_id: u64,
    pub send_button_id: Option<u64>,
    pub composer_value: Option<String>,
    pub composer_mode: ComposerMode,
    pub send_button_enabled: Option<bool>,
}

/// Pure parsed message bubble from an AX row.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxMessageData {
    pub time: Option<String>,
    pub sender: Option<String>,
    pub text: String,
    pub outgoing: bool,
}

/// Pure parsed chat-list row from the main window's `AXTable`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatListRowData {
    pub name: String,
    pub unread: i32,
    pub members: Option<u32>,
    pub preview: String,
    pub timestamp: String,
    /// The badge's place holds something that is neither a count nor a known
    /// label, so `unread` may be wrong.
    pub unread_unparsed: bool,
}

/// Lightweight observation of a rendered message row for delivery verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryRow {
    pub text: String,
    pub outgoing: bool,
}

/// Result of probing one selector contract against a captured `AxTreeNode`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectorProbe {
    pub selector: String,
    pub matched: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub fn is_login_window_title(title: &str) -> bool {
    matches!(title.trim(), "로그인" | "Login" | "Log In")
}

/// Locate KakaoTalk's main chat-list window among captured window snapshots.
pub fn find_main_window(windows: &[AxWindowSnapshot]) -> Result<usize> {
    let is_main = |w: &AxWindowSnapshot| {
        w.identifier.as_deref() == Some(MAIN_WINDOW_IDENTIFIER)
            || w.root.identifier.as_deref() == Some(MAIN_WINDOW_IDENTIFIER)
    };
    let signed_out = || {
        coded(
            ErrorCode::KakaotalkSignedOut,
            "KakaoTalk is signed out (its only window is the 로그인 sign-in window)",
        )
    };

    let Some((index, window)) = windows.iter().enumerate().find(|(_, w)| is_main(w)) else {
        if windows
            .iter()
            .any(|w| w.title.as_deref().is_some_and(is_login_window_title))
        {
            return Err(signed_out());
        }
        return Err(coded(
            ErrorCode::MainWindowNotVisible,
            "could not find KakaoTalk's main chat-list window (closed, or on another Space where no Accessibility client has seen it yet)",
        ));
    };

    if window.title.as_deref().is_some_and(is_login_window_title) {
        return Err(signed_out());
    }
    if window.minimized {
        return Err(coded(
            ErrorCode::MainWindowMinimized,
            "KakaoTalk's main chat-list window is minimized",
        ));
    }
    Ok(index)
}

/// Pick exactly one open chat window whose title equals `target` verbatim.
/// Never falls back to substring matching; duplicate exact titles fail with `ChatAmbiguous`.
pub fn pick_chat_window(windows: &[AxWindowSnapshot], target: &str) -> Result<usize> {
    let matches: Vec<usize> = windows
        .iter()
        .enumerate()
        .filter(|(_, w)| w.title.as_deref() == Some(target))
        .map(|(i, _)| i)
        .collect();
    match matches.as_slice() {
        [idx] => Ok(*idx),
        [] => Err(coded(
            ErrorCode::ChatWindowNotOpen,
            format!("no open chat window titled exactly '{target}'"),
        )),
        many => Err(coded(
            ErrorCode::ChatAmbiguous,
            format!(
                "chat name '{target}' matches {} open windows exactly — ambiguous, refusing to guess",
                many.len()
            ),
        )),
    }
}

/// Locate the editable composer `AXTextArea` outside the message `AXTable`.
/// A read-only text area (e.g. KakaoTalk 26.8's scrolled-up preview strip)
/// is rejected via `value_settable == Some(false)`.
pub fn find_input_field(root: &AxTreeNode) -> Option<&AxTreeNode> {
    let mut scroll_areas = Vec::new();
    root.find_all("AXScrollArea", &mut scroll_areas);
    scroll_areas
        .into_iter()
        .filter(|area| area.find_first("AXTable").is_none())
        .filter_map(|area| area.find_first("AXTextArea"))
        .find(|field| field.value_settable == Some(true))
}

/// Inspect a shallow chat window snapshot for composer, message table, and
/// unique `전송` button. Refuses ambiguous duplicate `전송` buttons.
pub fn inspect_chat_window(root: &AxTreeNode) -> Result<Option<ChatWindowMatch>> {
    let Some(input_field) = find_input_field(root) else {
        return Ok(None);
    };
    let Some(message_table) = root.find_first("AXTable") else {
        return Ok(None);
    };
    let mut buttons = Vec::new();
    root.find_all("AXButton", &mut buttons);
    let send_buttons: Vec<&AxTreeNode> = buttons
        .into_iter()
        .filter(|button| button.title.as_deref() == Some(SEND_BUTTON_TITLE))
        .collect();
    let (send_button_id, send_button_enabled) = match send_buttons.as_slice() {
        [] => (None, None),
        [button] => (Some(button.id), button.enabled),
        _ => anyhow::bail!(
            "the chat window exposes {} '{SEND_BUTTON_TITLE}' buttons; refusing to guess",
            send_buttons.len()
        ),
    };
    Ok(Some(ChatWindowMatch {
        input_field_id: input_field.id,
        message_table_id: message_table.id,
        send_button_id,
        composer_value: input_field.value.clone(),
        composer_mode: composer_mode(input_field.description.as_deref()),
        send_button_enabled,
    }))
}

/// Verify the chat window composer is empty before inserting text, unless
/// `discard_draft` is true. Returns `Err(ComposerBusy)` when a draft or
/// pending reply/edit banner is present.
pub fn check_composer_ready(root: &AxTreeNode, discard_draft: bool) -> Result<Option<String>> {
    let Some(matched) = inspect_chat_window(root)? else {
        anyhow::bail!("could not inspect chat window composer");
    };
    if matches!(
        matched.composer_mode,
        ComposerMode::Reply | ComposerMode::Edit
    ) {
        return Err(coded(
            ErrorCode::ComposerBusy,
            "the chat window composer is in a pending reply/edit mode; refusing to send",
        ));
    }
    let Some(existing) = matched.composer_value else {
        anyhow::bail!(
            "could not read the exact target's composer before commit; refusing to type blindly"
        );
    };
    if existing.is_empty() {
        Ok(None)
    } else if discard_draft {
        Ok(Some(existing))
    } else {
        Err(coded(
            ErrorCode::ComposerBusy,
            format!(
                "the exact target's composer already holds a {}-character draft; refusing to overwrite or append to it (--discard-draft clears it first and prints it)",
                existing.chars().count()
            ),
        ))
    }
}

/// Find the unique `AXButton` whose help or description ends with `shortcut`
/// (e.g. `"⌘O"` for file transfer). Refuses ambiguity.
pub fn button_with_shortcut(root: &AxTreeNode, shortcut: &str) -> Result<Option<u64>> {
    let mut buttons = Vec::new();
    root.find_all("AXButton", &mut buttons);
    let matches: Vec<&AxTreeNode> = buttons
        .into_iter()
        .filter(|button| {
            [&button.help, &button.description]
                .into_iter()
                .flatten()
                .any(|label| label.ends_with(shortcut))
        })
        .collect();
    match matches.as_slice() {
        [] => Ok(None),
        [button] => Ok(Some(button.id)),
        _ => anyhow::bail!("multiple KakaoTalk buttons advertise shortcut {shortcut}"),
    }
}

/// Non-empty search text currently entered in the main window's `AXTextField`.
pub fn search_field_term(main_root: &AxTreeNode) -> Option<String> {
    let mut fields = Vec::new();
    main_root.find_all("AXTextField", &mut fields);
    fields
        .into_iter()
        .filter_map(|field| field.value.clone())
        .find(|value| !value.trim().is_empty())
}

pub fn is_cancel_title(title: Option<&str>) -> bool {
    title.is_some_and(|title| CANCEL_TITLES.contains(&title.trim()))
}

/// Extract all `AXButton` descriptors under a sheet node, using the sheet's
/// `default_button_id` / `cancel_button_id` plus localized Cancel titles.
pub fn sheet_buttons(sheet: &AxTreeNode) -> Vec<(u64, SheetButton)> {
    let mut buttons = Vec::new();
    sheet.find_all("AXButton", &mut buttons);
    buttons
        .into_iter()
        .map(|button| {
            let facts = SheetButton {
                title: button.title.clone(),
                enabled: button.enabled == Some(true),
                is_default: sheet.default_button_id == Some(button.id),
                is_cancel: sheet.cancel_button_id == Some(button.id)
                    || is_cancel_title(button.title.as_deref()),
            };
            (button.id, facts)
        })
        .collect()
}

/// Join non-empty static text values inside a sheet for diagnostics.
pub fn sheet_text(sheet: &AxTreeNode) -> String {
    let mut texts = Vec::new();
    sheet.find_all("AXStaticText", &mut texts);
    texts
        .iter()
        .filter_map(|text| text.value.as_deref().map(str::trim))
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Whether a sheet over a chat window only acknowledges something: exactly
/// one enabled button titled 확인/OK and nothing to choose.
pub fn is_acknowledgement_only(buttons: &[SheetButton]) -> bool {
    matches!(buttons, [only] if only.enabled
        && matches!(only.title.as_deref().map(str::trim), Some("확인" | "OK")))
}

/// Classify an `AXSheet` attached to a chat window.
pub fn classify_chat_sheet(sheet: &AxTreeNode) -> ChatSheetDecision {
    let text = sheet_text(sheet);
    let buttons = sheet_buttons(sheet);
    let facts: Vec<SheetButton> = buttons.iter().map(|(_, f)| f.clone()).collect();
    if is_acknowledgement_only(&facts) {
        ChatSheetDecision::AckOnly {
            ok_button_id: buttons[0].0,
            text,
        }
    } else {
        ChatSheetDecision::BlockingDialog { text }
    }
}

/// Inspect a chat window's direct child `AXSheet` (if any). Returns:
/// - `Ok(None)` when no sheet is open,
/// - `Ok(Some((ok_button_id, text)))` for a lone 확인/OK alert,
/// - `Err(ErrorCode::ChatDialogOpen)` for any interactive/unknown dialog.
pub fn validate_chat_window_sheets(window_root: &AxTreeNode) -> Result<Option<(u64, String)>> {
    let Some(sheet) = window_root
        .children
        .iter()
        .find(|child| child.role == "AXSheet")
    else {
        return Ok(None);
    };
    match classify_chat_sheet(sheet) {
        ChatSheetDecision::AckOnly { ok_button_id, text } => Ok(Some((ok_button_id, text))),
        ChatSheetDecision::BlockingDialog { text } => Err(coded(
            ErrorCode::ChatDialogOpen,
            format!("KakaoTalk shows a dialog in this chat window ({text:?}); nothing was sent"),
        )),
    }
}

pub fn preview_send_count(title: &str) -> Option<u32> {
    let title = title.trim();
    if let Some(count) = title.strip_suffix("개 전송") {
        return count.trim().parse().ok();
    }
    let rest = title.strip_prefix("Send ")?;
    let count = rest
        .strip_suffix(" files")
        .or_else(|| rest.strip_suffix(" file"))?;
    count.trim().parse().ok()
}

pub fn pick_preview_send_button(buttons: &[SheetButton]) -> Option<usize> {
    let title = |button: &SheetButton| button.title.as_deref().unwrap_or("").trim().to_string();
    let is_open_panel = buttons
        .iter()
        .any(|button| OPEN_TITLES.contains(&title(button).as_str()));
    if is_open_panel
        || !buttons
            .iter()
            .any(|button| button.enabled && button.is_cancel)
    {
        return None;
    }
    let candidates: Vec<usize> = buttons
        .iter()
        .enumerate()
        .filter(|(_, button)| button.enabled && !button.is_cancel)
        .map(|(index, _)| index)
        .collect();
    let unique = |matches: &dyn Fn(&SheetButton) -> bool| {
        let mut found = candidates
            .iter()
            .copied()
            .filter(|&index| matches(&buttons[index]));
        match (found.next(), found.next()) {
            (Some(index), None) => Some(index),
            _ => None,
        }
    };
    let counted: Vec<(usize, u32)> = candidates
        .iter()
        .filter_map(|&index| {
            preview_send_count(&title(&buttons[index])).map(|count| (index, count))
        })
        .collect();
    match counted.as_slice() {
        [(index, 1)] => return Some(*index),
        [] => {}
        _ => return None,
    }
    let send_like = |button: &SheetButton| {
        let title = title(button);
        title.starts_with("Send") || title.contains("전송") || title.contains("보내")
    };
    unique(&|button| button.is_default && send_like(button)).or_else(|| unique(&send_like))
}

pub fn pick_delete_confirm(
    texts: &[String],
    buttons: &[SheetButton],
    scope: DeleteScope,
) -> Option<usize> {
    if !texts.iter().any(|text| text.trim() == scope.menu_item()) {
        return None;
    }
    let deletes: Vec<usize> = buttons
        .iter()
        .enumerate()
        .filter(|(_, button)| {
            button.enabled && button.title.as_deref().map(str::trim) == Some("삭제")
        })
        .map(|(index, _)| index)
        .collect();
    match deletes.as_slice() {
        [index] => Some(*index),
        _ => None,
    }
}

/// Select the requested delete scope from a bubble context menu's item titles.
/// Returns `Err(ErrorCode::DeleteUnavailable)` when KakaoTalk does not offer it.
pub fn select_delete_menu_item(menu_items: &[String], scope: DeleteScope) -> Result<usize> {
    let wanted = scope.menu_item();
    menu_items
        .iter()
        .position(|item| item.trim() == wanted)
        .ok_or_else(|| {
            coded(
                ErrorCode::DeleteUnavailable,
                format!("bubble context menu does not offer '{wanted}'"),
            )
        })
}

/// Check whether a pre-existing KakaoTalk menu or an active cursor over our
/// menu blocks pressing a menu item (`ErrorCode::UserActive`).
pub fn check_menu_interference(
    preexisting_menu_windows: usize,
    cursor_over_menu: bool,
    idle_secs: Option<u64>,
) -> Result<()> {
    if preexisting_menu_windows > 0 {
        return Err(coded(
            ErrorCode::UserActive,
            format!(
                "{preexisting_menu_windows} KakaoTalk menu window(s) were already open; refusing to act"
            ),
        ));
    }
    let cursor_in_hand = idle_secs.is_none_or(|secs| secs < RESTING_CURSOR_IDLE_SECS);
    if cursor_over_menu && cursor_in_hand {
        return Err(coded(
            ErrorCode::UserActive,
            "the mouse cursor is over the menu while keyboard/mouse input is active; refusing to press",
        ));
    }
    Ok(())
}

pub fn composer_mode(description: Option<&str>) -> ComposerMode {
    match description.map(str::trim) {
        Some(description)
            if description.ends_with("답장 메시지 입력")
                || description.ends_with("댓글 메시지 입력") =>
        {
            ComposerMode::Reply
        }
        Some(description) if description.ends_with("수정 메시지 입력") => ComposerMode::Edit,
        Some("메시지 입력") => ComposerMode::Normal,
        _ => ComposerMode::Unknown,
    }
}

pub fn mode_banner(text: &str) -> ComposerMode {
    let text = text.trim();
    if text.ends_with("에게 답장") || text.ends_with("에게 댓글") {
        ComposerMode::Reply
    } else if text == "메시지 수정" {
        ComposerMode::Edit
    } else {
        ComposerMode::Unknown
    }
}

pub fn is_uploading_label(value: &str) -> bool {
    let value = value.trim().trim_end_matches(['…', '.']).trim();
    matches!(value, "업로드 중" | "Uploading" | "uploading")
}

pub fn is_clock_label(value: &str) -> bool {
    clock_of(value).is_some()
}

pub fn clock_of(value: &str) -> Option<&str> {
    let value = value.trim();
    let (unread, clock) = value.rsplit_once('\n').unwrap_or(("", value));
    let unread = unread.trim();
    (unread.bytes().all(|byte| byte.is_ascii_digit()) && is_bare_clock(clock)).then(|| clock.trim())
}

fn is_bare_clock(value: &str) -> bool {
    let mut rest = value.trim();
    for marker in ["오전", "오후", "AM", "PM", "am", "pm"] {
        rest = rest
            .strip_prefix(marker)
            .or_else(|| rest.strip_suffix(marker))
            .map(str::trim)
            .unwrap_or(rest);
    }
    let Some((hours, minutes)) = rest.split_once(':') else {
        return false;
    };
    let digits = |text: &str, max: usize| {
        !text.is_empty() && text.len() <= max && text.bytes().all(|byte| byte.is_ascii_digit())
    };
    digits(hours, 2) && minutes.len() == 2 && digits(minutes, 2)
}

/// Strip KakaoTalk 26.10's chat-kind prefix (`나와의 채팅, `, `오픈채팅, `)
/// from a chat-list row label while leaving normal names untouched.
pub fn chat_name_in_list(label: &str) -> &str {
    ["나와의 채팅, ", "오픈채팅, "]
        .iter()
        .find_map(|kind| label.strip_prefix(kind))
        .unwrap_or(label)
}

/// A whole count: "5", and (assumed, not seen) "1,234" and a capped "999+".
fn count_of(value: &str) -> Option<i32> {
    let digits = value.trim();
    let digits = digits.strip_suffix('+').unwrap_or(digits).replace(',', "");
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

/// KakaoTalk 26.11's unread badge label, "안읽음 5", without the alerts it
/// appends ("안읽음 5, 멘션 알림"). A comma right before a digit belongs to the
/// count ("1,234"); any other comma ends it.
fn unread_label(value: &str) -> Option<i32> {
    let label = value.trim().strip_prefix("안읽음")?;
    let end = label
        .match_indices(',')
        .map(|(at, _)| at)
        .find(|at| !label[at + 1..].starts_with(|c: char| c.is_ascii_digit()))
        .unwrap_or(label.len());
    count_of(&label[..end])
}

/// KakaoTalk 26.11's member count label, "5명".
fn members_label(value: &str) -> Option<u32> {
    let count = value.trim().strip_suffix('명').and_then(count_of)?;
    u32::try_from(count).ok()
}

/// KakaoTalk 26.11's badge for news in a chat, a dot that carries no count.
const NEWS_BADGE_LABEL: &str = "새 소식 배지";

/// The time of a chat-list row without the states KakaoTalk 26.11 appends
/// ("어제, 핀 설정됨, 알림 끄기"). A part with a digit belongs to the date.
fn time_without_states(label: &str) -> &str {
    let mut time = label;
    while let Some((head, state)) = time.rsplit_once(", ") {
        if head.is_empty() || state.chars().any(|c| c.is_ascii_digit()) {
            break;
        }
        time = head;
    }
    time
}

/// Parse one chat-list `AXRow` into name, unread count, member count, time,
/// and last-message preview.
pub fn chat_row(row: &AxTreeNode) -> Option<ChatListRowData> {
    let mut static_texts = Vec::new();
    row.find_all("AXStaticText", &mut static_texts);
    let name_node = static_texts.first()?;
    let name = chat_name_in_list(name_node.value.as_deref()?).to_string();
    let below_name = |t: &AxTreeNode| Some(t.frame?.y - name_node.frame?.y);
    let mut unread = 0;
    let mut unread_unparsed = false;
    let mut members = None;
    let mut timestamp = String::new();
    for t in static_texts.iter().skip(1) {
        let Some(v) = t.value.as_deref() else {
            continue;
        };
        if let Some(n) = unread_label(v) {
            unread = n;
        } else if let Some(n) = members_label(v) {
            members = members.or(Some(n));
        } else if let Some(n) = count_of(v) {
            // Up to 26.8 both counts are bare: the member count sits on the
            // name's line, the badge about 20 px below it.
            if below_name(t).is_some_and(|dy| dy.abs() <= 4.0) {
                members = members.or(u32::try_from(n).ok());
            } else if unread == 0 {
                unread = n;
            }
        } else if below_name(t).is_some_and(|dy| dy > 12.0) {
            // The badge's place: 20 to 27 px below the name, while the time
            // is at most 6 px below it (measured on 26.11).
            unread_unparsed |= !v.trim().is_empty() && v.trim() != NEWS_BADGE_LABEL;
        } else if timestamp.is_empty() {
            timestamp = time_without_states(v).to_string();
        }
    }
    let preview = row
        .find_first("AXTextArea")
        .and_then(|t| t.value.clone())
        .unwrap_or_default();
    Some(ChatListRowData {
        name,
        unread,
        members,
        preview,
        timestamp,
        unread_unparsed,
    })
}

/// What one Accessibility read returned for a chat-list element. Attributes
/// that were not requested, or that the element lacks, stay empty.
#[derive(Debug, Clone)]
pub struct ChatListNode<E> {
    pub role: String,
    pub value: Option<String>,
    /// Top edge (`AXPosition`), which tells a badge from a member count.
    pub y: Option<f64>,
    /// `AXChildren`, or `AXRows` when that was requested.
    pub children: Vec<E>,
}

/// Why an element could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatListReadError {
    /// KakaoTalk did not answer in time: the element exists but is unread.
    NoAnswer,
    /// The element is gone or does not support the read.
    Unreadable,
}

/// Reads chat-list elements; each `read` is one Accessibility round trip.
pub trait ChatListSource {
    type Element;
    fn read(
        &mut self,
        element: &Self::Element,
        attributes: &[&str],
    ) -> std::result::Result<ChatListNode<Self::Element>, ChatListReadError>;
    /// Whether the time for the whole list is used up.
    fn out_of_time(&self) -> bool;
}

/// Every chat in the chat list's `AXTable`, top to bottom, parsed by
/// [`chat_row`]. All loaded rows are read, on screen or not: a round trip per
/// node is all Accessibility offers, so only the list is walked (no columns,
/// nothing below a text) and only what [`chat_row`] uses is requested. When
/// time runs out this is an error, never a shorter list.
///
/// With `limit`, only the first that many rows are read, and the flag says
/// whether rows were left unread below them.
pub fn read_chat_list<S: ChatListSource>(
    source: &mut S,
    table: &S::Element,
    limit: Option<usize>,
) -> Result<(Vec<ChatListRowData>, bool)> {
    let timed_out = |done: usize, total: usize| {
        coded(
            ErrorCode::ChatListTimeout,
            format!(
                "KakaoTalk answered too slowly to read its chat list ({done} of {total} rows read); refusing to return part of it"
            ),
        )
    };
    let mut rows = match source.read(table, &["AXRows"]) {
        Ok(node) => node.children,
        Err(ChatListReadError::NoAnswer) => {
            return Err(coded(
                ErrorCode::ChatListTimeout,
                "KakaoTalk did not answer when asked for its chat list's rows",
            ))
        }
        Err(ChatListReadError::Unreadable) => {
            return Err(coded(
                ErrorCode::ChatListUnavailable,
                "KakaoTalk's chat list exposes no rows",
            ))
        }
    };
    let truncated = limit.is_some_and(|limit| rows.len() > limit);
    rows.truncate(limit.unwrap_or(usize::MAX));
    let mut chats = Vec::new();
    for (done, row) in rows.iter().enumerate() {
        let node = read_row_node(source, row, &["AXChildren"], 0)
            .ok_or_else(|| timed_out(done, rows.len()))?;
        chats.extend(chat_row(&node));
    }
    Ok((chats, truncated))
}

/// `element` and what is below it, or `None` when it could not be read in time.
fn read_row_node<S: ChatListSource>(
    source: &mut S,
    element: &S::Element,
    attributes: &[&str],
    depth: usize,
) -> Option<AxTreeNode> {
    const MAX_DEPTH: usize = 128;
    if depth > MAX_DEPTH || source.out_of_time() {
        return None;
    }
    let node = match source.read(element, attributes) {
        Ok(node) => node,
        Err(ChatListReadError::NoAnswer) => return None,
        Err(ChatListReadError::Unreadable) => return Some(AxTreeNode::default()),
    };
    let mut children = Vec::new();
    if !matches!(node.role.as_str(), "AXStaticText" | "AXTextArea") {
        for child in &node.children {
            children.push(read_row_node(
                source,
                child,
                &["AXRole", "AXChildren", "AXValue", "AXPosition"],
                depth + 1,
            )?);
        }
    }
    Some(AxTreeNode {
        role: node.role,
        value: node.value,
        frame: node.y.map(|y| AxFrame {
            y,
            ..Default::default()
        }),
        children,
        ..Default::default()
    })
}

/// The warning for chat-list rows whose unread badge could not be read, by
/// count only. `None` when every badge was understood.
pub fn unparsed_unread_warning(unparsed_rows: usize) -> Option<String> {
    (unparsed_rows > 0).then(|| {
        format!(
            "Warning: could not read the unread badge of {unparsed_rows} chat-list row(s); their unread count may be wrong (KakaoTalk may have changed its chat list)"
        )
    })
}

pub fn uploading_label(row: &AxTreeNode) -> Option<&AxTreeNode> {
    let mut texts = Vec::new();
    row.find_all("AXStaticText", &mut texts);
    texts
        .into_iter()
        .find(|node| node.value.as_deref().is_some_and(is_uploading_label))
}

pub fn time_label(row: &AxTreeNode) -> Option<&AxTreeNode> {
    let mut texts = Vec::new();
    row.find_all("AXStaticText", &mut texts);
    texts
        .into_iter()
        .find(|node| node.value.as_deref().is_some_and(is_clock_label))
}

pub fn has_profile_button(row: &AxTreeNode) -> bool {
    let mut buttons = Vec::new();
    row.find_all("AXButton", &mut buttons);
    buttons
        .iter()
        .any(|button| button.description.as_deref() == Some("프로필"))
}

pub fn has_share_button(row: &AxTreeNode) -> bool {
    let mut buttons = Vec::new();
    row.find_all("AXButton", &mut buttons);
    buttons
        .iter()
        .any(|button| button.description.as_deref() == Some("공유"))
}

/// KakaoTalk 26.10's file card: an `AXGroup` described `파일` holding the
/// name, validity, size texts and `저장` / `다른 이름으로 저장` buttons.
pub fn file_card(row: &AxTreeNode) -> Option<&AxTreeNode> {
    let mut groups = Vec::new();
    row.find_all("AXGroup", &mut groups);
    groups
        .into_iter()
        .find(|group| group.description.as_deref() == Some("파일"))
}

/// A 26.10 file card offering `저장` (KakaoTalk has the whole file).
pub fn saveable_file_card(row: &AxTreeNode) -> bool {
    file_card(row).is_some_and(|card| {
        let mut buttons = Vec::new();
        card.find_all("AXButton", &mut buttons);
        buttons
            .iter()
            .any(|button| button.description.as_deref() == Some("저장"))
    })
}

/// Classify one message row into displayable text + anchor node.
pub fn message_row_text(row: &AxTreeNode) -> Option<(String, &AxTreeNode)> {
    if let Some(text_area) = row.find_first("AXTextArea") {
        if let Some(text) = &text_area.value {
            return Some((text.clone(), text_area));
        }
    }
    if let Some(image) = row.find_first("AXImage") {
        return Some((PHOTO_BUBBLE_PLACEHOLDER.to_string(), image));
    }
    let mut buttons = Vec::new();
    row.find_all("AXButton", &mut buttons);
    if let Some(button) = buttons
        .into_iter()
        .find(|button| button.description.as_deref() == Some("공유"))
    {
        return Some((FILE_BUBBLE_PLACEHOLDER.to_string(), button));
    }
    if let Some(card) = file_card(row) {
        return Some((FILE_BUBBLE_PLACEHOLDER.to_string(), card));
    }
    if let Some(progress) = uploading_label(row) {
        return Some((FILE_BUBBLE_PLACEHOLDER.to_string(), progress));
    }
    None
}

/// Determine whether a message row represents an outgoing bubble from the local
/// user, using node `id` equality instead of live `CFEqual`.
pub fn row_is_outgoing(row: &AxTreeNode, bubble: &AxTreeNode, table_center: Option<f64>) -> bool {
    if uploading_label(row).is_some() {
        return true;
    }
    let Some(table_center) = table_center else {
        return false;
    };
    let bubble_center = bubble.center_x();
    let clock_node = time_label(row);
    let clock_id = clock_node.map(|t| t.id);
    let card_center = {
        let mut nodes = Vec::new();
        for role in ["AXStaticText", "AXImage", "AXButton"] {
            row.find_all(role, &mut nodes);
        }
        let spans: Vec<(f64, f64)> = nodes
            .into_iter()
            .filter(|n| clock_id.is_none_or(|cid| cid != n.id))
            .filter(|n| !matches!(n.description.as_deref(), Some("공유" | "프로필")))
            .filter_map(|n| n.frame.map(|f| (f.x, f.x + f.width)))
            .collect();
        let left = spans.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
        let right = spans.iter().map(|s| s.1).fold(f64::NEG_INFINITY, f64::max);
        (left.is_finite() && right.is_finite()).then(|| (left + right) / 2.0)
    };
    let share_center = {
        let mut buttons = Vec::new();
        row.find_all("AXButton", &mut buttons);
        buttons
            .into_iter()
            .find(|b| b.description.as_deref() == Some("공유"))
            .and_then(AxTreeNode::center_x)
    };
    let clock_center = clock_node.and_then(AxTreeNode::center_x);
    if bubble.role != "AXTextArea" {
        if let (Some(reference), Some(card)) = (clock_center.or(share_center), card_center) {
            return reference < card;
        }
    }
    match (bubble.role.as_str(), clock_center) {
        ("AXTextArea", _) => bubble_center.is_some_and(|x| x > table_center),
        (_, Some(time_center)) => time_center < table_center,
        ("AXButton", None) => bubble_center.is_some_and(|x| x < table_center),
        (_, None) => bubble_center.is_some_and(|x| x > table_center),
    }
}

pub fn sender_label(row: &AxTreeNode) -> Option<String> {
    if !has_profile_button(row) {
        return None;
    }
    let mut texts = Vec::new();
    row.find_all("AXStaticText", &mut texts);
    texts
        .into_iter()
        .filter_map(|node| node.value.as_deref().map(str::trim))
        .find(|value| {
            !value.is_empty()
                && !is_clock_label(value)
                && *value != "수정됨"
                && !value.bytes().all(|b| b.is_ascii_digit())
        })
        .map(str::to_string)
}

fn message_in_row(
    row: &AxTreeNode,
    text: String,
    bubble: &AxTreeNode,
    outgoing: bool,
) -> AxMessageData {
    let stamp = |t: &AxTreeNode| match (t.help.as_deref(), t.value.as_deref()) {
        (Some(date), Some(label)) if is_clock_label(label) => {
            clock_of(label).map(|clock| format!("{date} {clock}"))
        }
        (None, Some(label)) if is_clock_label(label) => clock_of(label).map(str::to_string),
        _ => t.help.clone().or_else(|| t.value.clone()),
    };
    let time = time_label(row)
        .or_else(|| {
            (bubble.role == "AXTextArea")
                .then(|| row.find_first("AXStaticText"))
                .flatten()
                .filter(|t| t.help.is_some())
        })
        .and_then(stamp);
    AxMessageData {
        time,
        sender: (!outgoing).then(|| sender_label(row)).flatten(),
        text,
        outgoing,
    }
}

pub fn message_from_row(row: &AxTreeNode, table_center_x: Option<f64>) -> Option<AxMessageData> {
    let (text, bubble) = message_row_text(row)?;
    let outgoing = row_is_outgoing(row, bubble, table_center_x);
    Some(message_in_row(row, text, bubble, outgoing))
}

pub fn unknown_message(row: &AxTreeNode, table_center_x: Option<f64>) -> Option<AxMessageData> {
    let incoming = has_profile_button(row);
    if !incoming && time_label(row).is_none() {
        return None;
    }
    let outgoing = !incoming && row_is_outgoing(row, row, table_center_x);
    Some(message_in_row(
        row,
        UNKNOWN_BUBBLE_PLACEHOLDER.to_string(),
        row,
        outgoing,
    ))
}

pub fn carry_senders(messages: &mut [AxMessageData]) {
    let mut current: Option<String> = None;
    for message in messages {
        if message.outgoing {
            current = None;
        } else if message.sender.is_some() {
            current.clone_from(&message.sender);
        } else {
            message.sender.clone_from(&current);
        }
    }
}

pub fn member_count(button_title: &str) -> Option<u32> {
    button_title
        .trim()
        .strip_prefix("대화상대")?
        .trim()
        .strip_suffix('명')?
        .trim()
        .parse()
        .ok()
}

pub fn same_text(bubble: &str, text: &str) -> bool {
    fn bare(t: &str) -> &str {
        t.strip_suffix(WATERMARK).unwrap_or(t)
    }
    bare(bubble) == bare(text)
}

pub fn folded_prefix(bubble: &str) -> Option<&str> {
    bubble
        .strip_suffix('…')
        .filter(|prefix| prefix.encode_utf16().count() >= FOLDED_BUBBLE_MIN_UTF16)
}

pub fn bubble_shows(bubble: &str, sent: &str) -> bool {
    bubble == sent
        || folded_prefix(bubble)
            .is_some_and(|prefix| sent.len() > prefix.len() && sent.starts_with(prefix))
}

pub fn has_new_exact_outgoing_message(
    before: &[DeliveryRow],
    after: &[DeliveryRow],
    target: &str,
) -> bool {
    let matches_target = |row: &&DeliveryRow| row.outgoing && bubble_shows(&row.text, target);
    let before_count = before.iter().filter(matches_target).count();
    let after_count = after.iter().filter(matches_target).count();
    after_count > before_count
}

/// Verify text delivery using a cleared composer and a new outgoing exact-text
/// bubble. Fails with `ErrorCode::DeliveryUncertain` when delivery is unproven.
pub fn verify_text_delivery(
    before: &[DeliveryRow],
    after: &[DeliveryRow],
    appended_start: Option<usize>,
    target: &str,
    composer_value: Option<&str>,
) -> Result<()> {
    let verified = composer_value == Some("")
        && match appended_start {
            Some(start) => {
                after
                    .get(start..)
                    .unwrap_or_default()
                    .iter()
                    .any(|row| row.outgoing && bubble_shows(&row.text, target))
                    || has_new_exact_outgoing_message(before, after, target)
            }
            None => has_new_exact_outgoing_message(before, after, target),
        };
    if verified {
        Ok(())
    } else {
        Err(coded(
            ErrorCode::DeliveryUncertain,
            "send commit could not be verified (composer not empty or no new outgoing exact-text bubble)",
        ))
    }
}

/// Run read-only selector probes against captured main/chat window trees for
/// `EvidenceBundle.derived_results.selector_probe`.
pub fn probe_selectors(
    main_root: Option<&AxTreeNode>,
    chat_root: Option<&AxTreeNode>,
) -> Vec<SelectorProbe> {
    let mut probes = Vec::new();

    if let Some(main) = main_root {
        let has_id = main.identifier.as_deref() == Some(MAIN_WINDOW_IDENTIFIER);
        probes.push(SelectorProbe {
            selector: "main_window.identifier".into(),
            matched: has_id,
            detail: Some(if has_id {
                "Main Window identifier present".into()
            } else {
                "Main Window identifier missing".into()
            }),
        });
        let has_table = main.find_first("AXTable").is_some();
        probes.push(SelectorProbe {
            selector: "main_window.chat_list_table".into(),
            matched: has_table,
            detail: Some(if has_table {
                "AXTable present".into()
            } else {
                "AXTable absent (not on Chats tab or hierarchy drifted)".into()
            }),
        });
        let mut buttons = Vec::new();
        main.find_all("AXButton", &mut buttons);
        let has_chatrooms_tab = buttons
            .iter()
            .any(|b| b.identifier.as_deref() == Some("chatrooms"));
        probes.push(SelectorProbe {
            selector: "main_window.chatrooms_tab".into(),
            matched: has_chatrooms_tab,
            detail: None,
        });
        let has_search_btn = buttons
            .iter()
            .any(|b| b.description.as_deref() == Some("검색"));
        probes.push(SelectorProbe {
            selector: "main_window.search_button".into(),
            matched: has_search_btn,
            detail: None,
        });
    }

    if let Some(chat) = chat_root {
        let inspected = inspect_chat_window(chat);
        match inspected {
            Ok(Some(found)) => {
                probes.push(SelectorProbe {
                    selector: "chat_window.composer".into(),
                    matched: true,
                    detail: Some(format!("mode={:?}", found.composer_mode)),
                });
                probes.push(SelectorProbe {
                    selector: "chat_window.message_table".into(),
                    matched: true,
                    detail: None,
                });
                probes.push(SelectorProbe {
                    selector: "chat_window.send_button".into(),
                    matched: found.send_button_id.is_some(),
                    detail: found.send_button_enabled.map(|e| format!("enabled={e}")),
                });
            }
            Ok(None) => {
                probes.push(SelectorProbe {
                    selector: "chat_window.composer".into(),
                    matched: find_input_field(chat).is_some(),
                    detail: Some("chat window missing composer or message table".into()),
                });
                probes.push(SelectorProbe {
                    selector: "chat_window.message_table".into(),
                    matched: chat.find_first("AXTable").is_some(),
                    detail: None,
                });
            }
            Err(err) => {
                probes.push(SelectorProbe {
                    selector: "chat_window.send_button".into(),
                    matched: false,
                    detail: Some(format!("{err:#}")),
                });
            }
        }
        let file_btn = button_with_shortcut(chat, "⌘O");
        probes.push(SelectorProbe {
            selector: "chat_window.file_button_shortcut".into(),
            matched: matches!(file_btn, Ok(Some(_))),
            detail: match file_btn {
                Ok(Some(_)) => Some("⌘O button found".into()),
                Ok(None) => Some("⌘O button missing".into()),
                Err(err) => Some(format!("{err:#}")),
            },
        });
        let has_sheet = chat.children.iter().any(|c| c.role == "AXSheet");
        probes.push(SelectorProbe {
            selector: "chat_window.attached_sheet".into(),
            matched: !has_sheet,
            detail: Some(if has_sheet {
                "AXSheet attached".into()
            } else {
                "no blocking sheet".into()
            }),
        });
    }

    probes
}

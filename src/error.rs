use thiserror::Error;

/// Stable, machine-readable failure codes.
/// Agents branch on `code`; humans read `fix`. Renaming a code is a breaking
/// change for automation, so add new ones instead.
// Most codes are raised only by the macOS AX driver, which the non-macOS
// stub never compiles.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    AccessibilityNotGranted,
    KakaotalkNotRunning,
    KakaotalkSignedOut,
    MainWindowNotVisible,
    ScreenLocked,
    MainWindowMinimized,
    NotOnAllSpaces,
    ChatListUnavailable,
    ChatListTimeout,
    ChatWindowNotOpen,
    ChatWindowOnOtherSpace,
    ChatNotFound,
    ChatListFiltered,
    ChatAmbiguous,
    SendButtonMissing,
    MenuNotFound,
    StagingConflict,
    ComposerBusy,
    ChatDialogOpen,
    DeleteUnavailable,
    MessageNotFound,
    MessageAmbiguous,
    ActionUnverified,
    UserActive,
    AxSendDisabled,
    ChatNotAllowed,
    InvalidFile,
    FileTypeRefused,
    AttachmentUnverified,
    DeliveryUncertain,
    LoginRejected,
    LoginNeedsHuman,
    LoginSecretMissing,
    CommandRemoved,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AccessibilityNotGranted => "accessibility_not_granted",
            Self::KakaotalkNotRunning => "kakaotalk_not_running",
            Self::KakaotalkSignedOut => "kakaotalk_signed_out",
            Self::MainWindowNotVisible => "main_window_not_visible",
            Self::ScreenLocked => "screen_locked",
            Self::MainWindowMinimized => "main_window_minimized",
            Self::NotOnAllSpaces => "kakaotalk_not_on_all_spaces",
            Self::ChatListUnavailable => "chat_list_unavailable",
            Self::ChatListTimeout => "chat_list_timeout",
            Self::ChatWindowNotOpen => "chat_window_not_open",
            Self::ChatWindowOnOtherSpace => "chat_window_on_other_space",
            Self::ChatNotFound => "chat_not_found",
            Self::ChatListFiltered => "chat_list_filtered",
            Self::ChatAmbiguous => "chat_ambiguous",
            Self::SendButtonMissing => "send_button_missing",
            Self::MenuNotFound => "menu_not_found",
            Self::StagingConflict => "staging_conflict",
            Self::ComposerBusy => "composer_busy",
            Self::ChatDialogOpen => "chat_dialog_open",
            Self::DeleteUnavailable => "delete_unavailable",
            Self::MessageNotFound => "message_not_found",
            Self::MessageAmbiguous => "message_ambiguous",
            Self::ActionUnverified => "action_unverified",
            Self::UserActive => "user_active",
            Self::AxSendDisabled => "ax_send_disabled",
            Self::ChatNotAllowed => "chat_not_allowed",
            Self::InvalidFile => "invalid_file",
            Self::FileTypeRefused => "file_type_refused",
            Self::AttachmentUnverified => "attachment_unverified",
            Self::DeliveryUncertain => "delivery_uncertain",
            Self::LoginRejected => "login_rejected",
            Self::LoginNeedsHuman => "login_needs_human",
            Self::LoginSecretMissing => "login_secret_missing",
            Self::CommandRemoved => "command_removed",
        }
    }

    pub fn fix(self) -> &'static str {
        match self {
            Self::AccessibilityNotGranted => {
                "System Settings → Privacy & Security → Accessibility: enable the app that runs \
                 openkakao-cli (Terminal, iTerm2, Orca, ...). Over SSH, add \
                 /usr/libexec/sshd-keygen-wrapper (press ⌘⇧G in the + dialog). Then re-run."
            }
            Self::KakaotalkNotRunning => {
                "Launch it in the background with `open -g -b com.kakao.KakaoTalkMac` (or run \
                 `openkakao-cli init`), make sure it is signed in, then re-run."
            }
            Self::KakaotalkSignedOut => {
                "KakaoTalk is showing its sign-in window. Run `openkakao-cli ax-login` (password \
                 from the keychain), or sign in on this Mac, then re-run."
            }
            Self::MainWindowNotVisible => {
                "Open KakaoTalk's main window (창 > 채팅). One on another desktop is used there \
                 without switching, once any openkakao-cli command (or another Accessibility \
                 client) has run while it was showing: view that desktop once, then re-run from \
                 anywhere. Only if `openkakao-cli doctor` says this macOS lacks that lookup, \
                 assign KakaoTalk to All Desktops: `openkakao-cli init --all-spaces` (Dock → \
                 Options → Assign To → All Desktops). If the display is asleep, wake it and re-run."
            }
            Self::ScreenLocked => {
                "Unlock the Mac (log in at its screen), then re-run. While the screen is locked, \
                 macOS shows KakaoTalk's windows to no other app."
            }
            Self::MainWindowMinimized => {
                "Un-minimize KakaoTalk's main window yourself (click its Dock icon); restoring it \
                 automatically could steal your focus."
            }
            Self::NotOnAllSpaces => {
                "Run `openkakao-cli init --all-spaces` once. It records the Dock's Assign To → All \
                 Desktops setting for KakaoTalk and restarts the Dock, so KakaoTalk windows stay \
                 visible to Accessibility on every Space."
            }
            Self::ChatListUnavailable => {
                "Switch KakaoTalk's main window to the Chats tab and re-run `openkakao-cli doctor`."
            }
            Self::ChatListTimeout => {
                "Nothing was changed and no partial list was returned. `ax-chats --limit <N>` \
                 reads only the first N rows. Otherwise re-run once; if it happens \
                 again, show KakaoTalk's main window on the desktop you are viewing and re-run. \
                 For one chat, `openkakao-cli ax-read \"<exact chat name>\"` does not read the \
                 list while that chat's window is open. OPENKAKAO_CLI_DEBUG=1 prints how many \
                 rows and reads it took."
            }
            Self::ChatWindowNotOpen => {
                "Open the chat window in KakaoTalk once and keep it open: open windows are read and \
                 sent to without touching your focus, on any desktop once an openkakao-cli \
                 command has run while the window was showing. Or re-run with --open-if-needed, \
                 which opens it from the chat list's context menu without raising KakaoTalk \
                 (this marks the chat as read; macOS puts the new window on the desktop you are \
                 viewing)."
            }
            Self::ChatWindowOnOtherSpace => {
                "KakaoTalk's file panels take no choice in a chat window on another desktop: their \
                 열기 and 저장 stay disabled there (measured on macOS 26.5), so nothing was opened \
                 or sent. Show that chat window on the desktop you are viewing and re-run, or close \
                 it and re-run with --open-if-needed: macOS then opens the chat on this desktop."
            }
            Self::ChatNotFound => {
                "Only rows KakaoTalk has loaded are visible, and the list can stay stale until the \
                 main window repaints: scroll the chat list or switch tabs (Friends → Chats) in \
                 KakaoTalk, or open the chat window once (an open window is used directly). The \
                 name must match the row exactly."
            }
            Self::ChatListFiltered => {
                "Clear the search field in KakaoTalk's chat list, then scroll or switch tabs so the \
                 list repaints, and re-run."
            }
            Self::ChatAmbiguous => {
                "Several chats show this exact name. With --open-if-needed, the message numbers \
                 the chat-list rows (time, preview, pin): re-run with --pick <N> to open that one. \
                 Otherwise rename one in KakaoTalk or close the extra chat windows; openkakao-cli \
                 never guesses."
            }
            Self::SendButtonMissing => {
                "This KakaoTalk build exposes no 전송 button to Accessibility (verified on \
                 KakaoTalk 26.9.0). Re-run with --fallback-keys to raise KakaoTalk briefly and \
                 press Return instead."
            }
            Self::MenuNotFound => {
                "KakaoTalk did not expose the expected menu in time, so nothing else was done (if a \
                 menu is showing, click elsewhere to dismiss it; never press Esc, which closes \
                 KakaoTalk windows). Retry, open the chat window yourself once, or use \
                 --fallback-keys (raises KakaoTalk and double-clicks the row). A chat-list row's \
                 menu can also stay closed while KakaoTalk's main window is on another desktop \
                 (seen on KakaoTalk 26.8): showing that desktop fixes it."
            }
            Self::StagingConflict => {
                "A different file with this name is already in ~/Downloads. Move or copy your file \
                 to the top level of ~/Downloads, ~/Desktop or ~/Documents and send it from there, \
                 or rename it."
            }
            Self::ComposerBusy => {
                "That chat window's composer holds a draft or a pending reply/edit. Send, clear or \
                 cancel it in KakaoTalk (the X next to its banner), then retry."
            }
            Self::ChatDialogOpen => {
                "KakaoTalk shows a dialog in that chat window that asks a question (only a lone \
                 확인/OK alert is dismissed automatically). Answer it in KakaoTalk, or with \
                 agent-desktop when nobody is at the Mac, then retry."
            }
            Self::DeleteUnavailable => {
                "KakaoTalk did not offer that delete for this message: it offers 모든 대화 상대에게서 \
                 삭제 only for your own messages within 24 hours of sending (5 minutes before \
                 KakaoTalk 25.7) and never in the memo chat. Use --for-me to remove it from this \
                 Mac only, or leave it."
            }
            Self::MessageNotFound => {
                "Only the newest ~40 rows are searched, and --match must equal the bubble's whole \
                 text (edits: your own bubbles only). Scroll the chat so the bubble is visible, or \
                 use --to-last."
            }
            Self::MessageAmbiguous => {
                "Several bubbles have exactly this text, so openkakao-cli refuses to guess. Use \
                 --to-last or act on it in KakaoTalk."
            }
            Self::ActionUnverified => {
                "KakaoTalk did not show the expected reply/edit state, so nothing more was sent. \
                 Check the chat window and close a leftover reply/edit banner with its X (never Esc)."
            }
            Self::UserActive => {
                "The keyboard, the mouse or a KakaoTalk menu was in use, so nothing was pressed and \
                 KakaoTalk was not raised. Retry once the keyboard and mouse have been idle for a few \
                 seconds; a KakaoTalk menu left open closes with a click elsewhere (never Esc). \
                 --wait-idle <secs> (0 disables it) only changes the wait before a closed chat is \
                 opened or a --fallback-keys route raises KakaoTalk."
            }
            Self::AxSendDisabled => {
                "Run `openkakao-cli init --allow-chat \"<exact chat name>\"`, or set \
                 [safety] allow_ax_send = true in ~/.config/openkakao/config.toml."
            }
            Self::ChatNotAllowed => {
                "Nothing was sent: this chat is not in allowed_send_chats and macOS device-owner \
                 authentication was not given. Approve the Touch ID/password prompt, or allowlist \
                 the exact name to send without it: `openkakao-cli init --allow-chat \"<exact chat \
                 name>\"` (or [safety] allowed_send_chats in ~/.config/openkakao/config.toml)."
            }
            Self::InvalidFile => {
                "Pass an existing, non-empty regular file with a UTF-8 path. local-send-file takes \
                 any type up to [ax] max_file_mb (default 300 MiB); local-send-photo takes JPEG, \
                 PNG, GIF, WebP or HEIF image data up to 50 MiB (JPEG/PNG only with --fallback-keys)."
            }
            Self::FileTypeRefused => {
                "KakaoTalk's file picker greys out this file type (seen with .bin), so it can never be \
                 selected. Compress it into a .zip and send that, or pick a document/image type."
            }
            Self::AttachmentUnverified => {
                "Nothing was sent. Check the chat window in KakaoTalk (close any leftover preview), \
                 then re-run with OPENKAKAO_CLI_DEBUG=1 and report the output."
            }
            Self::DeliveryUncertain => {
                "The send may have happened. Look at the chat in KakaoTalk before retrying; never \
                 retry blindly."
            }
            Self::LoginRejected => {
                "KakaoTalk rejected the account or password. Do not retry: Kakao locks accounts \
                 after repeated failures. Check the account (the login id, often an email, not \
                 the phone number) and re-save the password: `security delete-generic-password \
                 -s openkakao.kakaotalk && security add-generic-password -s openkakao.kakaotalk \
                 -a <account> -w`."
            }
            Self::LoginNeedsHuman => {
                "KakaoTalk wants something ax-login does not automate (a device check, a captcha \
                 or an unknown dialog). Finish signing in on this Mac, or use the QR code page \
                 with the KakaoTalk app on your phone."
            }
            Self::LoginSecretMissing => {
                "Save the KakaoTalk password in the login keychain once, in a terminal: \
                 `security add-generic-password -s openkakao.kakaotalk -a <account> -w` (it \
                 prompts without echo). Pass the login id with --account or set [ax] \
                 login_account in ~/.config/openkakao/config.toml."
            }
            Self::CommandRemoved => {
                "openkakao-cli only drives the KakaoTalk app now: it no longer logs in to Kakao's \
                 servers or opens KakaoTalk's database. `openkakao-cli --help` lists the commands."
            }
        }
    }
}

/// An error carrying a stable [`ErrorCode`]. `Display` is the plain message so
/// existing `to_string()` callers and stored reasons stay unchanged; the fix
/// hint is printed separately.
#[derive(Debug, Error)]
#[error("{message}")]
pub struct CodedError {
    pub code: ErrorCode,
    pub message: String,
}

pub fn coded(code: ErrorCode, message: impl Into<String>) -> anyhow::Error {
    CodedError {
        code,
        message: message.into(),
    }
    .into()
}

/// The first [`ErrorCode`] anywhere in the error's context chain.
pub fn error_code(error: &anyhow::Error) -> Option<ErrorCode> {
    error
        .chain()
        .find_map(|cause| cause.downcast_ref::<CodedError>())
        .map(|coded| coded.code)
}

/// Whether a failed command may have committed a send. Every code except
/// `delivery_uncertain` is raised before the commit point; it is looked for
/// anywhere in the chain so added context can never hide it.
pub fn may_have_delivered(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        cause
            .downcast_ref::<CodedError>()
            .is_some_and(|coded| coded.code == ErrorCode::DeliveryUncertain)
    })
}

/// `{"error": {"code", "message", "fix", "disposition"}}` for `--json`
/// failures. Uncoded errors use `"unclassified"` and a `null` fix.
/// `disposition` (the agent-desktop vocabulary) says whether a repeat could
/// send twice: only `not_delivered` is `retry: "safe"`.
// ponytail: uncoded errors are `unknown` even from read-only commands; pass the
// command's write-ness in here if agents need `safe` for those.
pub fn error_json(error: &anyhow::Error) -> serde_json::Value {
    let code = error_code(error);
    let delivery = if may_have_delivered(error) {
        "uncertain"
    } else if code.is_some() {
        "not_delivered"
    } else {
        "unknown"
    };
    serde_json::json!({
        "error": {
            "code": code.map_or("unclassified", ErrorCode::as_str),
            "message": format!("{error:#}"),
            "fix": code.map(ErrorCode::fix),
            "disposition": {
                "delivery": delivery,
                "retry": if delivery == "not_delivered" { "safe" } else { "unsafe" },
            },
        }
    })
}

#[cfg(test)]
mod coded_tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn code_survives_added_context_and_maps_to_json() {
        let error = Err::<(), _>(coded(ErrorCode::ChatListFiltered, "chat 'x' not found"))
            .context("ax-read failed")
            .unwrap_err();
        assert_eq!(error_code(&error), Some(ErrorCode::ChatListFiltered));
        let json = error_json(&error);
        assert_eq!(json["error"]["code"], "chat_list_filtered");
        assert_eq!(
            json["error"]["message"],
            "ax-read failed: chat 'x' not found"
        );
        assert!(json["error"]["fix"]
            .as_str()
            .unwrap()
            .contains("search field"));
    }

    #[test]
    fn display_is_the_plain_message() {
        let error = coded(ErrorCode::DeliveryUncertain, "may have been sent");
        assert_eq!(error.to_string(), "may have been sent");
    }

    #[test]
    fn uncoded_errors_are_unclassified() {
        let json = error_json(&anyhow::anyhow!("boom"));
        assert_eq!(json["error"]["code"], "unclassified");
        assert!(json["error"]["fix"].is_null());
        assert_eq!(json["error"]["disposition"]["delivery"], "unknown");
        assert_eq!(json["error"]["disposition"]["retry"], "unsafe");
    }

    #[test]
    fn only_pre_commit_codes_are_safe_to_retry() {
        let refused = error_json(&coded(ErrorCode::ChatWindowNotOpen, "no window"));
        assert_eq!(refused["error"]["disposition"]["delivery"], "not_delivered");
        assert_eq!(refused["error"]["disposition"]["retry"], "safe");

        // An uncertain send stays unsafe even under an outer pre-commit code.
        let wrapped = Err::<(), _>(coded(ErrorCode::DeliveryUncertain, "maybe sent"))
            .context(CodedError {
                code: ErrorCode::ActionUnverified,
                message: "outer".into(),
            })
            .unwrap_err();
        assert!(may_have_delivered(&wrapped));
        let json = error_json(&wrapped);
        assert_eq!(json["error"]["disposition"]["delivery"], "uncertain");
        assert_eq!(json["error"]["disposition"]["retry"], "unsafe");
    }

    #[test]
    fn codes_are_stable_snake_case_and_hints_name_the_known_fixes() {
        assert_eq!(
            ErrorCode::AccessibilityNotGranted.as_str(),
            "accessibility_not_granted"
        );
        assert!(ErrorCode::AccessibilityNotGranted
            .fix()
            .contains("sshd-keygen-wrapper"));
        assert!(ErrorCode::MainWindowNotVisible
            .fix()
            .contains("All Desktops"));
        assert_eq!(ErrorCode::ScreenLocked.as_str(), "screen_locked");
        assert!(ErrorCode::ScreenLocked.fix().contains("Unlock"));
        assert!(ErrorCode::ChatNotFound.fix().contains("repaints"));
        assert_eq!(
            ErrorCode::ChatWindowOnOtherSpace.as_str(),
            "chat_window_on_other_space"
        );
        assert!(ErrorCode::ChatWindowOnOtherSpace
            .fix()
            .contains("--open-if-needed"));
        assert!(ErrorCode::UserActive.fix().contains("--wait-idle"));
        // The same code also reports a menu in the way, which no idle wait clears.
        assert!(ErrorCode::UserActive.fix().contains("never Esc"));
    }
}

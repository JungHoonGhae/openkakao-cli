mod ax_send;
mod commands;
mod config;
mod receive_inbox;
mod removed;
mod safe_send;
mod state;
mod util;

use openkakao_cli::{ax_tree, error, evidence};

use std::io;
use std::sync::atomic::Ordering;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};

use crate::config::load_config;
use crate::util::{Outgoing, NO_COLOR, VERSION};

#[derive(Parser, Debug)]
#[command(name = "openkakao-cli")]
#[command(about = "KakaoTalk from the command line, through the official macOS app", long_about = None)]
#[command(version = VERSION)]
struct Cli {
    #[arg(long, global = true, help = "Output as JSON")]
    json: bool,
    #[arg(long, global = true, help = "Disable colored output")]
    no_color: bool,
    #[arg(
        long,
        global = true,
        help = "Explicitly acknowledge unattended or non-interactive operation"
    )]
    unattended: bool,
    #[arg(
        long,
        global = true,
        hide = true,
        help = "Accepted for older scripts; no remaining command needs it"
    )]
    allow_non_interactive_send: bool,
    #[arg(
        long,
        global = true,
        help = "Allow ax-watch and notif-watch hooks and webhooks when combined with --unattended"
    )]
    allow_watch_side_effects: bool,
    #[arg(
        long,
        global = true,
        alias = "no-signature",
        help = "Send the text exactly as given: no '⌞ₛₑₙₜ ᵥᵢₐ ₒₚₑₙₖₐₖₐₒ' line ([send] signature) and no invisible watermark. In the config, [send] no_signature_chats = [\"exact chat name\"] drops only the line in those chats, signature = \"\" only the line in every chat, and watermark = false the watermark"
    )]
    no_prefix: bool,
    #[arg(
        long,
        global = true,
        help = "Print [DONE] to stdout after command completes successfully"
    )]
    completion_promise: bool,
    #[arg(
        long,
        global = true,
        value_name = "SECS",
        help = "AX: seconds without typing or clicking before a closed chat is opened, and without any keyboard/mouse use before a --fallback-keys route raises KakaoTalk (default 2, 0 disables)"
    )]
    wait_idle: Option<u64>,
    #[arg(
        long,
        global = true,
        help = "AX: open a chat with no open window from the chat list's context menu (focus-free; marks it read)"
    )]
    open_if_needed: bool,
    #[arg(
        long,
        global = true,
        value_name = "N",
        help = "AX: with --open-if-needed, open the Nth (top to bottom) of several chats with the exact same name"
    )]
    pick: Option<usize>,
    #[arg(
        long,
        global = true,
        help = "AX: clear a draft left in the chat's composer before a text send (the draft is printed first)"
    )]
    discard_draft: bool,
    #[arg(
        long,
        global = true,
        help = "AX: use the older raise + keys routes (Return, clipboard ⌘V, row double-click) for builds without the AX buttons"
    )]
    fallback_keys: bool,
    #[arg(
        long,
        global = true,
        help = "AX: send, reply, edit or delete in a chat outside [safety] allowed_send_chats without device-owner authentication; needs [safety] allow_skip_allowlist = true (exact names only; same-name chats still refuse)"
    )]
    dangerously_skip_allowlist: bool,
    #[arg(
        long,
        global = true,
        help = "Wrap untrusted third-party KakaoTalk read/watch output in <UNTRUSTED_KAKAOTALK_DATA> boundary tags (neutralizing embedded closing tags and Bidi controls)"
    )]
    quarantine_output: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Generate shell completions
    Completions {
        #[arg(value_enum)]
        shell: Shell,
    },
    /// Send a message via AX automation (no server contact, drives KakaoTalk's UI directly)
    LocalSend {
        chat_name: String,
        message: String,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
        #[arg(long, help = "Preview the action without executing")]
        dry_run: bool,
    },
    /// Send one file (any type, e.g. .docx/.pdf/.zip) via AX automation
    /// through the official KakaoTalk app
    #[command(
        long_about = "Send one file (any type) via AX automation through the official KakaoTalk app, \
                      without raising KakaoTalk.\n\nThe file must exist, be a \
                      non-empty regular file (symlinks are resolved) with a UTF-8 path, and fit \
                      [ax] max_file_mb (default 300 MiB). The open chat window's 파일전송 button, the \
                      open panel's sidebar folder and file rows, 열기 and the preview's 1개 전송 are \
                      all driven by Accessibility. A chat outside allowed_send_chats is flagged and \
                      needs macOS device-owner authentication before the send; an allowlisted one \
                      does not. A file outside the top level of Desktop/Documents/Downloads \
                      is staged as a same-name hard link (or copy) in ~/Downloads and removed after \
                      a verified send. Delivery is verified by a new outgoing row showing the file \
                      name or [파일]/[사진]. Requires allow_ax_send (not for --dry-run). \
                      --fallback-keys uses the older clipboard + ⌘V route, \
                      which raises KakaoTalk briefly after --wait-idle and overwrites the clipboard."
    )]
    LocalSendFile {
        /// Exact title of the open chat window (and allowlisted display name)
        chat_name: String,
        /// Path to the file to send
        file: String,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
        #[arg(long, help = "Preview the action without executing")]
        dry_run: bool,
    },
    /// Reply to one message in an open chat window, focus-free (experimental)
    #[command(
        long_about = "Reply to one message bubble in an open chat window via AX, without raising \
                      KakaoTalk (experimental; verified on KakaoTalk 26.9.0). The target is the newest \
                      text bubble (--to-last) or the one bubble whose whole text equals --match \
                      (two matches refuse). Reply mode must be confirmed (composer and banner) before \
                      any text is inserted. --dry-run reads the chat and shows the target only. Same \
                      allow_ax_send and allowlist/authentication rules as local-send."
    )]
    LocalReply {
        /// Exact title of the open chat window (and allowlisted display name)
        chat_name: String,
        /// Reply text
        message: String,
        /// Reply to the newest text bubble
        #[arg(
            long,
            conflicts_with = "match_text",
            required_unless_present = "match_text"
        )]
        to_last: bool,
        /// Reply to the one bubble whose whole text is exactly this
        #[arg(long = "match", value_name = "TEXT")]
        match_text: Option<String>,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
        #[arg(long, help = "Show the targeted bubble without acting")]
        dry_run: bool,
    },
    /// List the chat list's rows (name, unread count, members, time,
    /// preview), read-only; --unread keeps chats with unread messages
    AxChats {
        /// Only chats with unread messages; with --limit, only those among
        /// the first N rows
        #[arg(long)]
        unread: bool,
        /// Read only the first N rows of the list (pinned chats first), which
        /// is faster with many chats, where the whole list can end in
        /// chat_list_timeout; says so when more rows follow
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        limit: Option<u32>,
    },
    /// Mark one chat read with KakaoTalk's own 읽음 처리, without opening it
    /// (found through KakaoTalk's chat search by exact name; --pick for
    /// duplicates)
    LocalMarkRead {
        /// Exact chat names; each is marked separately
        #[arg(required = true)]
        chat_names: Vec<String>,
    },
    /// Leave chats with KakaoTalk's 채팅방 나가기, without opening them (found
    /// through the chat search by exact name; --pick for duplicates). Cannot
    /// be undone: needs device-owner authentication; back up with ax-export first
    LocalLeaveChat {
        /// Exact chat names; each is left separately
        #[arg(required = true)]
        chat_names: Vec<String>,
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Change the name this account shows for a chat (채팅방 설정 → 편집),
    /// focus-free; needs device-owner authentication
    LocalRenameChat {
        chat_name: String,
        /// The new name (1 to 50 characters)
        new_name: String,
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// React to one message bubble with one of KakaoTalk's reactions
    /// (사랑, 엄지척, 체크, 웃음, 놀라움, 슬픔, 축하해, 박수, ...), focus-free
    /// through its menu's 리액션 (experimental; pressing the same one again
    /// can take it back)
    LocalReact {
        chat_name: String,
        /// The reaction's name as KakaoTalk labels it, e.g. 사랑 or 엄지척
        #[arg(long)]
        reaction: String,
        /// The newest text bubble
        #[arg(long, conflicts_with = "match_text")]
        to_last: bool,
        /// The bubble's whole text, exactly
        #[arg(long = "match", required_unless_present = "to_last")]
        match_text: Option<String>,
        #[arg(short = 'y', long)]
        yes: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Edit one of your own messages in an open chat window, focus-free (experimental)
    #[command(
        long_about = "Edit one of your own message bubbles via AX, without raising KakaoTalk \
                      (experimental; verified on KakaoTalk 26.9.0). --match must equal the bubble's \
                      whole text (two matches refuse). Edit mode must load exactly that text before it \
                      is replaced, and success requires the bubble to show the new text with KakaoTalk's \
                      수정됨 mark. The new text is used as given (no prefix). --dry-run shows the target only."
    )]
    LocalEdit {
        /// Exact title of the open chat window (and allowlisted display name)
        chat_name: String,
        /// The bubble's current whole text
        #[arg(long = "match", value_name = "OLD_TEXT")]
        old: String,
        /// The new text
        new: String,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
        #[arg(long, help = "Show the targeted bubble without acting")]
        dry_run: bool,
    },
    /// Delete one message bubble via AX, through KakaoTalk's own delete menu
    #[command(
        long_about = "Delete one message bubble via AX, without raising KakaoTalk (experimental; \
                      measured on KakaoTalk 26.8). --match must equal the bubble's whole text (two \
                      matches refuse). Choose --for-everyone (모든 대화 상대에게서 삭제: your own \
                      messages, within 24 hours of sending, never in the memo chat) or --for-me \
                      (나에게서만 삭제: this Mac only). KakaoTalk decides what it offers: a scope its \
                      menu does not show fails with delete_unavailable, and nothing is deleted. \
                      Success requires the bubble to be gone or replaced by KakaoTalk's notice. \
                      --dry-run shows the target only."
    )]
    LocalDelete {
        /// Exact title of the open chat window (and allowlisted display name)
        chat_name: String,
        /// The bubble's whole text
        #[arg(long = "match", value_name = "TEXT")]
        text: String,
        /// Delete it for everyone in the chat (모든 대화 상대에게서 삭제)
        #[arg(long, conflicts_with = "for_me", required_unless_present = "for_me")]
        for_everyone: bool,
        /// Delete it from this Mac only (나에게서만 삭제)
        #[arg(long)]
        for_me: bool,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
        #[arg(long, help = "Show the targeted bubble without acting")]
        dry_run: bool,
    },
    /// Send one photo via AX automation through the official KakaoTalk app
    LocalSendPhoto {
        chat_name: String,
        /// Path to a JPEG, PNG, GIF, WebP, or HEIF image
        file: String,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
        #[arg(long, help = "Preview the action without executing")]
        dry_run: bool,
    },
    /// Queue and manually approve a crash-safe AX send
    SafeSend {
        #[command(subcommand)]
        action: SafeSendAction,
    },
    /// Sign a signed-out KakaoTalk back in from the login keychain (AX)
    #[command(
        long_about = "Sign a signed-out KakaoTalk (for example after a login on another device) back \
                      in by Accessibility. The password is read from the login keychain item \
                      `openkakao.kakaotalk`, which you save once with `security add-generic-password \
                      -s openkakao.kakaotalk -a <account> -w`; it never appears in argv or output. \
                      The KakaoTalk process must carry Kakao's code signature. A logout notice or an \
                      abandoned QR page is dismissed only when recognized. A rejected password is \
                      reported (login_rejected) and never retried. A device check or unknown dialog \
                      is left to you (login_needs_human)."
    )]
    AxLogin {
        /// KakaoTalk login id (usually the account email); defaults to [ax] login_account
        #[arg(long)]
        account: Option<String>,
    },
    /// Read recent messages via AX automation (no server contact, no local
    /// DB access — scrapes the open KakaoTalk chat window directly)
    AxRead {
        chat_name: String,
        #[arg(short = 'n', long, default_value_t = 20)]
        count: usize,
        /// Read the whole text of messages KakaoTalk folds behind 전체보기
        /// (opens and closes each one's dialog, focus-free)
        #[arg(long)]
        expand: bool,
    },
    /// Back up a chat's whole history through KakaoTalk's own 텍스트 파일로
    /// 저장 (CSV: Date, User, Message), focus-free
    AxExport {
        chat_name: String,
        /// Move the export here (a file or folder; never overwrites)
        #[arg(long)]
        output: Option<std::path::PathBuf>,
    },
    /// Search a chat's whole history (exports it through KakaoTalk first, or
    /// searches an earlier export with --from)
    AxSearch {
        chat_name: String,
        query: String,
        /// Show at most this many matches, the newest ones
        #[arg(short = 'n', long, default_value_t = 50)]
        limit: usize,
        /// Search this ax-export CSV instead of exporting again
        #[arg(long)]
        from: Option<std::path::PathBuf>,
        /// Keep the fresh export instead of removing it after the search
        #[arg(long)]
        keep: bool,
    },
    /// Find friends through KakaoTalk's own friends-tab search (name and
    /// status message), read-only; --birthdays lists 생일인 친구 instead
    AxFriends {
        #[arg(required_unless_present = "birthdays")]
        query: Option<String>,
        /// List the friends KakaoTalk shows under 생일인 친구 (birthdays
        /// around today, with its day label such as "오늘 11월 8일")
        #[arg(long, conflicts_with = "query")]
        birthdays: bool,
        /// With --birthdays, keep only friends under 즐겨찾는 친구
        #[arg(long, requires = "birthdays", conflicts_with = "query")]
        favorites: bool,
    },
    /// Per-chat writing-style samples for agents: your own messages in one
    /// chat (from KakaoTalk's export), kept only on this Mac
    Style {
        chat_name: String,
        /// Export the chat and keep your newest 200 messages there
        #[arg(long, conflicts_with_all = ["forget", "decline"])]
        learn: bool,
        /// Delete this chat's samples
        #[arg(long, conflicts_with = "decline")]
        forget: bool,
        /// Remember that you do not want this chat's tone learned
        #[arg(long)]
        decline: bool,
        /// Your name in this chat's export, if no message of yours is visible
        #[arg(long)]
        me: Option<String>,
    },
    /// Show a friend's 친구 정보 (private memo, own name), or set the memo and
    /// the name this account shows for them; a rename needs device-owner
    /// authentication
    AxFriend {
        name: String,
        /// Set the private memo (only you see it; at most 200 characters; "" clears it)
        #[arg(long)]
        memo: Option<String>,
        /// Set the name you see for this friend (at most 20 characters; "" restores theirs)
        #[arg(long)]
        rename: Option<String>,
        /// Open (or start) the 1:1 chat with this friend through 채팅하기
        #[arg(long, conflicts_with_all = ["memo", "rename"])]
        open_chat: bool,
        /// Block this channel (its ads stop; 설정 > 친구 > 차단친구 관리 undoes it).
        /// Channels only: blocking a person is refused
        #[arg(long, conflicts_with_all = ["memo", "rename", "open_chat"])]
        block: bool,
        #[arg(short = 'y', long)]
        yes: bool,
    },
    /// Watch for incoming KakaoTalk messages via AX (no server contact,
    /// background) and fire hooks/webhooks on unread-count increases
    AxWatch {
        #[arg(long, default_value_t = 3)]
        interval: u64,
        #[arg(long)]
        hook_cmd: Option<String>,
        #[arg(long)]
        webhook_url: Option<String>,
        #[arg(long = "webhook-header")]
        webhook_header: Vec<String>,
        #[arg(long)]
        webhook_signing_secret: Option<String>,
        #[arg(long, default_value = "raw")]
        webhook_format: String,
        #[arg(long = "hook-chat")]
        hook_chat: Vec<String>,
        #[arg(long = "hook-keyword")]
        hook_keyword: Vec<String>,
        #[arg(long)]
        hook_fail_fast: bool,
    },
    /// Watch the macOS Notification Center DB for KakaoTalk messages
    /// (works with the KakaoTalk window closed)
    NotifWatch {
        #[arg(long, default_value_t = 3)]
        interval: u64,
        #[arg(
            long,
            help = "Emit KakaoTalk messages already retained in Notification Center on startup"
        )]
        replay_existing: bool,
        #[arg(
            long,
            help = "Persist before delivery, retry after restart, and reconcile retained notifications"
        )]
        durable: bool,
        #[arg(long)]
        hook_cmd: Option<String>,
        #[arg(long)]
        webhook_url: Option<String>,
        #[arg(long = "webhook-header")]
        webhook_header: Vec<String>,
        #[arg(long)]
        webhook_signing_secret: Option<String>,
        #[arg(long, default_value = "raw")]
        webhook_format: String,
        #[arg(long = "hook-chat")]
        hook_chat: Vec<String>,
        #[arg(long = "hook-keyword")]
        hook_keyword: Vec<String>,
        #[arg(long)]
        hook_fail_fast: bool,
    },
    /// First-run setup: AX readiness checks, send allowlist, agent skill
    #[command(
        long_about = "First-run setup for the AX path. Shows read-only readiness checks \
                      (Accessibility, sign-in, main window, windows on other Spaces, chat-list \
                      search), writes ~/.config/openkakao/config.toml (chats are only allowlisted \
                      from names you type or pass with --allow-chat; allowlisting one also sets \
                      allow_ax_send = true), and installs the openkakao-cli agent skill (npx skills \
                      add, or a direct SKILL.md download when npx is missing). It offers to launch \
                      KakaoTalk in the background. Windows on other Spaces are reached without \
                      assigning KakaoTalk to All Desktops; only a macOS without that lookup is \
                      offered the assignment (the Dock restarts once; non-interactive runs do this \
                      only with --all-spaces). Safe to re-run."
    )]
    Init {
        /// Non-interactive: accept defaults (no skill unless --skill is passed; KakaoTalk is not launched)
        #[arg(long, short = 'y')]
        yes: bool,
        /// Where to install the agent skill
        #[arg(long, value_enum)]
        skill: Option<commands::init::SkillTarget>,
        /// Exact chat display name local-send may send to (repeatable)
        #[arg(long = "allow-chat", value_name = "CHAT_NAME")]
        allow_chat: Vec<String>,
        /// Assign KakaoTalk to All Desktops without asking (restarts the Dock once)
        #[arg(long)]
        all_spaces: bool,
    },
    /// Capture a version-pinned, fail-closed redacted AX Evidence Bundle and
    /// SHA-256 integrity manifest locally (read-only, never writes to tracked
    /// git paths)
    AxCapture {
        /// Also capture this already-open chat window's redacted structural AX tree
        #[arg(long, value_name = "CHAT_NAME")]
        chat: Option<String>,
        /// Output directory root (defaults to ~/.local/state/openkakao/evidence;
        /// refuses non-gitignored paths inside a git repository)
        #[arg(long, value_name = "DIR")]
        out: Option<std::path::PathBuf>,
    },
    /// Check that KakaoTalk, Accessibility and this configuration are ready
    Doctor {
        /// Also inspect this open chat window (read-only): composer, 전송 button, file button
        #[arg(long, value_name = "CHAT_NAME")]
        chat: Option<String>,
        /// Accepted for older scripts: every check is on the app path now
        #[arg(long, hide = true)]
        ax_only: bool,
        /// Exit 1 when any diagnostic check reports FAIL (default exits 0 for backward compatibility)
        #[arg(long)]
        strict: bool,
    },
}

#[derive(Subcommand, Debug)]
enum SafeSendAction {
    /// Persist a send proposal without sending anything
    Propose {
        chat_name: String,
        message: String,
        #[arg(long, requires = "reply_log_id")]
        reply_chat_id: Option<i64>,
        #[arg(long, requires = "reply_chat_id")]
        reply_log_id: Option<i64>,
        #[arg(long)]
        idempotency_key: Option<String>,
    },
    /// List proposals and uncertain send attempts requiring attention
    List,
    /// Review and send from an interactive terminal; global unattended flags are rejected
    Approve { intent_id: String },
    /// Permanently cancel a proposed or uncertain intent
    Cancel {
        intent_id: String,
        #[arg(long, short = 'y', help = "Skip confirmation prompt")]
        yes: bool,
    },
}

fn require_ax_send(config: &config::OpenKakaoConfig) -> Result<()> {
    if !config.safety.allow_ax_send {
        return Err(error::coded(
            error::ErrorCode::AxSendDisabled,
            "AX-automation send is disabled by default.\n\
             local-send / local-send-file / local-send-photo drive the real KakaoTalk\n\
             window (insert your message or file, then send it on your behalf) —\n\
             treat them with the same care as sending by hand.\n\n\
             To enable, add to ~/.config/openkakao/config.toml:\n\n\
             [safety]\n\
             allow_ax_send = true\n\n\
             KakaoTalk must be running and already logged in.",
        ));
    }
    Ok(())
}

/// AX writes match chats by display name, not a chat id. An exact
/// `allowed_send_chats` entry is the human's standing approval; any other
/// target is flagged here and must pass device-owner authentication in the
/// AX transport (`ax_send::require_send_approval`).
fn warn_if_not_allowlisted(config: &config::OpenKakaoConfig, chat_name: &str) {
    if ax_send::is_allowlisted(&config.safety.allowed_send_chats, chat_name) {
        return;
    }
    if ax_send::skips_allowlist() {
        eprintln!(
            "⚠ \"{}\" is NOT in [safety] allowed_send_chats: --dangerously-skip-allowlist acts \
             without device-owner authentication.",
            util::escape_terminal_text(chat_name)
        );
    } else {
        eprintln!(
            "⚠ \"{}\" is NOT in [safety] allowed_send_chats: macOS device-owner authentication \
             (Touch ID or login password) is required. Add the exact name there to send without it.",
            util::escape_terminal_text(chat_name)
        );
    }
}

fn main() {
    let cli = Cli::try_parse().unwrap_or_else(|error| {
        if let Some(message) = removed::hint(&error) {
            let json = std::env::args_os().any(|arg| arg == "--json");
            fail(
                &error::coded(error::ErrorCode::CommandRemoved, message),
                json,
            );
        }
        error.exit()
    });
    let json = cli.json;
    if let Err(error) = run(cli) {
        if error
            .downcast_ref::<commands::doctor::StrictDoctorFailure>()
            .is_some()
        {
            // `doctor --strict` already printed its full report (JSON or human)
            // to stdout; avoid emitting a second JSON document on stdout.
            std::process::exit(1);
        }
        fail(&error, json);
    }
}

fn fail(error: &anyhow::Error, json: bool) -> ! {
    // Agents read stdout: with --json, failures are a JSON object there
    // too, with a stable `code` and a `fix` hint. Humans get stderr.
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&error::error_json(error))
                .unwrap_or_else(|_| "{}".to_string())
        );
    }
    eprintln!("Error: {error:?}");
    if let Some(code) = error::error_code(error) {
        eprintln!("Fix ({}): {}", code.as_str(), code.fix());
    }
    std::process::exit(1);
}

fn run(cli: Cli) -> Result<()> {
    util::QUARANTINE_OUTPUT.store(cli.quarantine_output, Ordering::Relaxed);
    let config = load_config()?;
    if cli.dangerously_skip_allowlist && !config.safety.allow_skip_allowlist {
        return Err(error::coded(
            error::ErrorCode::ChatNotAllowed,
            "--dangerously-skip-allowlist is disabled: nothing was done.\n\
             It acts in chats outside allowed_send_chats without device-owner\n\
             authentication, so only the person at this Mac turns it on, in\n\
             ~/.config/openkakao/config.toml:\n\n\
             [safety]\n\
             allow_skip_allowlist = true",
        ));
    }
    openkakao_cli::human_auth::set_device_owner_auth_grace(
        config.safety.device_owner_auth_grace_secs,
    );
    ax_send::set_policy(ax_send::AxPolicy {
        wait_idle: std::time::Duration::from_secs(
            cli.wait_idle
                .or(config.ax.wait_idle_secs)
                .unwrap_or(ax_send::DEFAULT_WAIT_IDLE.as_secs()),
        ),
        open_if_needed: cli.open_if_needed || config.ax.open_if_needed,
        fallback_keys: cli.fallback_keys,
        pick: cli.pick,
        discard_draft: cli.discard_draft,
        skip_allowlist: cli.dangerously_skip_allowlist,
        open_on_main_display: config.ax.open_on_main_display.unwrap_or(true),
    });
    ax_send::set_allowed_send_chats(config.safety.allowed_send_chats.clone());
    let json = cli.json;
    let unattended = cli.unattended || config.mode.unattended;
    let allow_watch_side_effects = cli.allow_watch_side_effects || config.watch.allow_side_effects;
    let min_hook_interval_secs = config.safety.min_hook_interval_secs.unwrap_or(2);
    let min_webhook_interval_secs = config.safety.min_webhook_interval_secs.unwrap_or(2);
    let hook_timeout_secs = config.safety.hook_timeout_secs.unwrap_or(20);
    let webhook_timeout_secs = config.safety.webhook_timeout_secs.unwrap_or(10);
    let no_prefix = cli.no_prefix;
    let outgoing =
        |message: &str, chat_name: &str| Outgoing::new(message, &config.send, no_prefix, chat_name);
    // Respect NO_COLOR env var (https://no-color.org/) and --no-color flag
    if cli.no_color || std::env::var("NO_COLOR").is_ok() || json {
        NO_COLOR.store(true, Ordering::Relaxed);
    }

    match cli.command {
        Commands::Completions { shell } => {
            generate(
                shell,
                &mut Cli::command(),
                "openkakao-cli",
                &mut io::stdout(),
            );
        }
        Commands::LocalSend {
            chat_name,
            message,
            yes,
            dry_run,
        } => {
            let out = outgoing(&message, &chat_name);
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            commands::local_send::cmd_local_send(commands::local_send::LocalSendOptions {
                chat_name,
                message: out,
                skip_confirm: yes,
                dry_run,
                json,
            })?
        }
        Commands::LocalSendFile {
            chat_name,
            file,
            yes,
            dry_run,
        } => {
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            commands::local_send_file::cmd_local_send_file(
                commands::local_send_file::LocalSendFileOptions {
                    chat_name,
                    file,
                    max_file_mb: config.ax.max_file_mb.unwrap_or(config::DEFAULT_MAX_FILE_MB),
                    skip_confirm: yes,
                    dry_run,
                    json,
                },
            )?
        }
        Commands::LocalReply {
            chat_name,
            message,
            to_last,
            match_text,
            yes,
            dry_run,
        } => {
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            let target = match match_text {
                Some(text) if !to_last => ax_send::BubbleTarget::Text(text),
                _ => ax_send::BubbleTarget::Last,
            };
            let out = outgoing(&message, &chat_name);
            commands::local_actions::cmd_local_reply(
                commands::local_actions::BubbleActionOptions {
                    chat_name,
                    target,
                    text: out.text.clone(),
                    skip_confirm: yes,
                    dry_run,
                    json,
                },
                &out,
            )?
        }
        Commands::LocalEdit {
            chat_name,
            old,
            new,
            yes,
            dry_run,
        } => {
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            commands::local_actions::cmd_local_edit(commands::local_actions::BubbleActionOptions {
                chat_name,
                target: ax_send::BubbleTarget::Text(old),
                text: new,
                skip_confirm: yes,
                dry_run,
                json,
            })?
        }
        Commands::AxChats { unread, limit } => {
            let (rows, truncated) = ax_send::scrape_chat_list(limit.map(|n| n as usize))?;
            let unparsed = rows.iter().filter(|row| row.unread_unparsed).count();
            if let Some(warning) = openkakao_cli::ax_tree::unparsed_unread_warning(unparsed) {
                eprintln!("{warning}");
            }
            let rows: Vec<_> = rows
                .into_iter()
                .filter(|row| !unread || row.unread > 0)
                .collect();
            if json {
                util::output_untrusted_json(&chats_json(&rows, limit, truncated))?;
            } else {
                let mut lines = Vec::new();
                for r in &rows {
                    lines.push(format!(
                        "{} · {} unread · {} · {}",
                        util::escape_terminal_text(&r.name),
                        r.unread,
                        util::escape_terminal_text(&r.timestamp),
                        util::escape_terminal_text(&util::truncate(&r.preview, 50))
                    ));
                }
                lines.push(chats_footer(rows.len(), limit, truncated));
                util::output_untrusted_text(&lines.join("\n"));
            }
        }
        Commands::LocalMarkRead { chat_names } => {
            require_ax_send(&config)?;
            let mut results = Vec::new();
            let mut failed = 0;
            for name in &chat_names {
                match ax_send::mark_read_via_ax(name) {
                    Ok(cleared) => {
                        if !json {
                            println!(
                                "{}: {cleared} marked read",
                                util::escape_terminal_text(name)
                            );
                        }
                        results.push(serde_json::json!({"chat_name": name, "status": "verified", "cleared": cleared}));
                    }
                    Err(error) => {
                        failed += 1;
                        let code = error::error_code(&error).map(|c| c.as_str());
                        if !json {
                            eprintln!("{}: {error:#}", util::escape_terminal_text(name));
                        }
                        results.push(serde_json::json!({"chat_name": name, "status": "failed", "code": code, "message": format!("{error:#}")}));
                    }
                }
            }
            if json {
                util::output_json(&serde_json::json!({"results": results}))?;
            }
            if failed > 0 {
                anyhow::bail!(
                    "{failed} of {} chats were not marked read",
                    chat_names.len()
                );
            }
        }
        Commands::LocalLeaveChat { chat_names, yes } => {
            require_ax_send(&config)?;
            eprintln!("Leave these KakaoTalk chats (their messages are removed from this account; this cannot be undone):");
            for name in &chat_names {
                eprintln!("  {}", util::escape_terminal_text(name));
            }
            if !yes {
                eprint!("Continue?\n[y/N] ");
                if !util::confirm()? {
                    println!("Cancelled.");
                    return Ok(());
                }
            }
            let mut results = Vec::new();
            let mut failed = 0;
            for name in &chat_names {
                match ax_send::leave_chat_via_ax(name) {
                    Ok(()) => {
                        if !json {
                            println!("{}: left", util::escape_terminal_text(name));
                        }
                        results.push(serde_json::json!({"chat_name": name, "status": "verified"}));
                    }
                    Err(error) => {
                        failed += 1;
                        let code = error::error_code(&error).map(|c| c.as_str());
                        if !json {
                            eprintln!("{}: {error:#}", util::escape_terminal_text(name));
                        }
                        results.push(serde_json::json!({"chat_name": name, "status": "failed", "code": code, "message": format!("{error:#}")}));
                    }
                }
            }
            if json {
                util::output_json(&serde_json::json!({"results": results}))?;
            }
            if failed > 0 {
                anyhow::bail!("{failed} of {} chats were not left", chat_names.len());
            }
        }
        Commands::LocalRenameChat {
            chat_name,
            new_name,
            yes,
        } => {
            require_ax_send(&config)?;
            eprintln!(
                "Rename KakaoTalk chat '{}' to '{}' (only you see this name)",
                util::escape_terminal_text(&chat_name),
                util::escape_terminal_text(&new_name)
            );
            if !yes {
                eprint!("Continue?\n[y/N] ");
                if !util::confirm()? {
                    println!("Cancelled.");
                    return Ok(());
                }
            }
            ax_send::rename_chat_via_ax(&chat_name, &new_name)?;
            if json {
                util::output_json(&serde_json::json!({
                    "chat_name": chat_name,
                    "new_name": new_name,
                    "status": "verified",
                }))?;
            } else {
                println!("Renamed to '{}'.", util::escape_terminal_text(&new_name));
            }
        }
        Commands::LocalReact {
            chat_name,
            reaction,
            to_last,
            match_text,
            yes,
            dry_run,
        } => {
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            let target = match match_text {
                Some(text) if !to_last => ax_send::BubbleTarget::Text(text),
                _ => ax_send::BubbleTarget::Last,
            };
            commands::local_actions::cmd_local_react(
                commands::local_actions::BubbleActionOptions {
                    chat_name,
                    target,
                    text: reaction,
                    skip_confirm: yes,
                    dry_run,
                    json,
                },
            )?
        }
        Commands::LocalDelete {
            chat_name,
            text,
            for_everyone,
            for_me: _,
            yes,
            dry_run,
        } => {
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            let scope = if for_everyone {
                ax_send::DeleteScope::Everyone
            } else {
                ax_send::DeleteScope::Me
            };
            commands::local_actions::cmd_local_delete(&chat_name, &text, scope, yes, dry_run, json)?
        }
        Commands::LocalSendPhoto {
            chat_name,
            file,
            yes,
            dry_run,
        } => {
            if !dry_run {
                require_ax_send(&config)?;
                warn_if_not_allowlisted(&config, &chat_name);
            }
            commands::local_send_photo::cmd_local_send_photo(
                commands::local_send_photo::LocalSendPhotoOptions {
                    chat_name,
                    file,
                    skip_confirm: yes,
                    dry_run,
                    json,
                },
            )?
        }
        Commands::SafeSend { action } => match action {
            SafeSendAction::Propose {
                chat_name,
                message,
                reply_chat_id,
                reply_log_id,
                idempotency_key,
            } => {
                let message = outgoing(&message, &chat_name).text;
                commands::safe_send::cmd_propose(commands::safe_send::ProposeOptions {
                    chat_name,
                    message,
                    reply_to: reply_chat_id.zip(reply_log_id),
                    idempotency_key,
                    json,
                })?
            }
            SafeSendAction::List => commands::safe_send::cmd_list(json)?,
            SafeSendAction::Approve { intent_id } => {
                commands::safe_send::cmd_approve(commands::safe_send::ApproveOptions {
                    intent_id,
                    allow_ax_send: config.safety.allow_ax_send,
                    allowed_chats: config.safety.allowed_send_chats.clone(),
                    unattended,
                    json,
                })?
            }
            SafeSendAction::Cancel { intent_id, yes } => {
                commands::safe_send::cmd_cancel(&intent_id, yes, json)?
            }
        },
        Commands::AxLogin { account } => commands::ax_login::cmd_ax_login(
            account.or_else(|| config.ax.login_account.clone()),
            json,
        )?,
        Commands::AxFriends {
            query, favorites, ..
        } => commands::ax_friends::cmd_ax_friends(query.as_deref(), favorites, json)?,
        Commands::Style {
            chat_name,
            learn,
            forget,
            decline,
            me,
        } => commands::style::cmd_style(commands::style::StyleOptions {
            chat_name: &chat_name,
            learn,
            forget,
            decline,
            me: me.as_deref(),
            json,
        })?,
        Commands::AxFriend {
            name,
            block: true,
            yes,
            ..
        } => {
            require_ax_send(&config)?;
            eprintln!(
                "Block KakaoTalk channel '{}' (its ads stop; 설정 > 친구 > 차단친구 관리 undoes it)",
                util::escape_terminal_text(&name)
            );
            if !yes {
                eprint!("Continue?\n[y/N] ");
                if !util::confirm()? {
                    println!("Cancelled.");
                    return Ok(());
                }
            }
            ax_send::block_channel_via_ax(&name)?;
            if json {
                util::output_json(&serde_json::json!({"name": name, "status": "blocked"}))?;
            } else {
                println!(
                    "Blocked the channel '{}' (설정 > 친구 > 차단친구 관리 undoes it).",
                    util::escape_terminal_text(&name)
                );
            }
        }
        Commands::AxFriend {
            name,
            open_chat: true,
            ..
        } => {
            ax_send::open_friend_chat_via_ax(&name)?;
            if json {
                util::output_json(&serde_json::json!({"chat_name": name, "status": "opened"}))?;
            } else {
                println!(
                    "Opened the chat with '{}'.",
                    util::escape_terminal_text(&name)
                );
            }
        }
        Commands::AxFriend {
            name,
            memo,
            rename,
            yes,
            ..
        } => commands::ax_friends::cmd_ax_friend(commands::ax_friends::AxFriendOptions {
            name: &name,
            memo: memo.as_deref(),
            rename: rename.as_deref(),
            skip_confirm: yes,
            json,
        })?,
        Commands::AxExport { chat_name, output } => {
            commands::ax_export::cmd_ax_export(&chat_name, output.as_deref(), json)?
        }
        Commands::AxSearch {
            chat_name,
            query,
            limit,
            from,
            keep,
        } => commands::ax_export::cmd_ax_search(commands::ax_export::AxSearchOptions {
            chat_name: &chat_name,
            query: &query,
            limit,
            from: from.as_deref(),
            keep,
            json,
        })?,
        Commands::AxRead {
            chat_name,
            count,
            expand,
        } => commands::ax_read::cmd_ax_read(commands::ax_read::AxReadOptions {
            chat_name,
            count,
            expand,
            json,
        })?,
        Commands::AxWatch {
            interval,
            hook_cmd,
            webhook_url,
            webhook_header,
            webhook_signing_secret,
            webhook_format,
            hook_chat,
            hook_keyword,
            hook_fail_fast,
        } => commands::ax_watch::cmd_ax_watch(commands::ax_watch::AxWatchOptions {
            interval_secs: interval,
            hook_cmd,
            webhook_url,
            webhook_headers: webhook_header,
            webhook_signing_secret,
            webhook_format: commands::watch::WebhookFormat::from_str_opt(Some(&webhook_format))?,
            hook_chats: hook_chat,
            hook_keywords: hook_keyword,
            fail_fast: hook_fail_fast,
            allow_insecure_webhooks: config.safety.allow_insecure_webhooks,
            min_hook_interval_secs,
            min_webhook_interval_secs,
            hook_timeout_secs,
            webhook_timeout_secs,
            json,
            unattended,
            allow_side_effects: allow_watch_side_effects,
        })?,
        Commands::NotifWatch {
            interval,
            replay_existing,
            durable,
            hook_cmd,
            webhook_url,
            webhook_header,
            webhook_signing_secret,
            webhook_format,
            hook_chat,
            hook_keyword,
            hook_fail_fast,
        } => commands::notif_watch::cmd_notif_watch(commands::notif_watch::NotifWatchOptions {
            interval_secs: interval,
            replay_existing,
            durable,
            hook_cmd,
            webhook_url,
            webhook_headers: webhook_header,
            webhook_signing_secret,
            webhook_format: commands::watch::WebhookFormat::from_str_opt(Some(&webhook_format))?,
            hook_chats: hook_chat,
            hook_keywords: hook_keyword,
            fail_fast: hook_fail_fast,
            allow_insecure_webhooks: config.safety.allow_insecure_webhooks,
            min_hook_interval_secs,
            min_webhook_interval_secs,
            hook_timeout_secs,
            webhook_timeout_secs,
            json,
            unattended,
            allow_side_effects: allow_watch_side_effects,
        })?,
        Commands::Init {
            yes,
            skill,
            allow_chat,
            all_spaces,
        } => commands::init::cmd_init(commands::init::InitOptions {
            yes,
            skill,
            allow_chats: allow_chat,
            all_spaces,
            json,
        })?,
        Commands::AxCapture { chat, out } => {
            commands::ax_capture::cmd_ax_capture(commands::ax_capture::AxCaptureOptions {
                chat: chat.as_deref(),
                out: out.as_deref(),
                json,
            })?
        }
        Commands::Doctor {
            chat,
            ax_only,
            strict,
        } => commands::doctor::cmd_doctor(
            commands::doctor::DoctorOptions {
                json,
                chat: chat.as_deref(),
                ax_only,
                strict,
            },
            &config,
        )?,
    }

    if cli.completion_promise {
        println!("[DONE]");
    }

    Ok(())
}

/// `ax-chats --json`. `limit` and `truncated` appear only with `--limit`.
fn chats_json(
    rows: &[ax_send::ChatListRow],
    limit: Option<u32>,
    truncated: bool,
) -> serde_json::Value {
    let items: Vec<_> = rows
        .iter()
        .map(|r| {
            serde_json::json!({
                "name": r.name,
                "unread": r.unread,
                "members": r.members,
                "time": r.timestamp,
                "preview": r.preview,
            })
        })
        .collect();
    let mut output = serde_json::json!({
        "content_trust": "untrusted_external",
        "untrusted_fields": ["chats[].name", "chats[].preview"],
        "chats": items,
    });
    if let Some(limit) = limit {
        output["limit"] = limit.into();
        output["truncated"] = truncated.into();
    }
    output
}

/// The last line of `ax-chats`.
fn chats_footer(count: usize, limit: Option<u32>, truncated: bool) -> String {
    match limit {
        Some(limit) if truncated => format!(
            "\n{count} chats (only the first {limit} rows were read; more follow, raise --limit to see them)"
        ),
        _ => format!("\n{count} chats"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ax_chats_limit_must_be_a_positive_number() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from(["openkakao-cli", "ax-chats"].iter().chain(args).copied())
        };
        for bad in ["0", "-1", "many", "", "1.5"] {
            assert!(parse(&["--limit", bad]).is_err(), "{bad:?}");
        }
        let cli = parse(&["--unread", "--limit", "20"]).unwrap();
        assert!(matches!(
            cli.command,
            Commands::AxChats {
                unread: true,
                limit: Some(20)
            }
        ));
        let cli = parse(&[]).unwrap();
        assert!(matches!(cli.command, Commands::AxChats { limit: None, .. }));
    }

    #[test]
    fn ax_chats_says_a_limited_list_is_cut_and_keeps_the_plain_json() {
        let rows = [ax_send::ChatListRow {
            name: "Room-A".to_string(),
            unread: 2,
            members: None,
            preview: "Synthetic preview".to_string(),
            timestamp: "어제".to_string(),
            unread_unparsed: false,
        }];
        let plain = serde_json::json!({
            "content_trust": "untrusted_external",
            "untrusted_fields": ["chats[].name", "chats[].preview"],
            "chats": [{"name": "Room-A", "unread": 2, "members": null,
                       "time": "어제", "preview": "Synthetic preview"}],
        });
        assert_eq!(chats_json(&rows, None, false), plain);
        for truncated in [true, false] {
            let json = chats_json(&rows, Some(1), truncated);
            assert_eq!(json["limit"], 1);
            assert_eq!(json["truncated"], truncated);
            assert_eq!(json["chats"], plain["chats"]);
        }
        assert_eq!(chats_footer(1, None, false), "\n1 chats");
        assert_eq!(chats_footer(1, Some(5), false), "\n1 chats");
        assert!(chats_footer(1, Some(5), true).contains("first 5 rows"));
    }
    use crate::commands::watch::{
        build_webhook_signature, parse_webhook_header, validate_webhook_url, watch_hook_matches,
        WatchHookConfig, WatchMessageEvent, WebhookFormat,
    };
    use crate::util::{format_outgoing_message, require_permission, validate_outbound_message};

    #[test]
    fn outgoing_messages_end_with_the_signature_line() {
        assert_eq!(
            format_outgoing_message("hello", Some(util::DEFAULT_SIGNATURE), false),
            "hello\n\n⌞ₛₑₙₜ ᵥᵢₐ ₒₚₑₙₖₐₖₐₒ"
        );
        assert_eq!(
            format_outgoing_message("hello", Some("— 정훈 비서"), false),
            "hello\n\n— 정훈 비서"
        );
    }

    #[test]
    fn outgoing_messages_can_drop_the_signature() {
        assert_eq!(format_outgoing_message("hello", None, false), "hello");
        assert_eq!(format_outgoing_message("hello", Some(" "), false), "hello");
        // The invisible marker ends every message, once.
        let marked = format_outgoing_message("hello", None, true);
        assert_eq!(marked, format!("hello{}", util::WATERMARK));
        assert_eq!(format_outgoing_message(&marked, None, true), marked);
    }

    #[test]
    fn permission_gate_rejects_missing_opt_in() {
        let err = require_permission(false, "non-interactive send", "set the flags").unwrap_err();
        assert!(
            err.to_string().contains("set the flags"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn watch_hook_filters_match_expected_events() {
        let config = WatchHookConfig {
            command: Some("cat".to_string()),
            webhook_url: None,
            webhook_headers: Vec::new(),
            webhook_signing_secret: None,
            webhook_format: WebhookFormat::Raw,
            chat_names: vec!["test".to_string()],
            keywords: vec!["urgent".to_string()],
            fail_fast: false,
            min_hook_interval_secs: 2,
            min_webhook_interval_secs: 2,
            hook_timeout_secs: 20,
            webhook_timeout_secs: 10,
        };
        let event = WatchMessageEvent {
            event_type: "message",
            received_at: "2026-03-08T00:00:00Z".to_string(),
            method: "ax".to_string(),
            chat_id: 42,
            chat_name: "test".to_string(),
            log_id: 7,
            author_id: 9,
            author_nickname: "alice".to_string(),
            message_type: 1,
            message: "urgent: ping me".to_string(),
            attachment: String::new(),
            unread: 0,
        };

        assert!(watch_hook_matches(&config, &event));

        let wrong_chat = WatchMessageEvent {
            chat_name: "other".to_string(),
            ..event.clone()
        };
        assert!(!watch_hook_matches(&config, &wrong_chat));

        let wrong_keyword = WatchMessageEvent {
            message: "casual update".to_string(),
            ..event.clone()
        };
        assert!(!watch_hook_matches(&config, &wrong_keyword));
    }

    #[test]
    fn webhook_header_requires_name_and_value() {
        assert_eq!(
            parse_webhook_header("Authorization: Bearer test").unwrap(),
            ("Authorization".to_string(), "Bearer test".to_string())
        );
        assert!(parse_webhook_header("MissingSeparator").is_err());
        assert!(parse_webhook_header("Header: ").is_err());
    }

    #[test]
    fn webhook_signature_is_stable_for_known_input() {
        let signature = build_webhook_signature("secret", "1700000000", br#"{"ok":true}"#).unwrap();
        assert_eq!(
            signature,
            "sha256=c1afc7c2df3db0690d7d75954610ed1a1d959ce96355ccb8c0a8bc09fd0cfc27"
        );
    }

    #[test]
    fn webhook_url_requires_https_or_loopback_http() {
        assert!(validate_webhook_url("https://example.com/hook", false).is_ok());
        assert!(validate_webhook_url("http://localhost:3000/hook", false).is_ok());
        assert!(validate_webhook_url("http://127.0.0.1:4000/hook", false).is_ok());
        assert!(validate_webhook_url("http://example.com/hook", false).is_err());
        assert!(validate_webhook_url("http://example.com/hook", true).is_ok());
    }

    #[test]
    fn outbound_message_must_not_be_blank() {
        assert!(validate_outbound_message("hello").is_ok());
        assert!(validate_outbound_message("   ").is_err());
    }

    #[test]
    fn local_send_command_parses() {
        let cli = Cli::try_parse_from(["openkakao-cli", "local-send", "나와의 채팅", "hi", "-y"])
            .expect("local-send should parse");
        match cli.command {
            Commands::LocalSend {
                chat_name,
                message,
                yes,
                dry_run,
            } => {
                assert_eq!(chat_name, "나와의 채팅");
                assert_eq!(message, "hi");
                assert!(yes);
                assert!(!dry_run);
            }
            other => panic!("expected local-send, got {other:?}"),
        }
    }

    #[test]
    fn local_reply_and_edit_commands_parse() {
        let cli = Cli::try_parse_from([
            "openkakao-cli",
            "local-reply",
            "나와의 채팅",
            "답장",
            "--match",
            "원문",
            "--dry-run",
        ])
        .expect("local-reply --match should parse");
        match cli.command {
            Commands::LocalReply {
                to_last,
                match_text,
                dry_run,
                ..
            } => {
                assert!(!to_last);
                assert_eq!(match_text.as_deref(), Some("원문"));
                assert!(dry_run);
            }
            other => panic!("expected local-reply, got {other:?}"),
        }
        // One of --to-last / --match is required, and they conflict.
        assert!(Cli::try_parse_from(["openkakao-cli", "local-reply", "c", "m"]).is_err());
        assert!(Cli::try_parse_from([
            "openkakao-cli",
            "local-reply",
            "c",
            "m",
            "--to-last",
            "--match",
            "x"
        ])
        .is_err());
        let cli = Cli::try_parse_from([
            "openkakao-cli",
            "local-edit",
            "c",
            "--match",
            "old",
            "new",
            "-y",
        ])
        .expect("local-edit should parse");
        match cli.command {
            Commands::LocalEdit { old, new, yes, .. } => {
                assert_eq!((old.as_str(), new.as_str()), ("old", "new"));
                assert!(yes);
            }
            other => panic!("expected local-edit, got {other:?}"),
        }
    }

    #[test]
    fn local_send_photo_command_parses() {
        let cli = Cli::try_parse_from([
            "openkakao-cli",
            "local-send-photo",
            "Family",
            "/tmp/photo.jpg",
            "--dry-run",
        ])
        .expect("local-send-photo should parse");
        match cli.command {
            Commands::LocalSendPhoto {
                chat_name,
                file,
                yes,
                dry_run,
            } => {
                assert_eq!(chat_name, "Family");
                assert_eq!(file, "/tmp/photo.jpg");
                assert!(!yes);
                assert!(dry_run);
            }
            other => panic!("expected local-send-photo, got {other:?}"),
        }
    }

    #[test]
    fn safe_send_approve_command_parses_without_a_noninteractive_bypass() {
        let cli = Cli::try_parse_from(["openkakao-cli", "safe-send", "approve", "intent-123"])
            .expect("safe-send approve should parse");
        match cli.command {
            Commands::SafeSend {
                action: SafeSendAction::Approve { intent_id },
            } => assert_eq!(intent_id, "intent-123"),
            other => panic!("expected safe-send approve, got {other:?}"),
        }
    }

    #[test]
    fn safe_send_cancel_command_parses() {
        let cli = Cli::try_parse_from([
            "openkakao-cli",
            "safe-send",
            "cancel",
            "intent-123",
            "--yes",
        ])
        .expect("safe-send cancel should parse");
        match cli.command {
            Commands::SafeSend {
                action: SafeSendAction::Cancel { intent_id, yes },
            } => {
                assert_eq!(intent_id, "intent-123");
                assert!(yes);
            }
            other => panic!("expected safe-send cancel, got {other:?}"),
        }
    }

    #[test]
    fn ax_watch_command_parses() {
        let cli = Cli::try_parse_from([
            "openkakao-cli",
            "ax-watch",
            "--interval",
            "5",
            "--hook-keyword",
            "긴급",
            "--hook-chat",
            "정훈",
        ])
        .expect("ax-watch should parse");
        match cli.command {
            Commands::AxWatch {
                interval,
                hook_keyword,
                hook_chat,
                ..
            } => {
                assert_eq!(interval, 5);
                assert_eq!(hook_keyword, vec!["긴급".to_string()]);
                assert_eq!(hook_chat, vec!["정훈".to_string()]);
            }
            other => panic!("expected ax-watch, got {other:?}"),
        }
    }

    #[test]
    fn notif_watch_command_parses() {
        let cli = Cli::try_parse_from([
            "openkakao-cli",
            "notif-watch",
            "--interval",
            "5",
            "--replay-existing",
            "--durable",
            "--hook-keyword",
            "긴급",
            "--hook-chat",
            "정훈",
        ])
        .expect("notif-watch should parse");
        match cli.command {
            Commands::NotifWatch {
                interval,
                replay_existing,
                durable,
                hook_keyword,
                hook_chat,
                ..
            } => {
                assert_eq!(interval, 5);
                assert!(replay_existing);
                assert!(durable);
                assert_eq!(hook_keyword, vec!["긴급".to_string()]);
                assert_eq!(hook_chat, vec!["정훈".to_string()]);
            }
            other => panic!("expected notif-watch, got {other:?}"),
        }
    }

    #[test]
    fn ax_send_disabled_by_default() {
        let config = crate::config::OpenKakaoConfig::default();
        assert!(!config.safety.allow_ax_send);
        assert!(require_ax_send(&config).is_err());
    }

    #[test]
    fn ax_send_enabled_when_configured() {
        let mut config = crate::config::OpenKakaoConfig::default();
        config.safety.allow_ax_send = true;
        assert!(require_ax_send(&config).is_ok());
    }
}

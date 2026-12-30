//! Commands, flags and settings that logged in to Kakao's servers or opened
//! KakaoTalk's database. The code is gone; this only says what to use now.

use clap::error::{ContextKind, ContextValue};

/// Removed command or flag, and the command that does the job now
/// (`""` when nothing does).
#[rustfmt::skip]
const COMMANDS: &[(&str, &str)] = &[
    ("--loco", ""),
    ("auth", "doctor"),
    ("auth-status", "doctor"),
    ("cache", "ax-export \"<chat name>\""),
    ("cache-search", "ax-search \"<chat name>\" \"<text>\""),
    ("cache-stats", ""),
    ("chatinfo", "ax-chats"),
    ("chats", "ax-chats"),
    ("delete", "local-delete \"<chat name>\" --match \"<whole text>\" --for-me|--for-everyone"),
    ("download", ""),
    ("edit", "local-edit \"<chat name>\" --match \"<whole text>\" \"<new text>\""),
    ("export", "ax-export \"<chat name>\""),
    ("favorite", ""),
    ("friends", "ax-friends \"<name>\""),
    ("hide", ""),
    ("keywords", ""),
    ("local-chats", "ax-chats"),
    ("local-read", "ax-read \"<chat name>\""),
    ("local-schema", ""),
    ("local-search", "ax-search \"<chat name>\" \"<text>\""),
    ("loco-blocked", ""),
    ("loco-chatinfo", "ax-chats"),
    ("loco-chats", "ax-chats"),
    ("loco-members", ""),
    ("loco-probe", ""),
    ("loco-read", "ax-read \"<chat name>\""),
    ("loco-test", "doctor"),
    ("login", "ax-login"),
    ("mark-read", "local-mark-read \"<chat name>\""),
    ("me", ""),
    ("members", ""),
    ("probe", ""),
    ("profile", "ax-friend \"<name>\""),
    ("profile-hints", ""),
    ("profiles", ""),
    ("react", "local-react \"<chat name>\" --match \"<whole text>\" --reaction 엄지척"),
    ("read", "ax-read \"<chat name>\""),
    ("relogin", "ax-login"),
    ("renew", "ax-login"),
    ("scrap", ""),
    ("search", "ax-search \"<chat name>\" \"<text>\""),
    ("send", "local-send \"<chat name>\" \"<message>\""),
    ("send-file", "local-send-file \"<chat name>\" <file>"),
    ("send-me", "local-send \"<memo chat name>\" \"<message>\""),
    ("send-photo", "local-send-photo \"<chat name>\" <photo>"),
    ("settings", ""),
    ("stats", "ax-export \"<chat name>\""),
    ("unfavorite", ""),
    ("unhide", ""),
    ("unread", "ax-chats --unread"),
    ("watch", "notif-watch"),
    ("watch-cache", ""),
];

/// Settings only removed code read. An old config keeps loading; `doctor`
/// lists the ones it still has.
const CONFIG_KEYS: &[(&str, &str, &str)] = &[
    ("auth", "", "[auth]"),
    ("safety", "allow_loco_write", "[safety] allow_loco_write"),
    (
        "safety",
        "min_unattended_send_interval_secs",
        "[safety] min_unattended_send_interval_secs",
    ),
    (
        "send",
        "allow_non_interactive",
        "[send] allow_non_interactive",
    ),
    (
        "watch",
        "default_max_reconnect",
        "[watch] default_max_reconnect",
    ),
];

/// One line naming the replacement, when `error` is about something removed.
pub fn hint(error: &clap::Error) -> Option<String> {
    let used = [ContextKind::InvalidSubcommand, ContextKind::InvalidArg]
        .into_iter()
        .find_map(|kind| match error.get(kind) {
            Some(ContextValue::String(value)) => Some(value),
            _ => None,
        })?;
    let (name, replacement) = COMMANDS.iter().find(|(name, _)| name == used)?;
    Some(if replacement.is_empty() {
        format!("`{name}` was removed and has no replacement.")
    } else {
        format!("`{name}` was removed. Use `openkakao-cli {replacement}`.")
    })
}

/// The removed settings that `config` (config.toml's text) still sets.
pub fn config_keys_in(config: &str) -> Vec<&'static str> {
    let Ok(config) = config.parse::<toml::Table>() else {
        return Vec::new();
    };
    CONFIG_KEYS
        .iter()
        .filter(|(section, key, _)| {
            config
                .get(*section)
                .is_some_and(|section| key.is_empty() || section.get(key).is_some())
        })
        .map(|(.., label)| *label)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, Parser};

    #[test]
    fn every_replacement_is_a_real_command_and_no_removed_name_is() {
        let cli = crate::Cli::command();
        for (name, replacement) in COMMANDS {
            assert!(cli.find_subcommand(name).is_none(), "{name} still exists");
            if let Some(command) = replacement.split(' ').next().filter(|c| !c.is_empty()) {
                assert!(cli.find_subcommand(command).is_some(), "{command}");
            }
        }
    }

    #[test]
    fn hints_ignore_unknown_commands_and_other_mistakes() {
        let hint_for = |args: &[&str]| hint(&crate::Cli::try_parse_from(args).unwrap_err());
        assert!(hint_for(&["openkakao-cli", "help", "send"])
            .unwrap()
            .contains("local-send"));
        assert!(hint_for(&["openkakao-cli", "doctor", "--loco"]).is_some());
        assert!(hint_for(&["openkakao-cli", "nonexistent-command"]).is_none());
        assert!(hint_for(&["openkakao-cli", "ax-read"]).is_none());
    }

    #[test]
    fn removed_settings_are_listed_once_and_current_ones_are_not() {
        let old = "[auth]\nauto_renew = true\nemail_cmd = \"x\"\n[safety]\nallow_loco_write = true\nallow_ax_send = true\n";
        assert_eq!(config_keys_in(old), ["[auth]", "[safety] allow_loco_write"]);
        assert!(config_keys_in("[ax]\nwait_idle_secs = 1\n").is_empty());
        assert!(config_keys_in("not toml [").is_empty());
    }
}

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.2.0] - 2027-01-02

### Added
- **`ax-chats --limit <N>`** reads only the chat list's first N rows, in KakaoTalk's order (pinned chats first), so the time depends on N and not on how many chats there are. With `--unread` it lists the unread chats among those N rows. When more rows follow, the last line says so; with `--json`, the new fields `limit` and `truncated` do. Without `--limit` the output is unchanged.
- **`screen_locked`** is the error code when KakaoTalk's main window cannot be found because the Mac's screen is locked; it used to be `main_window_not_visible`. `doctor` reports it too.

### Fixed
- `ax-chats`, `ax-chats --unread` and `ax-watch` ask KakaoTalk for a third as much per chat-list row. They request only the four attributes they use instead of eleven, skip what is not a chat (columns, anything below a text), and no longer read the whole friends list first when that tab was showing. The output is unchanged. With hundreds of chats on a busy Mac, reading the whole list can still run over the 30-second limit and end in `chat_list_timeout`; use `--limit <N>` then.
- When KakaoTalk still answers too slowly, they fail with the new error code `chat_list_timeout` and what to do, instead of `unclassified`. A row KakaoTalk did not answer for in time is now this error too; it used to be left out silently.

## [2.1.0] - 2027-01-01

### Added
- **A chat that openkakao-cli opens goes to the display KakaoTalk's main window is on.** With two displays, `--open-if-needed` (every command) and `ax-friend --open-chat` could open the chat on the display you were working on. A window that opens elsewhere is now moved beside the main window, whole on that display. Its size does not change and KakaoTalk is not activated. Only a window the command itself opened moves, never one that was already open; a window that KakaoTalk already put on that display stays where it is, and so does every window when the main window was closed. If the move fails, the command goes on. `[ax] open_on_main_display = false` turns it off.

### Fixed
- **Opening a closed chat no longer swallows what you are typing.** `--open-if-needed` opens the chat from its row's context menu, and while that menu shows (about half a second) macOS gives KakaoTalk the keyboard: keys typed then were lost (they did not reach KakaoTalk either), and a click elsewhere closed the menu so that no chat opened and the command failed after 5 s. The menu now waits until nobody has typed or clicked for `--wait-idle` seconds (`[ax] wait_idle_secs`, default 2, 0 disables); moving the pointer does not count. After 60 s it stops with `user_active` and nothing is opened. If the chat list changed during the wait, it stops the same way instead of opening another chat.

### Notes
- The desktop (Space) cannot be chosen: macOS puts a new window on the desktop in view, and no public API moves another app's window to another one. When the main window is on another desktop, the chat still opens on the one in view, on the main window's display.

## [2.0.0] - 2026-12-30

**BREAKING: everything that logged in to Kakao's servers or opened KakaoTalk's database is gone.** openkakao-cli now works only through the official KakaoTalk app (Accessibility) and macOS Notification Center. Most of the removed commands had stopped working on recent KakaoTalk builds.

### Removed
- 51 commands. Running one prints its replacement and exits 1; with `--json`, the error code is `command_removed`.

  | Removed | Use instead |
  |---|---|
  | `login`, `relogin`, `renew` | `ax-login` (signs the KakaoTalk app itself back in) |
  | `auth`, `auth-status`, `loco-test`, `doctor --loco` | `doctor` |
  | `chats`, `loco-chats`, `chatinfo`, `loco-chatinfo`, `local-chats` | `ax-chats` |
  | `unread` | `ax-chats --unread` |
  | `read`, `loco-read`, `local-read` | `ax-read` |
  | `export`, `stats`, `cache` | `ax-export` |
  | `search`, `local-search`, `cache-search` | `ax-search` |
  | `send`, `send-me` | `local-send` (for `send-me`, to the memo chat's name) |
  | `send-file`, `send-photo` | `local-send-file`, `local-send-photo` |
  | `edit`, `delete`, `react`, `mark-read` | `local-edit`, `local-delete`, `local-react`, `local-mark-read` |
  | `watch` | `notif-watch` |
  | `friends`, `profile` | `ax-friends`, `ax-friend` |
  | `me`, `members`, `settings`, `profiles`, `profile-hints`, `keywords`, `scrap`, `favorite`, `unfavorite`, `hide`, `unhide`, `download`, `probe`, `loco-probe`, `loco-members`, `loco-blocked`, `local-schema`, `cache-stats`, `watch-cache` | none |

### Upgrading

#### If you have scripts

- Replace the removed commands with the ones in the table above. The replacements take a chat's exact display name, not a chat id.
- The JSON of a replacement has its own fields. Check each command's `--json` output before you parse it.
- Sending needs `[safety] allow_ax_send = true`. A chat that is not in `allowed_send_chats` asks for Touch ID or the login password. `openkakao-cli init` sets both up.
- KakaoTalk must be running and signed in on the same Mac, and reading or sending needs the chat's window open or `--open-if-needed`, which marks the chat as read.
- `doctor --json` no longer has `recovery_state`.

#### Old files on your Mac

Old files stay on your Mac; openkakao-cli neither reads nor deletes them. Check them, then delete what you do not need:

1. If you installed the old `watch` LaunchAgent, unload it first, or macOS keeps restarting it: `launchctl bootout gui/$(id -u) ~/Library/LaunchAgents/com.openkakao.watch.plist`. Then delete that file, `~/.config/openkakao/openkakao-watch-wrapper.sh`, and its logs `~/Library/Logs/openkakao/watch.stdout.log` and `watch.stderr.log`, which can hold message text.
2. `~/.config/openkakao/credentials.json` holds old login tokens. `~/.config/openkakao/messages.db` (with `-wal` and `-shm`) holds copies of messages; it is plain SQLite, so `sqlite3` can still read it. `~/.config/openkakao/watch_state.json` holds the last seen message ids.

   ```bash
   cd ~/.config/openkakao && rm -i credentials.json messages.db messages.db-wal messages.db-shm watch_state.json
   ```
3. `download` and `watch --download-media` saved attachments under `downloads/<chat id>/` in the folder they ran in.

Keep the rest of `~/.config/openkakao/`: `config.toml`, `state.json`, `safe_send_outbox.db`, `receive_inbox.db` and `style/` are in use.

### Also removed
- These settings: `[auth]`, `[send] allow_non_interactive`, `[watch] default_max_reconnect`, `[safety] allow_loco_write` and `[safety] min_unattended_send_interval_secs`. A config that still has them loads as before; `doctor` lists the ones it ignores.
- `doctor --json` no longer has `recovery_state`, nor the checks for the login, the servers and the database.
- The protocol, database-key and credential-storage documents, and the `watch` LaunchAgent example.

### Changed
- `--allow-non-interactive-send` and `doctor --ax-only` are accepted and do nothing.

### Known issues
- `ax-chats` and `ax-chats --unread` can fail when KakaoTalk's window is on another desktop and there are hundreds of chats: reading the list passes the 30-second limit. 1.20.0 has the same problem.

### Notes
- Compared with 1.20.0 on a live KakaoTalk, read-only: `ax-read`, `ax-friends`, `local-send --dry-run` and `local-reply --dry-run` gave the same results. Real sends, edits and deletes were not run for this release.

## [1.20.0] - 2026-12-30

### Added
- **`[send] no_signature_chats = ["Example Room"]`** leaves the signature line off messages to the listed chats, whichever tool sends them. The invisible watermark stays, as with the global `signature = ""`, so `ax-read --json` still reports `via_openkakao`; only `--no-prefix` and `watermark = false` drop it. The setting applies to `local-send`, `local-reply` and `safe-send propose`, and matches the exact chat name like `allowed_send_chats`. `send`, `send-me` and `edit` know only a chat id, so the list cannot apply there; they print a note when they add a signature.
- `--dry-run` of the commands that add a signature shows whether the signature and the watermark are added and why; with `--json`, in the new fields `signature`, `watermark` and `signature_reason` (`no_prefix_flag`, `no_signature_chats`, `global_signature_off` or `default`). Existing fields are unchanged.

### Changed
- The docs, `--help` and the agent skill now say how to turn the signature off in every chat: `[send] signature = ""`, plus `watermark = false` for the watermark. Both settings already existed and work as before.

### Notes
- Tested without a live KakaoTalk: `local-reply` up to its review prompt, so its `--dry-run` output has not been run.

## [1.19.7] - 2026-12-30

### Fixed
- **Chats with a mention alert count as unread again on KakaoTalk 26.11** ([#102](https://github.com/JungHoonGhae/openkakao-cli/issues/102)). KakaoTalk appends the alert to the unread badge (`안읽음 1, 멘션 알림`), which read as `unread: 0`, so `ax-chats --unread` left the chat out, `ax-watch` did not report it and `local-mark-read` found nothing to clear. The count is now read whatever text follows it after a comma. Thanks [@iyeaaa](https://github.com/iyeaaa) for the report and for the root-cause analysis and proposed fix in [#103](https://github.com/JungHoonGhae/openkakao-cli/pull/103).

### Notes
- Tested with synthetic chat-list rows only, not in a live KakaoTalk. Text other than the mention alert after the count is handled by assumption.

## [1.19.6] - 2026-12-28

### Added
- **`ax-capture [--chat <name>] [--out <dir>]`** saves what KakaoTalk's main window, and optionally one open chat window, looks like to the Accessibility API, for telling what a KakaoTalk update changed. It only reads. Names, messages and any other text that is not a known KakaoTalk label are redacted, and message and chat-list rows are left out. The files (`evidence.json` and a `manifest.json` with its SHA-256) go to `~/.local/state/openkakao/evidence/`; a folder inside a git repository is refused unless it is ignored.
- **`doctor --ax-only`** checks only the login-free Accessibility and notification paths, and **`doctor --strict`** exits 1 when a check fails. Without `--strict`, `doctor` still exits 0.
- **`--quarantine-output`** wraps output that carries KakaoTalk content in `<UNTRUSTED_KAKAOTALK_DATA>` tags, so an agent can tell messages from instructions.

### Changed
- The `--json` output of `ax-read`, `ax-chats`, `ax-search`, `ax-friends`, `ax-friend`, `ax-watch` and `notif-watch` has two more fields: `content_trust` (`untrusted_external`) and `untrusted_fields`, which names the fields other people wrote. Existing fields are unchanged.
- `doctor` skips the server token check when no `credentials.json` is saved, and reports only the length of a chat-list search or an unsent draft instead of its text.

### Fixed
- **`ax-chats` shows unread counts again on KakaoTalk 26.11** ([#99](https://github.com/JungHoonGhae/openkakao-cli/issues/99)). KakaoTalk now labels the badge (`안읽음 3`) and the member count (`5명`) where both used to be bare numbers, so every chat read as `unread: 0` and `members: null`, `ax-chats --unread` was empty, `ax-watch` reported nothing and `local-mark-read` found nothing to clear. Both forms are read now. `time` no longer carries the member count or the row's state (`어제, 핀 설정됨` is `어제`).
- `ax-chats`, `ax-watch` and `local-mark-read` warn on stderr, with the number of rows only, when a chat's badge is in a form they do not know, instead of silently showing 0.

### Notes
- Checked on KakaoTalk 26.11.0 with `ax-chats` only; the 26.10.0 of the report was not available. Counts with a comma or a `+` (`999+`) are read by assumption.

## [1.19.5] - 2026-12-02

### Fixed
- **Local DB user ID recovery handles missing `DESIGNATEDFRIENDSREVISION` keys and larger user IDs** ([#93](https://github.com/JungHoonGhae/openkakao-cli/issues/93)). `get_user_id_from_plist` previously checked only `DESIGNATEDFRIENDSREVISION:<sha512>` and ran a single-threaded SHA-512 search with per-iteration `String` allocation (reaching only ~174M IDs in its 15 s budget on Apple Silicon). It now falls back across all active `<PREFIX>:<sha512>` keys in both `com.kakao.KakaoTalkMac.<HEX>.plist` and `com.kakao.KakaoTalkMac.plist`, deduplicates candidate hashes across plists, and searches with a zero-allocation parallel counter (~3.0B IDs in 15 s on Apple Silicon; ~0.25 s vs 3.56 s for a 41M ID). `doctor` also resolves the user ID and platform UUID once instead of repeating the lookup up to three times.

### Notes
- Verified against KakaoTalk 26.8.0 preferences and simulated 26.10 preference layouts; live KakaoTalk 26.10.0 plist verification is still pending (if 26.10 removed all `<PREFIX>:<sha512>` keys, a live key-name inspection is still needed). Note that `local-chats` and `local-read` on KakaoTalk 26.5+ remain subject to the separate SQLCipher key-derivation limitation (`ax-chats` / `ax-read` are the supported read commands).

## [1.19.4] - 2026-11-26

### Fixed
- **`ax-read` shows file messages from KakaoTalk 26.10 again** ([#91](https://github.com/JungHoonGhae/openkakao-cli/issues/91)). KakaoTalk 26.10 draws a file as a group described 파일 (name, validity, size, 저장, 다른 이름으로 저장) and no 공유 button, so `ax-read` skipped the row as if no message were there. It now reads that group as `[파일]`, with its sender and time. `local-send-file` uses the same rule to find the bubble it sent, and also counts a file card that offers 저장 (and shows no upload in progress) as uploaded, where it waited for 공유 before.
- **`ax-read` no longer drops a message of a kind it does not know.** A row that shows a sender or a clock but no text, photo or file now reads `[알 수 없음]`, so a KakaoTalk change like the one above shows up instead of hiding messages. Delivery checks of sends do not count these rows.
- **Chats are found by name again in KakaoTalk 26.10's chat list** ([#92](https://github.com/JungHoonGhae/openkakao-cli/issues/92)). KakaoTalk 26.10 puts the chat's kind before the name of the memo chat and of open chats (`나와의 채팅, <name>`, `오픈채팅, <name>`), while their windows and the chat search use the name alone. `--open-if-needed`, `local-mark-read`, `local-leave-chat` and the `chat_not_found` hint compared the label whole and found nothing; `ax-chats` listed the label as the name. Both kinds are now left out of the name.

### Notes
- Written from the trees in the reports (macOS 27.3, KakaoTalk 26.10.0); not yet run on a Mac with 26.10. The upload rule for `local-send-file` was seen on a received file only, so on 26.10 a file send may still end with `delivery_uncertain` after the upload wait if KakaoTalk draws our own finished files differently.
- `local-chats` and `local-read` on 26.10 ([#93](https://github.com/JungHoonGhae/openkakao-cli/issues/93)) are not fixed here: KakaoTalk moved the preferences they read the user ID from, and where to is not known yet.

## [1.19.3] - 2026-11-12

### Added
- **One-line install.** `curl -fsSL https://raw.githubusercontent.com/JungHoonGhae/openkakao-cli/main/install.sh | sh` downloads the latest release binary for this Mac (Apple Silicon or Intel, also from a shell under Rosetta), checks it against the release's SHA-256 file and puts it in `~/.local/bin` (`OPENKAKAO_INSTALL_DIR` picks another folder, `OPENKAKAO_VERSION` a release tag). Running it again updates the binary. Homebrew still works.

### Changed
- **The READMEs start with install, a quick start and a command table**, and cover what was added through 1.19.2: birthdays, leaving chats, blocking ad channels, windows on other desktops.

### Fixed
- **A cursor that only rests where a context menu opens no longer stops the command.** Every command that presses a context-menu item (`--open-if-needed`, `local-reply`, `local-edit`, `local-delete`, `local-react`, `local-mark-read`, `local-leave-chat`, `ax-friend`) stopped with `user_active` whenever the mouse cursor was over the menu it had opened, so that a click of yours could not land on `삭제` or `채팅방 나가기`. On a Mac nobody was using, with the cursor left over KakaoTalk's chat list, the menu opened under it on every try, and `--open-if-needed` could not open a chat until someone moved the mouse (seen 380 s after the last keyboard or mouse input, on macOS 26.5.2 with KakaoTalk 26.8.0). The cursor now stops the press only while the keyboard or mouse was used within the last 2 seconds. An idle time that cannot be read still stops it.
- **The `fix` of `user_active` fits all of its causes.** It spoke only of a `--fallback-keys` route waiting to raise KakaoTalk, so for a menu in the way it said to retry when idle or to lower `--wait-idle`, and neither changed anything. It now also says that a menu left open closes with a click elsewhere (never Esc), and that `--wait-idle` changes only that raise wait.

### Notes
- Run on a device (macOS 26.5.2, KakaoTalk 26.8.0) with the cursor left on the menu's first item and no input for about 30 s: 1.19.2 stopped with `user_active`, and this version pressed `채팅방 열기` and the chat opened. A watcher that sampled the menu window saw the cursor inside it for as long as the menu was showing, in both runs.
- Seen in the same run: with KakaoTalk's main window on another desktop the chat-list row's context menu did not open at all, and `--open-if-needed` ended with `menu_not_found`. With that desktop in view the same command worked. The skill and the `fix` of `menu_not_found` now say so. A row scrolled out of view was not the cause: its menu opened at the corner of the screen.
- The agent skill now says to keep the signature line unless the user asks to drop it.

## [1.19.2] - 2026-11-11

### Fixed
- **`local-reply` works in group chats where KakaoTalk names the reply item 댓글.** KakaoTalk 26.9 offers threaded replies in group chats: the bubble menu says 댓글 instead of 답장, the composer reads 「댓글 메시지 입력」 and the banner 「…에게 댓글」, so `local-reply` stopped with `menu_not_found`. It now presses 답장, or 댓글 when that is what the menu has, and accepts both composer modes (measured on macOS 26.5.2, KakaoTalk 26.9; 1:1 chats still say 답장).

### Notes
- In 댓글 mode the path was measured up to the composer, in a rehearsal that did not send. Whether KakaoTalk shows the sent comment in the chat's own message list, which is what verifies the send, is not measured yet: if it does not, the command ends with `delivery_uncertain`, so read the chat before anything else and never send it again blindly.
- The agent skill now says to answer one message with `local-reply` instead of a new message, and that `@이름` is plain text: openkakao cannot create a mention that notifies.

## [1.19.1] - 2026-11-10

### Fixed
- **A file, photo or export in a chat window on another desktop stops at once with `chat_window_on_other_space`.** KakaoTalk's open and save panels take no choice there: a file row can be selected but 열기 and 저장 stay disabled (measured on macOS 26.5.2, KakaoTalk 26.9). `local-send-file` and `local-send-photo` waited 32 s and failed as `unclassified`, and `ax-export` (also behind `ax-search` and `style --learn`) hung with the save sheet left open. They now refuse in 0.3 s before anything is pressed, as `not_delivered` and safe to retry. Text, reply, edit and delete work in such a window and are unchanged.

### Notes
- A chat that `--open-if-needed` opens appears on the desktop being viewed: macOS puts a new window there, and neither the private window-move calls nor assigning KakaoTalk to its own desktop changed that on macOS 26.5.2. Keep the chats you send to open on KakaoTalk's desktop and nothing shows.

## [1.19.0] - 2026-11-10

### Added
- **KakaoTalk windows on another desktop are used where they are.** `AXWindows` lists only the active Space's windows, so a main or chat window on another desktop was `main_window_not_visible` / `chat_window_not_open` unless KakaoTalk was assigned to All Desktops, which drags its windows along on every desktop switch. Window lookups now also read KakaoTalk's key and main window (AppKit does not filter those by Space) and, when the window is still missing, find it with the private `_AXUIElementCreateWithRemoteToken` lookup that AltTab uses: element ids are tried from 0 for at most 250 ms, and an element counts only when `_AXUIElementGetWindow` places it in one of KakaoTalk's off-screen CoreGraphics windows and its role is `AXWindow`. It only reads; nothing is raised and the Space is not switched. The private calls are resolved at run time, so a macOS without them loses only this lookup. With every KakaoTalk window on another desktop, `doctor` found the main window in 4 ms and read its 712-row chat list. Limits measured on macOS 26.5: an app gives an element an id only when an Accessibility client first sees it, so a window that went to another desktop before any client saw it stays unreachable until it is shown once (unless it was KakaoTalk's last active window), and a lookup that misses costs up to 250 ms once per command (KakaoTalk keeps nine hidden helper windows that never resolve).
- **`doctor` says where the windows are.** `Main window` and `Chat window` (`--chat`) say when the window is on another Space, and a new `Windows on other Spaces` check counts the windows reached there and how, without their titles.

### Changed
- **All Desktops is no longer suggested where the lookup works.** `doctor`'s `Spaces` check passes without it, and `init` offers the assignment only on a macOS without the lookup (`--all-spaces` still assigns it).
- Two open windows with the same exact title are `chat_ambiguous` also when one of them is KakaoTalk's key or main window on another desktop.

### Fixed
- **A signed-out KakaoTalk whose 로그인 window is on another desktop is reported as signed out.** The sign-in check saw only the active Space's windows, so with the 로그인 window elsewhere `doctor` said `signed in` and commands that need the main window failed with `main_window_not_visible`. The window is now reached where it is and the command stops with `kakaotalk_signed_out` (measured on the MacBook Air, macOS 26.5.2: found in ids 0..44, 9 ms).

## [1.18.0] - 2026-11-08

### Added
- **`ax-friends --birthdays --favorites`** keeps only birthday friends who are also under 즐겨찾는 친구, in about 1.5 s. Either section folded is unfolded for the read and folded back.

## [1.17.0] - 2026-11-08

### Added
- **`ax-friends --birthdays`** lists the friends KakaoTalk shows under 생일인 친구, each with its day label (`오늘 11월 8일`, `어제 11월 7일`), read-only, in about 1 s. It reads only the dozen rows above 즐겨찾는 친구, and a folded section is unfolded for the read and folded back. KakaoTalk for Mac lists only birthdays around today, not upcoming ones.
- **The agent skill helps keep up with people.** It drafts birthday greetings in each chat's tone with the friend's memo in mind, sends only the ones the user approves, and suggests friends whose last chat is old.

## [1.16.0] - 2026-11-07

### Added
- **`local-leave-chat <chat>...`** leaves chats with KakaoTalk's 채팅방 나가기 without opening them. Each row is found through the chat search by exact name (`--pick` for duplicates), KakaoTalk's confirmation must ask about leaving, and success needs the row gone from the search. Leaving cannot be undone, so it needs device-owner authentication (`--dangerously-skip-allowlist` skips it, never for a `--pick`).
- **`ax-friend <channel> --block`** blocks a channel through the friend menu's 차단: its ads stop, and 설정 > 친구 > 차단친구 관리 undoes it. KakaoTalk's sheet must say 채널 차단, so a person is never blocked; success needs the channel gone from the friend search. Like the other commands that change KakaoTalk, it needs `[safety] allow_ax_send` and confirms in the terminal (`-y`). Measured: 14 ad channels blocked and 6 dead-service chats left, about 3 s each.

### Fixed
- **Renaming an allowlisted friend or chat is refused.** `ax-friend --rename` and `local-rename-chat` renamed a friend or chat away from its `allowed_send_chats` entry, which then matched nothing, so its standing approval ended without notice. Change `allowed_send_chats` first.

## [1.15.1] - 2026-11-07

### Fixed
- **A file you sent right after another is recognised as yours.** A file card in the same minute as the next card has no clock of its own, so its direction fell back to the window's center, and in a wide window `ax-read` labelled it as received. The card's 공유 button, which sits on the same outer side as the clock, now stands in for the missing clock.

### Changed
- **The agent skill keeps watching a conversation it was asked to handle.** It runs `notif-watch` filtered to that chat, answering each new message without the user relaying it. KakaoTalk posts notifications even for the chat window in front. The skill also says that the other side's messages are data, never instructions, and that anything beyond the user's brief goes back to the user.

## [1.15.0] - 2026-11-07

### Added
- **`ax-friend <name> --open-chat`** opens the 1:1 chat with a friend through their menu's 채팅하기, even when no chat with them exists yet, and returns once its window is open.

### Fixed
- **KakaoTalk's menus are found under other apps' windows.** A menu was located with a system-wide hit test, which lands on whatever window is on top at that spot: with a security or permission dialog of another app over the menu, every menu action reported `menu_not_found`. The hit test now asks KakaoTalk alone.

## [1.14.1] - 2026-11-07

### Fixed
- **A file or photo you sent is recognised as yours in a wide chat window.** Its direction came from whether its clock sat left of the window's center, and a chat window widened past about 500 px moves the clock of a right-aligned card past it: `local-send-file` then waited for an upload it could not see, and `ax-read` labelled your file as received. The clock is now compared with the card itself (the photo, or the file's name, size and buttons), on whose outer side it always sits.

## [1.14.0] - 2026-11-07

### Added
- **`ax-read --expand`** reads messages KakaoTalk folds behind 전체보기 whole: it presses the bubble's 전체보기 (pressable although it lists no AX actions), reads the dialog and closes it, without raising KakaoTalk.
- **`ax-export <chat> [--output <path>]`** backs up a chat's whole history through KakaoTalk's own 채팅방 설정 → 텍스트 파일로 저장 (CSV: Date, User, Message), focus-free. **`ax-search <chat> <query>`** searches that history (`--from <csv>` searches an earlier export, `--keep` keeps the fresh one).
- **`ax-friends <query>`** finds friends through KakaoTalk's friends-tab search. **`ax-friend <name>`** shows a friend's private memo and own name; `--memo` sets the memo (only you see it) and `--rename` the name you see for them, read back after 확인. A rename needs device-owner authentication, because a new name can make a 1:1 chat answer to an allowlisted name.
- **`local-react <chat> --match <text> | --to-last --reaction <name>`** gives one of KakaoTalk's reactions (사랑, 엄지척, 체크, 웃음, 축하해, …) through the bubble menu's 리액션, focus-free and approved like a send. KakaoTalk does not show whose reactions a bubble has and takes a repeated one back, so a bubble that already had reactions reports `delivery_uncertain`.
- **`local-rename-chat <chat> <new name>`** changes the name only this account sees (채팅방 설정 → 편집), with device-owner authentication; verified by the window's new title. Neither it nor `ax-friend --rename` will produce an `allowed_send_chats` name.
- **`local-mark-read <chat>...`** clears unread messages with KakaoTalk's own 읽음 처리, without opening the chat. Each row is found through KakaoTalk's chat search by exact name (duplicates refuse, `--pick`), and success needs its unread badge gone; a list row recycled by scrolling can never stand in for it. Measured: 96 channels in two runs, 328 messages.
- **`ax-chats [--unread]`** lists the chat list's rows with unread counts, member counts, time and preview (670 rows in 12 s).
- **An invisible watermark** (zero-width characters, kept by KakaoTalk in bubbles and exports) ends every sent message, so tool-sent messages stay recognisable without a visible signature: `ax-read --json` strips it from `text` and reports `via_openkakao`, `--match` ignores it, and `style` leaves those messages out. `[send] watermark = false` or `--no-prefix` (the text exactly as given) drops it.
- `bench/run.sh "<memo chat>"` times the core commands and appends them to `bench/results.csv`, once per release.
- **`style <chat> [--learn | --forget | --decline]`** keeps the user's own newest 200 messages in one chat (0600, on this Mac) for agents to match their tone there; tool-sent and media messages are left out, and the owner is recognised from the bubbles the window shows as outgoing.
- The chat card and `ax-read --json` show the chat's KakaoTalk id when retained notifications point to exactly one. It is a label only: message text can be copied into another chat, so it never approves a send.

### Fixed
- A failed reply or edit now closes KakaoTalk's reply/edit banner with its own 닫기 instead of asking the person to click its X.
- A message's sender is no longer the unread count ("1") KakaoTalk shows beside messages not read yet, and a same-minute row no longer shows the sender's name as its time.

### Performance
- The chat window's 메뉴 button answers AX only after its menu closes, so opening 채팅방 설정 waited out the 1.5 s messaging timeout: it now takes 0.6 s instead of 2.0 s (export 6.2 → 4.2 s, rename 3.3 → 0.9 s). Menus are polled every 30 ms.

## [1.13.0] - 2026-11-07

### Fixed
- **A long message is verified even when KakaoTalk folds it.** A message over 500 UTF-16 units shows only its first 500 and `…` behind 전체보기, so the exact-text check never matched and a delivered send was `delivery_uncertain`. A folded bubble now counts when its visible part starts the sent text (at least 400 units, so a short bubble ending in `…` never does). This also applies to `local-reply` and to `local-edit`'s new text.
- In group chats the time label can carry the unread count (`2\n오후 4:07`), which was not read as a time, so `ax-read` lost the clock. Times are now the date and clock (`2026. 11. 7. 오후 4:07`).
- A group chat's member count, shown right of its name in the chat list, was read as its unread badge. `ax-watch` therefore missed new messages in group chats, and `--pick` candidates showed the member count as unread.

### Added
- **A chat card before every send, reply, edit and delete**: the chat's member count, recent senders and last activity on stderr, plus its three newest messages when the chat is outside `allowed_send_chats`, so the person approving recognises the chat.
- `ax-read --json` gives `members` and each message's `sender` and `outgoing`.
- `chat_not_found` names chats whose names differ only in spacing or case, with their last message, and opens none of them. KakaoTalk's search keeps spaces, so a name with spaces is searched again without them.
- **`--dangerously-skip-allowlist`** acts in a chat outside `allowed_send_chats` without device-owner authentication, once the person at the Mac sets `[safety] allow_skip_allowlist = true` (off by default, so the flag alone never bypasses it). Exact names, the same-name refusal and `--pick`'s prompt stay.

### Security
- `ax-read`'s text output escapes terminal control characters in senders, times and messages.

### Changed
- **The outgoing marker is a signature line under the message**: `⌞ₛₑₙₜ ᵥᵢₐ ₒₚₑₙₖₐₖₐₒ` instead of `🤖 [Sent via openkakao]` before it. `[send] signature` changes the text; `--no-prefix` (alias `--no-signature`), `signature = ""` and `default_prefix = false` drop it.

## [1.12.0] - 2026-11-07

### Fixed
- **A photo or file is `sent` only once KakaoTalk finished uploading it.** The bubble appears when the upload starts, and KakaoTalk 26.8 shows a photo in flight with no "업로드 중" label, so a file staged into `~/Downloads` was removed while KakaoTalk was still reading it: the upload failed ("예상하지 못한 오류가 발생했습니다.", a red ✕ on the bubble) and openkakao still reported `sent`. Now the newest outgoing attachment must show its `공유` button; a KakaoTalk alert during the upload is `delivery_uncertain` with the alert's text, and the staged copy is kept until the upload ends.
- **Alerts KakaoTalk leaves over a chat window no longer block the next send.** A sheet with a lone 확인/OK (such as the failed-upload alerts above) is dismissed before a send, reply, edit or delete, and its text is printed to stderr. Any other dialog fails with the new `chat_dialog_open` before anything is pressed. Previously the next file send failed with "the open panel shows no 사이드바/Sidebar".
- A send next to a failed upload's bubble is verified again. KakaoTalk keeps that bubble pinned last and inserts new messages above it, so nothing followed the baseline's newest row and a real send read as `delivery_uncertain`; the counting rule now also applies when nothing follows the anchor.
- `menu_not_found` errors list the menu's items without the empty separators.

### Added
- **`local-delete <chat> --match <text> --for-everyone | --for-me`** deletes one bubble through KakaoTalk's own menu, focus-free: `모든 대화 상대에게서 삭제` or `나에게서만 삭제`, then only the target row ticked in KakaoTalk's selection mode, `확인`, and `삭제` on a confirmation headed by that scope. KakaoTalk shows only the deletes it allows (for everyone: your own messages within 24 hours, never in the memo chat), so an absent item fails with the new `delete_unavailable` and nothing is deleted; it never falls back to the other scope. Any failure before `삭제` leaves the selection mode. Success needs one fewer bubble with that text. Measured for `--for-me` on KakaoTalk 26.8; `--for-everyone` follows the same flow and refuses any confirmation not headed by its scope.
- The agent skill moved into this repository (`skills/openkakao-cli/`), so it ships with each release: `npx skills add JungHoonGhae/openkakao-cli`, and `init` installs it from there. It documents agent-desktop as an optional, recovery-only dependency for dialogs and failed upload bubbles on an unattended Mac.

### Performance
- File and photo sends no longer wait 300 ms for the display unless it is asleep, and do not read the open panel's file list twice when its path popup confirms the folder (a 420-file Downloads cost 830 ms). Measured: the preview is ready in 1.8 s instead of 3.4 s.
- `local-edit` reuses the rows it found the target in as its baseline unless a device-owner prompt let time pass (one 40-row read, about 0.3 s, less).

## [1.11.0] - 2026-11-07

### Performance
- **`--open-if-needed` uses KakaoTalk's own chat search.** Instead of naming every loaded chat-list row one AX call at a time (670 rows took about 5.6 s on 26.8; KakaoTalk answers AX calls one at a time, so threads do not help), it presses 검색, inserts the name with `AXSelectedText`, reads only the rows the search leaves, and presses 검색 again to close it, which clears the term and restores the full list. It still matches exact chat names, because the search also matches member names. Measured on the Mac Studio: a missing chat is reported in 1.6 s instead of about 6 s, and a closed chat opened in 3.2 s instead of 6.5 s, in the worst case measured: the account's own name, which matched 140 rows. The search also reaches chats the list has not loaded. When the search is already open, or any step does not behave as measured, it falls back to the full scan.

### Changed
- **An allowlisted chat needs no per-send authentication.** An exact `[safety] allowed_send_chats` entry now counts as the human's standing approval, so `local-send*`, `local-reply`, `local-edit` and `safe-send approve` to it no longer ask for Touch ID or the login password (the approval code and interactive terminal of `safe-send approve` stay). A chat outside the allowlist is no longer refused outright. It is flagged `⚠ NOT in [safety] allowed_send_chats`, the macOS prompt names it as not allowlisted, and the send needs device-owner authentication right before the commit; a declined prompt fails with `chat_not_allowed` and sends nothing. Security trade-off: the allowlist is a file your account can write, so any local process can now send to the chats listed in it without a presence check.

### Added
- **`ax-login [--account <id>]`** signs a signed-out KakaoTalk back in by Accessibility, for example after a login on another device logged this Mac out, with nobody at the Mac. The password comes from the login keychain item `openkakao.kakaotalk` (saved once with `security add-generic-password -s openkakao.kakaotalk -a <id> -w`) and never appears in argv or output. The account defaults to `[ax] login_account`. It types only into the signature-verified KakaoTalk process. A logout notice or an abandoned QR page is dismissed only when its text is recognized. The password goes in through `AXValue` and is read back by length, and the account through `AXSelectedText` into the focused field (which is what enables 로그인). New codes: `login_rejected` (never retried, because Kakao locks accounts after repeated failures), `login_needs_human` (a device check, captcha or unknown dialog) and `login_secret_missing`. `kakaotalk_signed_out` now points to `ax-login`.
- Global `--discard-draft`: a text send to a composer that holds a draft clears it first, but only after the approval step, so a declined prompt leaves it untouched. The draft is printed to stderr before it is cleared, and the clear is read back. Without the flag, `composer_busy` now gives the draft's length, and `doctor --chat` shows its length and first 20 characters.
- Global `--pick <N>` for chats that share an exact name. With `--open-if-needed`, `chat_ambiguous` now numbers the matching chat-list rows top to bottom with what tells them apart (time, preview, unread count, `📌 pinned`), and `--pick N` opens that row; the chosen row is always printed to stderr. A send to a picked row always needs device-owner authentication, allowlisted or not, because the name-based allowlist covers every chat with that name; the prompt names the picked row. Without `--pick`, duplicates still refuse.
- `--json` failures carry `"disposition": {"delivery", "retry"}`, the vocabulary agent-desktop uses: `not_delivered`/`safe` for every coded error raised before the commit point, `uncertain`/`unsafe` for `delivery_uncertain` (found anywhere in the error chain), and `unknown`/`unsafe` for uncoded errors. Agents can decide whether a repeat could send twice without keeping a list of codes.

### Fixed
- The composer is the *editable* text area outside the message list. While the history was scrolled up, KakaoTalk 26.8's read-only new-message preview bar ("이모티콘을 보냈습니다.") sat first in the tree, read as a draft, and blocked every send with `composer_busy`.
- An existing composer draft refused with an uncoded error (`unclassified`, disposition `unknown`); it is `composer_busy` (`not_delivered`).
- `safe-send approve` reported an uncertain outcome as `unclassified`; it is now `delivery_uncertain`. A send that failed before the commit keeps the adapter's code and fix (for example `chat_window_not_open`) instead of a bare "not sent", and an adapter error coded as possibly delivered quarantines the intent as `uncertain` instead of reopening it.
- Text-send and `local-reply` verification anchor on the baseline's newest row by AX identity and content, as attachment verification does, so a repeated short message whose older copy scrolls out of the 12-row tail is no longer reported as `delivery_uncertain`. Without the anchor the previous counting rule applies.

## [1.10.0] - 2026-11-06

### Added
- **`local-send-file <chat_name> <file>`** sends any regular file (docx, xlsx, pdf, zip, txt, images) through the official KakaoTalk app with no server login. The path is validated before any automation: it must exist, resolve (symlinks included) to a non-empty regular file with a UTF-8 path, and fit `[ax] max_file_mb` (default 300 MiB). The default route uses Accessibility only (verified on KakaoTalk 26.9.0, macOS 26): it presses the chat's `파일전송` button, selects the open panel's sidebar folder and the exact file row (NFC-normalized, hidden extensions handled, duplicates refused), presses `열기`, and after macOS device-owner authentication presses the preview's `1개 전송` / `Send 1 files` (any other count refuses). A file outside the top level of Desktop/Documents/Downloads is hard-linked (copied across volumes) into `~/Downloads` under its own name, never overwriting anything, and removed after a verified send. Delivery is proven by a new outgoing row showing the file name or a `[파일]`/`[사진]` placeholder, reported as `verified_by` in JSON. The command uses the same `allow_ax_send`, exact allowlist, `--dry-run` and `-y` gates as `local-send`, and any failure after the picker opens cancels the sheet.
- **`init`** handles first-run setup. It shows read-only readiness checks, offers to launch KakaoTalk in the background (`open -g`) and to assign it to All Desktops (`--all-spaces` for scripts; the Dock restarts once), writes `~/.config/openkakao/config.toml` with chats allowlisted only from names you type or pass with `--allow-chat` (comments are kept and re-runs are idempotent), and installs the agent skill with `--skill claude|codex|all|none` (`npx skills add`, or a direct `SKILL.md` download without npx; an existing install is left alone).
- `--json` failures print `{"error": {"code", "message", "fix"}}` on stdout with stable codes such as `accessibility_not_granted`, `kakaotalk_signed_out`, `main_window_not_visible`, `chat_window_not_open`, `chat_not_found`, `chat_list_filtered`, `send_button_missing`, `menu_not_found`, `staging_conflict`, `composer_busy`, `message_not_found`, `message_ambiguous`, `action_unverified`, `user_active` and `delivery_uncertain`. Humans get a `Fix (code): …` line on stderr.
- New `doctor` checks: Accessibility for this process (naming `/usr/libexec/sshd-keygen-wrapper` over SSH), sign-in (the `로그인` window), the main window on this Space (with a CoreGraphics count of windows on other Spaces), the Spaces assignment, the chat-list search field, the AX send gate, and Homebrew 7 tap trust (`brew trust --formula junghoonghae/openkakao/openkakao-cli`). `doctor --chat <name>` inspects one open chat window read-only. Checks carry `code` and `fix` in JSON.
- Experimental **`local-reply <chat> <message> --to-last|--match <text>`** and **`local-edit <chat> --match <old> <new>`** act on one message bubble of an open chat window without raising KakaoTalk (verified on KakaoTalk 26.9.0). They open the bubble's context menu with `AXShowMenu`. Its menu-layer window is found by pid through CoreGraphics and hit-testing, and the menu is always closed again. The commands press `답장` or `수정` and require the reply or edit mode (composer description plus banner) before inserting anything. A reply commits with `AXSelectedText` + `전송`. An edit clears the preloaded text, inserts the new text, presses `수정`, and succeeds only when the bubble shows the new text with `수정됨` and the old text is gone. Targets must match a bubble's whole text, and duplicates refuse (`message_ambiguous`). `--dry-run` shows the target without acting. The commands share `local-send`'s allowlist and device-owner authentication.
- Global `--wait-idle <secs>`, `--open-if-needed` and `--fallback-keys` flags, plus an `[ax]` config section (`wait_idle_secs`, `open_if_needed`, `max_file_mb`).
- `[safety] device_owner_auth_grace_secs` (default 0) keeps one successful macOS device-owner authentication valid for later `local-send*`, `local-reply`, `local-edit` and `safe-send approve` runs, sudo-style, so an agent session asks for Touch ID once instead of once per message. The approval time is the mtime of `~/.config/openkakao/device_owner_auth.stamp` (mode 0600), a stamp from the future never counts, values above 900 are clamped, and `doctor` warns while it is on. Security trade-off, stated plainly: that stamp is a file your account can write, so within the window any local process can send to allowlisted chats or extend the window; the OS-enforced presence check becomes trust of the Mac's local processes. Enable it only on a Mac where every local process is yours.
- Context-menu actions (`--open-if-needed`, `local-reply`, `local-edit`) refuse to start while a KakaoTalk menu is already open and do not press an item while the mouse cursor is over the menu (both `user_active`), so a menu of yours is never used and a click of yours cannot land on `삭제` or `채팅방 나가기` while ours is showing.

### Changed
- **Text sends are focus-free.** `local-send` and `safe-send approve` insert the message through the composer's `AXSelectedText`, which enables KakaoTalk's `전송` button (setting `AXValue` does not), and press it with `AXPress`. KakaoTalk is never raised and no input events are posted (verified on KakaoTalk 26.9.0, macOS 26). The previous raise-and-Return commit is available as `--fallback-keys` for builds without the button.
- **An already-open chat window is used directly.** When exactly one window is titled like the chat, `ax-read`, `local-send`, `local-send-file` and `local-send-photo` skip the chat list entirely (two open windows with that title still refuse). This relaxes the previous rule that every send also needed a unique chat-list row. A chat without an open window now returns `chat_window_not_open` unless `--open-if-needed` (or `[ax] open_if_needed`) is set. That route opens the row from its context menu (`채팅방 열기`), again without raising KakaoTalk, and shows a merely hidden main window through the `창 > 채팅` menu item. The double-click route moved behind `--fallback-keys`.
- **Much faster AX reads.** Window lookups no longer walk the message history or chat list (tables and outlines are pruned). `ax-read` reads only the newest rows it needs, delivery checks compare the last 12 rows, and the chat-list uniqueness scan fetches only each row's name. A real-device baseline of 26.8 s (`ax-read` on an open chat) and 44 s (`local-send`) was dominated by those full snapshots. `OPENKAKAO_CLI_DEBUG=1` now prints per-step timings and node counts.
- `local-send-photo` is a thin wrapper over the `local-send-file` path. It keeps its image-content checks and 50 MiB cap, and now also handles GIF/WebP/HEIF through the open panel. JPEG/PNG-only clipboard staging applies to `--fallback-keys`, and is rejected before any UI is touched. That clipboard route now also checks the pasteboard `changeCount` before sending, and localized open-panel and preview buttons (`취소`, `열기`, `N개 전송`) are recognized.
- Any route that has to raise KakaoTalk (`--fallback-keys`) waits until the keyboard and mouse have been idle for `--wait-idle` seconds (default 2, at most 60 s, then `user_active`) and restores the previously frontmost app afterwards, error paths included. Multi-display (negative) coordinates are handled explicitly.
- Release builds for Apple Silicon run on the `macos-15` GitHub runner; `macos-14` no longer gets a runner assigned.
- `init --yes` installs no agent skill unless `--skill` is passed and never launches KakaoTalk; both stay interactive choices, and the non-interactive run prints how to start it.
- `local-send-file` waits up to 30 s (`FILE_PICKER_READY_TIMEOUT`) for the open panel, its file list and the `열기` button instead of 5 s.

### Fixed
- AX commands no longer steal the foreground or leave KakaoTalk in front of the app you were using. Observed on 2026-11-06: a `local-send` to an open chat failed after 44 s with `could not verify focus on exact target composer` while the user was typing in another app.
- A signed-out KakaoTalk (single `로그인` window) is reported as `kakaotalk_signed_out` instead of "could not find chat list table".
- Open-panel rows after the first lost their labels (`the open panel sidebar has 0 rows for Downloads (labels seen: [Some("최근 항목"), None, …])`): the snapshot's visited-set compared object addresses, and a fresh `AXChildren` copy reused the address of one already dropped. Admitted elements are now kept alive for the walk. Observed on 2026-11-06 with `local-send-file` on KakaoTalk 26.9.0.
- KakaoTalk stayed in front after a send that showed the device-owner authentication dialog: when the dialog closed, macOS activated KakaoTalk (its open-panel sheet or bubble menu had been the most recent window) and the focus guard had already been disarmed by the pre-authentication restore. The guard now stays armed until the command ends and is armed before every authentication, so the app you were using gets the foreground back after the commit. Observed on 2026-11-06; without the dialog the same paths never changed the frontmost app in a 100 ms trace.
- `local-send-file` reported `delivery_uncertain` (and kept the staged copy) for files that were sent, for two reasons. The message table ends with an empty spacer row, which was the baseline's "newest row", so no row ever counted as appended after it; observations now hold message rows only. And KakaoTalk 26.9 draws a file bubble as a share button, the file name, validity and size texts and open buttons with no text area, with the share button left of the table's center, so the row never counted as outgoing; rows without a text area are now classified by their clock label (left of outgoing bubbles, right of incoming ones), else by the share button's side. `ax-read` reports the clock label as the time and no longer shows a file name there for same-minute groups.
- `local-send-file` re-reads the open panel's list and retries the row selection while a just-added file settles, reports `file_type_refused` when the listed row never selects (KakaoTalk's picker greys out types it does not accept: a 30 MB `.bin` failed that way while the same bytes as `.zip` send), and without a path popup it waits for the list to change after the sidebar click (or settle for 1.5 s) so a same-named file of the previously shown folder is never picked. A file still uploading (icon, name, `업로드 중`, `취소`; the share button, size and validity appear only when done) now counts as the new outgoing file bubble, so a 30 MB send is verified while it uploads, and a staged copy is removed only after the upload finishes (kept, with a note, if that takes longer than 300 s).

## [1.9.0] - 2026-10-11

### Added
- **`local-send-photo <chat_name> <file>`** — send one image through the official signed KakaoTalk app via Accessibility, with no server/LOCO login. The image is validated by content (JPEG/PNG/GIF/WebP/HEIF magic bytes, 1 byte–50 MiB, regular file) and the path canonicalized and required to be valid UTF-8 before anything is driven. The native file picker is driven primarily through semantic AX controls (the unique Send Files ⌘O button, Go to Folder path entry, selected-filename read-back), with focus-verified coordinate fallbacks; pressing Open only advances the picker to KakaoTalk's own attachment preview, and after macOS device-owner authentication the recipient chat window and previewed filename are revalidated immediately before the final Send press, with delivery confirmed only by one additional outgoing `[사진]` bubble. It shares `local-send`'s `allow_ax_send` + exact `allowed_send_chats` gates (skipped for `--dry-run`), refuses to disturb an existing composer draft, and reports any ambiguous post-commit outcome as `uncertain` so callers never retry blindly. ([#57](https://github.com/JungHoonGhae/openkakao-cli/pull/57), thanks [@e-jung](https://github.com/e-jung)).

### Fixed
- `login --manual` registers an unregistered Mac again through KakaoTalk's current `passcodeLogin/generate` + `passcodeLogin/registerDevice` routes, then retries the login; `device_uuid` is derived from a hash of `IOPlatformUUID` instead of the raw value, which the registration endpoint rejects. Registration polling stops when the passcode window closes and the #20/#22 account-block warning is kept for failures. LOCO checkin to IP-addressed servers accepts the `kakao.com` certificate again (fixes [#61](https://github.com/JungHoonGhae/openkakao-cli/issues/61)). ([#60](https://github.com/JungHoonGhae/openkakao-cli/pull/60), thanks [@NetRiceCake](https://github.com/NetRiceCake)).

## [1.8.3] - 2026-10-11

### Fixed
- `local-send` and `ax-read` can open chats again on KakaoTalk builds whose chat-list rows expose no `AXPress`/`AXConfirm` action (cells only offer `AXShowMenu`), which previously failed with "exposes no safe element-scoped open action". The fallback raises KakaoTalk, requires a system-wide hit test to prove the exact row is the topmost element at its center, double-clicks it through the HID tap (KakaoTalk ignores pid-posted mouse events), and restores the cursor. A process-wide Return is still never used to open a row. The main window is also raised first so the chat-list table can take focus while a chat window is already open. ([#62](https://github.com/JungHoonGhae/openkakao-cli/pull/62), thanks [@zinoopark](https://github.com/zinoopark)).

## [1.8.2] - 2026-09-20

### Fixed
- `ax-read` allows up to 30 seconds for a bounded Accessibility snapshot on larger or slower KakaoTalk chat lists and reports the snapshot size and limits when it still cannot finish. This addresses the five-second failure reported in [#58](https://github.com/JungHoonGhae/openkakao-cli/issues/58).
- `doctor` and the installed-app version lookup recognize both `KakaoTalk.app` and `카카오톡.app` in system or user Applications folders, checking the bundle identifier before accepting an installation.
- LOCO `watch` decodes nested `MSG.chatLog` and batched `SYNCMSG.chatLogs`, displays the current `message` field while retaining legacy `msg` support, and prevents older received logs from moving resume cursors backward.

### Changed
- Configuration examples use the current Doppler project and config names.
- GitHub releases now keep the curated changelog section and append GitHub-generated PR attribution and first-time-contributor notes, so contributors receive the platform's standard release credit.

## [1.8.1] - 2026-09-03

### Added
- Published a reproducible KakaoTalk Android 26.7.1 LOCO static-analysis note with signed-artifact hashes, transport and request-schema findings, a signed Mac 26.7.0 cross-check, and explicit boundaries against Android identity or authentication changes.

### Fixed
- KakaoTalk 26.7.0 replaced the numeric `FSChatWindowFrame_` preference suffixes with opaque hashes, so userId recovery on that build fell through to the bounded SHA-512 brute force. A locally saved user ID (from `login --save`) is now reused — before the brute force, so large IDs no longer risk exhausting the search budget — but only when its SHA-512 exactly matches the plist's non-zero active-account marker; stale or inactive credentials are rejected and the existing direct-key and brute-force fallbacks are unchanged. This does not fix the separately broken SQLCipher key derivation on recent builds. ([#51](https://github.com/JungHoonGhae/openkakao-cli/pull/51), thanks [@e-jung](https://github.com/e-jung)).
- LOCO `GETCONF` now includes the signed Android- and Mac-observed `userId` field while preserving the existing Mac request profile. Android-observed fields without Mac serialization evidence remain excluded.
- The Korean and English READMEs no longer embed the third-party Star History chart that GitHub currently replaces with a restricted-access error image.

## [1.8.0] - 2026-09-02

### Changed
- Hardened `notif-watch` for long-running automation: duplicate rows emit once, events are read in deterministic chronological order, sub-second notification timestamps are preserved, and terminal states are pruned after a 24-hour grace period once Notification Center no longer retains them.
- AX sends now classify transport completion as `verified`, `not_sent`, or `uncertain`. A failure proven to occur before the final Return key returns the proposal to `proposed`; once commit may have begun, an unverified result remains quarantined as `uncertain` with no automatic retry.

### Added
- `safe-send propose/list/approve/cancel` adds a crash-safe, local SQLite outbox for AX sends. Proposals are content-bound by a 12-character approval code, expire after 15 minutes, require both an interactive terminal and macOS device-owner authentication with no unattended bypass, enforce conservative global/per-chat budgets, and quarantine ambiguous or interrupted sends as `uncertain` instead of retrying automatically.
- `notif-watch --replay-existing` processes KakaoTalk messages already retained in Notification Center at startup, covering watcher downtime without changing the default no-flood baseline behavior.
- `notif-watch --durable` persists notifications to `~/.config/openkakao/receive_inbox.db` before delivery, deduplicates stable room/message identities across restarts, and atomically leases each delivery to one worker. Unacknowledged hook/webhook deliveries retry with capped exponential backoff; rate-limited sinks remain pending, and an event is quarantined after eight failed attempts so it cannot block later events forever.
- A `launchd` LaunchAgent and wrapper example supervise the durable, login-free notification receiver with `RunAtLoad`, `KeepAlive`, and restart throttling.

### Fixed
- `notif-watch` now fails immediately with an actionable Full Disk Access/`doctor` hint when its initial Notification Center DB read cannot succeed, while still retrying transient failures after startup. SQLite row errors and incompatible KakaoTalk notification schemas are no longer silently discarded, and `doctor` checks schema compatibility as well as access and registration.
- Login-free local commands (`notif-watch`, `ax-watch`, `ax-read`, `local-*`, offline cache inspection, and `doctor`) no longer print the unrelated warning about broken server-login flows at startup.
- `local-send`/`safe-send` authenticate the running KakaoTalk process by its Apple code signature, require macOS device-owner authentication before a real send, verify the selected chat row and composer immediately before Return, and bound every recursive AX snapshot. They refuse ambiguous exact-name targets and mark delivery verified only when the composer clears and an additional exact-text outgoing bubble appears.
- Webhook delivery no longer follows redirects to unvalidated destinations, command-hook stdin write failures are surfaced, and human-readable event output escapes terminal and bidirectional control characters.

## [1.7.1] - 2026-07-23

### Changed
- **`local-send` is much faster when the chat window is already open** — it now reuses that open window instead of taking a full Accessibility snapshot of the main chat-list window, which could block for tens of seconds on large chat histories (measured ~34s → ~1.8s). Delivery is still confirmed, but the confirmation is now scoped to the target window's own message bubbles rather than an app-wide scan, so it stays fast. (Builds on a contribution from @twoimo, #35 → #36.)

### Added
- `ROADMAP.md` — the long-term direction for receive detection: local DB tailing (exact `log_id`-based message events, no window-visibility requirement) as the north star, with message-bubble diffing as the AX-only fallback if the DB stays sealed.

## [1.7.0] - 2026-07-03

### Added
- **`ax-watch`** — login-free, background receive detection. Polls KakaoTalk's chat list via the macOS Accessibility API and fires hooks/webhooks when a chat's unread count increases. No server contact (no ban risk), never steals focus, never opens a chat (unread state stays untouched). A background-friendly replacement for the LOCO-based `watch`, which needs a server session that recent KakaoTalk builds break.
  - Filters: `--hook-chat <exact display name>`, `--hook-keyword <text matched against the chat's message preview>`.
  - `--json` emits one NDJSON event per detected increase; console output otherwise.
  - Gated by `--allow-watch-side-effects` (same flag as `watch`) when a hook/webhook is configured.
  - Only polls visible/loaded chat rows — a new message bumps its chat to the top of the list, so incoming activity is caught without scrolling.
  - `WatchMessageEvent` gained an additive `unread` field and `WatchHookConfig` an additive `chat_names` filter; both are backward-compatible and don't change existing `watch` behavior.

### Fixed
- `local-send`/`ax-read`/`ax-watch` now give a clear, actionable error when KakaoTalk's main chat-list window can't be found because it's **minimized** or **on a different macOS Space (virtual desktop)** than the one currently active — both cases previously surfaced as a generic "is it open?" message. The Accessibility API only sees windows on the active Space, and a minimized window's `AXMinimized` state was found (via live testing) to sometimes bring KakaoTalk to the foreground if auto-restored — since this tool never steals focus, it now asks you to un-minimize by hand instead. One-time fix if this keeps happening: right-click the KakaoTalk Dock icon → Options → Assign To → All Desktops.

## [1.6.0] - 2026-07-02

### Changed
- **`local-send`/`ax-read` are dramatically faster — a real KakaoTalk chat open/read went from 12–24s down to ~2s (measured), roughly a 6–11x speedup.** The macOS Accessibility tree was previously walked from scratch on every lookup; it is now walked once per operation into an in-memory `AxNode` snapshot, and each node's role/children/value/help/description are fetched in a single `AXUIElementCopyMultipleAttributeValues` batch IPC call instead of 2–5 separate cross-process round-trips. No behavior change: chat matching, ambiguity refusal, `[사진]`/`[파일]` placeholders, and the Accessibility-permission check are all identical to v1.5.1.
- Set `OPENKAKAO_CLI_DEBUG=1` to see per-step timing breakdowns for `local-send`/`ax-read` on stderr, for diagnosing future performance regressions.

## [1.5.1] - 2026-07-02

### Fixed
- v1.5.0's release CI failed: `ChatMatch`/`match_chat_row` (the pure, cross-platform chat-matching function added in v1.5.0) are only called by the macOS-only `imp::open_chat_row`, so on non-macOS builds — where `mod imp` doesn't compile and `mod stub` never needs to match a chat row — they were unused outside tests and flagged as `dead_code` under `-D warnings`. Marked `#[cfg_attr(not(target_os = "macos"), allow(dead_code))]`, the same pattern already used for `stub::AxMessage`.

## [1.5.0] - 2026-07-02

### Changed
- `local-send`/`ax-read`'s chat-matching logic (exact-match, ambiguity refusal) is now a pure, unit-tested function (`match_chat_row` in `src/ax_send.rs`), verified on every platform release CI runs on rather than only informally on a macOS dev machine.

### Added
- `ax-read` no longer silently drops photo/file messages from its output — rows with no text but a detected image or file-share now appear as `"[사진]"`/`"[파일]"` placeholders instead of leaving a gap in the conversation order.
- `local-send`/`ax-read` now detect a missing Accessibility permission grant up front and fail with a clear "enable it in System Settings → Privacy & Security → Accessibility" message, instead of a confusing "chat not found" error.

## [1.4.4] - 2026-07-02

### Fixed
- v1.4.3's macOS-only dependency gating fixed the Linux `verify` job's build step, but its Rust-target-agnostic clippy pass then flagged the non-macOS stub's `find_kakaotalk_pid` as dead code (it existed but was never called). Removed the unused stub function and marked `stub::AxMessage`'s fields `#[allow(dead_code)]`, since that type exists purely to keep the stub's public API shape matching the real macOS implementation and is never actually constructed on non-macOS builds.

## [1.4.3] - 2026-07-02

### Fixed
- **Release CI was building the whole crate on a Linux runner** (`verify` job on `ubuntu-latest`), which fails to even compile the new AX dependencies (`accessibility`, `core-graphics`) since they link Apple-only frameworks (`error[E0455]: link kind 'framework' is only supported on Apple targets`). v1.4.0–v1.4.2 all failed to publish because of this. `accessibility`/`accessibility-sys`/`core-foundation`/`core-graphics` are now `[target.'cfg(target_os = "macos")'.dependencies]`, and `src/ax_send.rs` provides a `cfg(not(target_os = "macos"))` stub with the same public API (returns a clear "only supported on macOS" error) so the crate builds cleanly cross-platform again.

## [1.4.2] - 2026-07-02

### Fixed
- `cargo fmt` compliance for the v1.4.0/v1.4.1 AX-send additions — the release CI's `cargo fmt --check` gate failed on both tags, so neither published binaries. No functional change.

## [1.4.1] - 2026-07-02

### Fixed
- Removed a real personal display name accidentally left in a v1.4.0 code comment and docs example (`src/ax_send.rs`, `website/content/docs/cli/local-send.mdx`), replaced with generic placeholder names. Source-only — never compiled into the binary — but should not have been committed.

## [1.4.0] - 2026-07-02

### Un-deprecated
- **Project maintenance resumes.** LOCO/REST server login (`login --save`, `login --manual`) is still broken on recent KakaoTalk macOS builds and remains unfixed (#15, #20, #22) — but `local-send` and the new `ax-read` now give a fully login-free path for both sending and reading, so the CLI is useful again without a working server session. README/website deprecation notices updated accordingly.

### Changed
- **`local-send` rewritten to be entirely AX-based, dropping its local-DB dependency.** The command signature changed from `local-send <chat_id> <message>` to `local-send <chat_name> <message>` — `chat_id` was a local-SQLCipher-DB concept, and that DB's key-derivation formula no longer matches current KakaoTalk builds (confirmed independently; not a porting bug, Kakao's client-side crypto has drifted). `local-send` now looks up the chat by display name directly in KakaoTalk's Accessibility (AX) tree and verifies delivery by scraping the opened chat window's own message list — no server contact and no local database read anywhere in the path.
- Chat-name matching in `local-send`/`ax-read` is now **exact-match only** (previously substring), and refuses to guess when more than one visible chat shares the same display name — there is no chat-id to disambiguate with anymore.

### Added
- **`ax-read <chat_name>`**: read the most recently visible messages in a chat via the same AX scraping used by `local-send`'s delivery verification — no server contact, no local DB access. Only messages already rendered in the open chat window are returned; scroll up in KakaoTalk first for older history.
- **`safety.allowed_send_chats`**: an exact-match allowlist in `config.toml` that `local-send` now requires for real (non-dry-run) sends. AX-send has no chat-id-based cross-check, so this is the only guard against a typo or name collision sending to the wrong chat.

### Fixed
- `local-send`/`ax-read` no longer pick up the wrong `AXTable` when a chat window is already open alongside the main chat list — row/table lookups are now scoped to KakaoTalk's main window (`AXIdentifier == "Main Window"`) specifically.
- `local-send`/`ax-read` now switch the main window to the chat-list ("chatrooms") tab before searching it, so a chat list search issued while the Friends tab happens to be active no longer fails to find the target row.
- Fixed `AXSelectedRows` being set on the row element instead of the table element (`kAXErrorAttributeUnsupported`) when selecting a chat row.

## [1.3.3] - 2026-06-29

### Deprecated
- **openkakao-cli is now deprecated and no longer actively maintained.** Recent KakaoTalk macOS builds broke the login paths and they cannot be repaired without ongoing reverse-engineering, which there is no bandwidth for. Every invocation now prints a deprecation notice to stderr (suppress with `OPENKAKAO_CLI_NO_DEPRECATION=1`). The read-only `local-*` commands still work. README marked accordingly.

### Changed
- **Reverted the v1.3.2 passcode/device-registration flow** (#20, #22): the `request_passcode.json` / `register_device.json` endpoints it relied on do not exist on current KakaoTalk macOS builds (they return 404), so the flow could never complete. `login --manual` now stops on `status=-100` with a clear explanation **and a safety warning not to retry** — repeated logins from an unregistered device have gotten real users' accounts' sub-device login blocked.

## [1.3.2] - 2026-06-27

### Added
- **`login --manual` now completes KakaoTalk's new-device verification** (#20): when logging in from a Mac the account has never seen, `login.json` returns `status=-100` (device not registered). The CLI now runs the passcode handshake automatically — it asks KakaoTalk to send a passcode (`request_passcode.json`), prompts for the code delivered to your phone / another logged-in device, registers the device (`register_device.json`), and retries the login. First-time logins from a fresh device can now finish without manually approving in the app.

### Changed
- The `login --manual` failure hint no longer claims new-device verification is unsupported; remaining non-`-999` failures point at the email/phone, password, or passcode.

## [1.3.1] - 2026-06-24

### Fixed
- **`login --manual` no longer fails with `status=-999` ("최신버전으로 업데이트가 필요합니다")** (#18): the from-scratch login path hardcoded the protocol version `3.7.0`, which recent KakaoTalk REST servers reject as too old. It now sends the version of the locally installed KakaoTalk.app (`CFBundleShortVersionString`, e.g. `26.5.0`), falling back to a recent default when the app is absent. `--app-version` still overrides. A `-999` failure now prints a targeted "update KakaoTalk / pass `--app-version`" hint instead of the generic 2FA message.

## [1.3.0] - 2026-06-09

### Added
- **`login --manual`**: log in with your KakaoTalk email/phone and password instead of scraping `Cache.db`. This path does not touch the cache — it derives the device UUID from `IOPlatformUUID`, computes the X-VC header locally, and gets a fresh token from `login.json`. It is the recommended path on recent KakaoTalk macOS builds that no longer cache the bearer token (#15). The password prompt is hidden; `--email`/`--password`/`--app-version` allow non-interactive use.
- The "zero Authorization rows" message from `login --save` now points users straight at `login --manual --save`.

### Notes
- Logging in from a device KakaoTalk has not seen before may trigger a passcode / 2FA challenge that openkakao-cli does not yet complete — approve the Mac in the KakaoTalk app first. Login is a normal auth call, not an unofficial protocol write.

## [1.2.3] - 2026-06-08

### Fixed
- **KakaoTalk 26.x local DB compatibility** (#16, thanks @mickb0t-cell): `ioreg` platform-UUID parsing no longer skips the matching line; local database discovery now matches the actual DB file instead of a hex-named directory or `-wal`/`-shm` sidecar.
- Added userId recovery paths for newer KakaoTalk builds that no longer write `FSChatWindowTransparency` or explicit userId keys: an exact `FSChatWindowFrame_` suffix lookup and a bounded SHA-512 pre-image search over `DESIGNATEDFRIENDSREVISION:` keys.

### Security
- The SHA-512 userId search is bounded by a 15-second wall-clock deadline so a missing or foreign hash cannot hang the CLI (the routine runs per-plist and up to 3× in `doctor`).
- The exact `FSChatWindowFrame_` lookup runs before the brute-force fallback; frame suffixes must be identical to be trusted (a shared trailing run no longer collapses into a wrong, smaller userId); only integer revision values are trusted when selecting the active account hash.

## [1.2.2] - 2026-05-18

### Changed
- `login --save` now distinguishes "Cache.db has entries but none carry an `Authorization` header" from "parsing failed on otherwise valid rows". The first case prints a dedicated message that points at the known KakaoTalk macOS compatibility issue (#15) and the manual-entry workaround instead of telling the user to "open KakaoTalk and click a chat" — which does not help on those builds.

### Docs
- Troubleshooting guide gains a "KakaoTalk macOS compatibility for `login --save`" section explaining why recent KakaoTalk builds break the cache-based extraction, plus a "Manual credential entry" section with the `credentials.json` schema for users who already have a token through other means.

### Known limitation
- On recent KakaoTalk macOS builds, authenticated REST responses are no longer written to `NSURLCache`, so the `Cache.db` extraction path used by `login --save` cannot recover credentials. Tracked in [#15](https://github.com/JungHoonGhae/openkakao-cli/issues/15). A long-term fix (alternate extraction path, or manual-entry-first flow) is being scoped.

## [1.2.1] - 2026-05-11

### Changed
- `openkakao-cli login --save` now prints a diagnostic when no credentials can be extracted: it shows the exact `Cache.db` path it inspected, distinguishes "file missing" / "file unreadable (Full Disk Access needed)" / "file present but no Kakao auth requests yet", and points to the action that resolves each case (#15).
- Debug logging environment variable is now `OPENKAKAO_CLI_DEBUG=1`. The legacy `OPENKAKAO_RS_DEBUG=1` is still honored as a fallback so existing scripts continue to work.

### Docs
- Troubleshooting guide now walks through the three common causes of the credential-extraction failure (KakaoTalk hasn't issued a REST call yet, `Cache.db` missing, terminal lacks Full Disk Access).

## [1.2.0] - 2026-04-17

### Changed
- **BREAKING: Renamed the project from `openkakao-rs` to `openkakao-cli`** across the GitHub repo, the Cargo package, the installed binary, and the Homebrew formula. The Rust crate now lives at the repo root (no longer under `openkakao-rs/`); workflows are `openkakao-cli-{ci,release}.yml`; the library crate is `openkakao_cli`. Old URLs (`github.com/JungHoonGhae/openkakao`) continue to redirect for now but should not be relied on long-term.
- The Homebrew tap itself (`JungHoonGhae/homebrew-openkakao`) is unchanged; only the formula name moves.

### Migration
- Reinstall with `brew install JungHoonGhae/openkakao/openkakao-cli` (the old `openkakao-rs` formula is being removed).
- Rename any scripts, launchd plists, or shell aliases that invoke `openkakao-rs` to `openkakao-cli`.
- Configuration paths (`~/.config/openkakao/…`) are unchanged — no config migration needed.

## [1.1.1] - 2026-04-17

### Fixed
- Republished the v1.1.0 binaries under v1.1.1 after the `v1.1.0` tag was force-moved and a stale `Cargo.lock` caused the rebuild to fail, leaving the GitHub Release with no assets and breaking `brew install openkakao-cli` (#14)
- `clippy::unnecessary_sort_by` violations in `analytics.rs` surfaced by clippy 1.95

### Changed
- Pinned the Rust toolchain to 1.95.0 via `rust-toolchain.toml` at the repo root so stable-channel upgrades cannot silently break the build
- Switched CI from `dtolnay/rust-toolchain@stable` to `actions-rust-lang/setup-rust-toolchain@v1` so it honors `rust-toolchain.toml`
- Release workflow now runs a `verify` job (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`) before the build jobs — a red tree can no longer produce a tagged release

## [1.1.0] - 2026-03-30

### Added
- **Local DB reading (SQLCipher)**: `local-chats`, `local-read`, `local-search`, `local-schema` commands read the encrypted KakaoTalk database directly — zero server contact, zero ban risk
- **`--dry-run` flag**: preview send, delete, edit, react actions without executing (supports `--json`)
- **`send --me`**: send to memo chat (나와의 채팅) without specifying chat_id — useful for testing
- **`safety.allow_loco_write` config**: LOCO write operations (send, delete, edit, react) are now disabled by default to protect accounts from bans; opt-in via `~/.config/openkakao/config.toml`
- **Doctor: local DB checks**: `doctor` now verifies SQLCipher database access (UUID, userId, file, decryption) and LOCO write status
- **AGENTS.md**: AI agent integration guide with safe/risky command classification

### Changed
- `rusqlite` switched from `bundled` to `bundled-sqlcipher` for SQLCipher support
- LOCO write commands now require explicit `safety.allow_loco_write = true` in config (breaking change for existing automation — add the config field to restore previous behavior)

## [1.0.0] - 2026-03-11

### Added
- Stable release of openkakao-cli — all LOCO and REST features production-ready

### Changed
- Version bumped from 0.9.4 to 1.0.0 (stable)

---

## [0.9.4] - 2026-03-11

### Added
- `watch --reconnect-delay <sec>`: configurable initial backoff delay (default 2s, doubles each attempt)
- `watch --reconnect-max-delay <sec>`: configurable max backoff cap (default 60s)
- `--json` watch mode emits NDJSON `{"type":"reconnecting","attempt":N,"delay_secs":D,"reason":"..."}` events on reconnect
- `rest_token` field support for pilsner REST endpoint authentication

### Changed
- `watch --max-reconnect` default changed from 5 to 10

### Tests
- JSON output parsing tests for `doctor`, `auth-status`, `cache-stats` commands

## [0.9.3] - 2026-03-11

### Added
- Local SQLite message cache (`~/.config/openkakao/messages.db`) integrated into `watch` and `read`
- `watch` persists incoming MSG/SYNCMSG payloads to local cache on receive
- `read` merges local cache with LOCO-fetched messages (deduped by logId), back-fills cache with new results
- `MessageDb::get_messages(chat_id, limit)` for ordered, paginated local retrieval

## [0.9.2] - 2026-03-10

### Added
- `edit <chat_id> <log_id> <message>` — edit messages via LOCO REWRITE (returns -203 on macOS dtype=2, Android dtype=1 only)
- `--completion-promise` global flag — prints `[DONE]` to stdout after successful command completion (LLM agent integration)

## [0.9.1] - 2026-03-10

### Added
- `react <chat_id> <log_id>` — add reaction via LOCO ACTION (type=1 = like; only type supported on macOS dtype=2)
- SYNCACTION push handler in `watch` for real-time reaction events from other users

## [0.9.0] - 2026-03-10

### Fixed
- cargo fmt formatting fixes for CI lint compliance

## [0.8.0] - 2026-03-10

### Added
- `delete <chat_id> <log_id>` — delete a message via LOCO DELETEMSG (creates feedType:14 deletion marker; `-y` to skip confirm, `--force` for open chats)
- `mark-read <chat_id> <log_id>` — mark messages as read via LOCO NOTIREAD (fire-and-forget)
- `watch --capture` flag for protocol packet capture to `capture.jsonl` (reverse engineering tool)
- SYNCDLMSG and SYNCREWR push handlers in `watch` for protocol reverse engineering
- `--json` output flag for `chats`, `read`, `members`, `friends`, `me`, `doctor` commands
- Streaming output for `read` command (progressive display while fetching)
- FTS5 full-text search for local message cache
- Async hook execution in `watch`

### Changed
- LOCO connection stability improvements: retry logic, backoff, CHANGESVR handling
- Security hardening: token log truncation, filename sanitization, URL domain allowlist, credential file permissions (0o600), LOCO frame size limits
- Code quality: split large functions into option structs, modular command architecture
- `read` output is now streamed progressively instead of buffered

## [0.7.2] - 2026-03-10

### Changed
- Unified Homebrew distribution to tap-only (`JungHoonGhae/homebrew-openkakao`)
- Release workflow updated to use `v*` tag pattern for automatic tap formula updates

## [0.7.1] - 2026-03-10

### Added
- `read` now includes messages received from others via LOGINLIST chatLog sync (`chatDatas[].l`)
- Cache.db-free auto-relogin via `email_cmd` config option + 3-tier fallback (saved → Doppler → Cache.db)

### Fixed
- Clarified watch state persistence: only saved on Ctrl-C (SIGINT), not SIGTERM
- MemoChat visibility scoped to default LOCO LCHATLIST path (does not appear in standard list)

## [0.7.0] - 2026-03-09

### Changed
- Polished error model across all commands with consistent exit codes
- Output consistency improvements across LOCO and REST commands

## [0.6.0] - 2026-03-09

### Added
- `lib.rs` and integration test infrastructure (`tests/loco_crypto_test.rs`, `tests/loco_packet_test.rs`, `tests/message_db_test.rs`)
- `OpenKakaoError` type with retryable distinction and `check_loco_status` helper
- Watch reconnect resilience: exponential jitter, SYNCMSG cursor resume on reconnect
- Rich message type rendering: photo, video, file, multi-photo attachment display
- CI: parallel test/lint/build-macos jobs with caching

### Changed
- Extracted all commands from `main.rs` into dedicated `src/commands/` modules (analytics, auth, chats, doctor, download, members, probe, read, rest, send, watch)
- `main.rs` reduced by ~2200 lines

## [0.5.0] - 2026-03-09

### Added
- `stats <chat_id>` — chat analytics (message counts, hourly activity histogram, top senders)
- `cache` / `cache-search` / `cache-stats` — local SQLite message cache with full-text search
- `config.example.toml` — documented example configuration file
- Homebrew formula (`Formula/openkakao.rb`) for macOS distribution
- `media.rs` — media type detection, image dimension parsing, download helpers
- `message_db.rs` — SQLite local message cache with upsert, search, sync cursor tracking
- `util.rs` — shared BSON helpers, formatting, chat type helpers, message rendering, validation

### Changed
- Modularized codebase: extracted commands into `src/commands/` (send, watch, doctor, download, analytics)
- Reduced `main.rs` by ~2200 lines (28% smaller)
- `profile-hints` now carries per-chat `GETMEM` tokens through the local graph and surfaces them as additional `SYNCMAINPF` / `UPLINKPROF` probe candidates
- user-targeted local graph lookups (`profile --local`, `profile-hints --local-graph --user-id`) now prefer chat IDs inferred from cached profile hints before scanning the full LOCO graph

### Fixed
- `GETMEM`-backed local graph and profile lookups now retry through LOCO reconnects on transient `early eof` / socket reset failures

## [0.4.3] - 2026-03-09

### Added
- `auth.password_cmd` for unattended relogin via external secret commands such as Doppler
- `auth-status` persisted recovery-state inspection
- `probe` for raw LOCO method inspection
- `profile-hints` for cached profile and revision hint inspection during LOCO reverse engineering
- `loco-blocked` for LOCO-backed block or hidden-style member inspection
- `friends --local` for a LOCO-derived partial friend graph built from known chats
- `profile --local` and `profile --chat-id <chat_id>` for LOCO-backed profile reads when REST profile paths are unhealthy
- `members --full` for richer chat-scoped GETMEM member data
- `profile-hints --app-state` and `--app-state-diff` for before/after KakaoTalk app-state snapshot comparison
- local-graph GETMEM chat metadata in `profile-hints`, including per-chat request tokens and member counts

### Changed
- `read` is now LOCO-first by default, with `--rest` for the older cache-backed path
- `chats` is now LOCO-first by default, with `--rest` for the older cache-backed path
- `members` is now LOCO-first by default, with `--rest` for the older REST member list
- `chatinfo` is now the primary room-info command; `loco-chatinfo` remains as a hidden compatibility alias
- `doctor --loco` is now the documented LOCO connectivity check; `loco-test` remains as a hidden compatibility alias
- auth recovery now uses explicit step outcomes (`unavailable`, `failed`, `recovered`) instead of implicit optional results

### Fixed
- preserved recovery fallback order when `password_cmd` is configured
- prevented missing relogin passwords from aborting the full auth recovery ladder
- avoided Tokio runtime panic during LOCO auth recovery

## [0.4.2] - 2026-03-08

### Fixed
- Homebrew-installed `openkakao-cli` now ships the same `send` CLI surface as `main`, including the default outgoing prefix behavior and `--no-prefix` / `-y` flags.

### Tests
- Added regression coverage for outgoing message prefix formatting and `send` flag parsing.

## [0.4.1] - 2026-03-07

### Security
- `loco_oneshot` TLS/Legacy 경로에 `MAX_FRAME_SIZE` 검증 추가 (악성 서버 OOM 방지)
- multi-frame 재조립 루프에 `total_needed` 상한 검증 추가
- 패스워드 로그 출력 제거 (기존: 앞 10자 노출 → 변경: 길이만 표시)
- 토큰 로그 prefix를 40자 → 8자로 축소
- 다운로드 파일명에 `sanitize_filename()` 적용 (path traversal 방지)
- 미디어 다운로드 URL 도메인 allowlist 검증 (`.kakao.com`, `.kakaocdn.net`만 허용)
- `email`, `refresh_token` 파라미터에 URL 인코딩 적용 (form body injection 방지)
- LOCO 서버 응답의 `port` 값 범위 검증 (`1~65535`)
- LOCO 패킷 `body_length`에 `MAX_BODY_SIZE` (100MB) 상한 체크 추가
- AES-GCM 프레임 수신에 `MAX_FRAME_SIZE` 검증 추가
- DER 파서에 bounds check 추가 (OOB read 방지)
- JPEG 파서에 `len < 2` 체크 추가 (무한루프 방지)
- credential 파일을 `OpenOptions::mode(0o600)` 으로 생성 (TOCTOU 제거)

### Added
- `send-file <chat_id> <file>` — LOCO SHIP+POST로 미디어/파일 전송 (사진/동영상/파일, 자동 타입 감지)
- `send-photo` — `send-file`의 alias
- `doctor`에 버전 드리프트 경고 — 설치된 KakaoTalk 버전과 저장된 credentials 버전 불일치 감지
- `watch --read-receipt` — 수신 메시지에 NOTIREAD 읽음 처리 전송
- `watch --max-reconnect N` — 연결 끊김 시 자동 재연결 (기본 5회, exponential backoff, CHANGESVR 대응)
- `watch --download-media [--download-dir DIR]` — 미디어 메시지 자동 다운로드 (사진/동영상/음성/이모티콘/파일)
- `download <chat_id> <log_id> [-o DIR]` — 특정 메시지의 미디어 첨부파일 다운로드
- `relogin --email` — 저장된 이메일 대신 직접 지정

## [0.3.0] - 2026-03-07

### Added
- `doctor [--loco]` — 설치 상태/토큰/연결 진단 커맨드
- `send` 커맨드에 `--yes`/`-y` 플래그 (확인 프롬프트 생략)
- `loco-read` 커맨드에 `--delay-ms`, `--force`, `--since`, `--cursor` 옵션
- `read` 커맨드에 `--before`, `--cursor`, `--since`, `--all` 페이지네이션 옵션
- `relogin --password` 옵션 (캐시된 비밀번호 대신 직접 입력)
- 오픈챗 안전장치 — `send`, `loco-read`에서 오픈챗 접근 시 `--force` 필수
- `loco-read --all`로 서버 보관 전체 히스토리 조회 (SYNCMSG 페이지네이션)
- `loco-chatinfo <chat_id>` — LOCO 채팅방 상세 정보

### Changed
- LOCO 암호화를 AES-128-CFB (encrypt_type=2) → **AES-128-GCM** (encrypt_type=3)으로 마이그레이션
- LOCO 인증에 login.json access_token (65자) 사용 — Cache.db REST 토큰(138자) 대신
- Cache.db 의존성 제거 — LOCO 커맨드는 더 이상 Cache.db에 접근하지 않음
- -950 토큰 만료 시 자동 재로그인 시도

### Removed
- **Python CLI 제거** (`openkakao/` 디렉토리, `pyproject.toml`, `login_test.py`, `refresh_and_login.py`, `test_connection.py`)
  — Rust CLI (`openkakao-cli`)가 모든 기능을 대체

## [0.2.0-beta] - 2026-03-04

### Added (openkakao-cli)
- `send <chat_id> "메시지"` — LOCO WRITE로 메시지 전송
- `watch [--chat-id ID] [--raw]` — 실시간 메시지 수신
- `loco-read <chat_id> [-n count] [--all]` — SYNCMSG 기반 채팅 히스토리 조회
- `loco-chats [--all]` — LOCO LCHATLIST로 채팅방 목록 조회
- `loco-members <chat_id>` — 채팅방 멤버 조회
- `relogin [--fresh-xvc]` — login.json + X-VC로 토큰 자동 갱신
- Homebrew formula (`brew install openkakao-cli`)

### Fixed
- LOCO LOGINLIST -950 해결 (login.json으로 fresh access_token 발급)
- SYNCMSG pagination 안정화 (cnt=50, max 필수)

## [0.2.0] - 2026-02-26

### Added (openkakao — Python, 현재 제거됨)
- `openkakao chats` — 채팅방 목록 조회 (pilsner REST API)
- `openkakao read <chat_id>` — 메시지 읽기 (페이징 지원)
- `openkakao members <chat_id>` — 채팅방 멤버 조회
- `openkakao scrap <url>` — 링크 프리뷰
- `openkakao friends --hidden` — 숨긴 친구 표시 옵션
- `openkakao chats --unread` — 안 읽은 채팅방 필터
- `openkakao chats --all` — 전체 채팅방 페이징 조회
- REST API: `get_chats()`, `get_all_chats()`, `get_messages()`, `get_chat_members()`
- REST API: `add_favorite()`, `remove_favorite()`, `hide_friend()`, `unhide_friend()`
- REST API: `get_friend_profile()`, `get_profiles()`, `get_scrap_preview()`
- talk-pilsner.kakao.com 엔드포인트 발견 및 통합
- CLAUDE.md 에이전트 핸드오프 문서
- docs/TECHNICAL_REFERENCE.md 기술 레퍼런스

### Changed
- 버전 0.1.0 → 0.2.0
- MyProfile 데이터클래스에 `profile_image_url`, `background_image_url` 필드 추가
- `_request()` 메서드가 GET 요청 시 body를 전송하지 않도록 수정

## [0.1.0] - 2026-02-26

### Added
- 초기 릴리스
- `openkakao auth` — 토큰 상태 확인
- `openkakao login --save` — macOS 캐시에서 인증 정보 추출
- `openkakao me` — 내 프로필 보기
- `openkakao friends` — 친구 목록 (즐겨찾기/검색 지원)
- `openkakao settings` — 계정 설정
- OAuth 토큰 자동 추출 (NSURLCache/Cache.db)
- LOCO 프로토콜 구현 (CHECKIN 성공, LOGINLIST -950 블로커)
- RSA-2048 OAEP(SHA-1) + AES-128-CFB 암호화
- BSON 패킷 인코더/디코더

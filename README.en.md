<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/banner-en-dark.svg">
  <img src="assets/readme/banner-en-light.svg" alt="openkakao: an unofficial open-source macOS CLI that reads KakaoTalk, sends, then checks the screen" width="100%">
</picture>

[한국어](README.md) · **English**

# Let your AI agent<br>handle your KakaoTalk

A command-line tool for the KakaoTalk Mac app you are already signed in to.<br>
It reads, sends and tidies up while you keep working.<br>
Every message it sends is read back from the screen.

<a href="#getting-started"><img src="assets/readme/button-install-en.svg" alt="Install" height="40"></a>
<a href="#for-ai-agents"><img src="assets/readme/button-agents-en.svg" alt="Connect an agent" height="40"></a>
<a href="skills/openkakao-cli/SKILL.md"><img src="assets/readme/button-docs-en.svg" alt="Command docs" height="40"></a>

[![CI](https://img.shields.io/github/actions/workflow/status/JungHoonGhae/openkakao-cli/openkakao-cli-ci.yml?branch=main&label=ci)](https://github.com/JungHoonGhae/openkakao-cli/actions/workflows/openkakao-cli-ci.yml)
[![Release](https://img.shields.io/github/v/release/JungHoonGhae/openkakao-cli?label=release)](https://github.com/JungHoonGhae/openkakao-cli/releases/latest)
[![MIT License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

<img src="assets/demo.gif" alt="Real screen: a client asks for a quote on KakaoTalk, and Claude Code uses openkakao to send the quote PDF and schedule image, reply with a summary and react" width="100%">

<sub>Real screen at 8x speed. The chat is a demo chat; personal names and file lists are hidden.</sub>

</div>

## Why openkakao

One tool, three ways to use it:

- **By hand.** Read chats, send files and search old messages from the terminal.
- **Through an AI agent.** Say "sum up my unread KakaoTalk messages" and Claude Code or Codex runs the commands.
- **Over SSH.** Connect from your phone or another computer and use KakaoTalk on your Mac at home or work.

## What makes it different

- **The official app, as it is.** No extra login, no direct traffic to Kakao's servers, no database decryption.
- **Your screen stays yours.** By default it never brings KakaoTalk to the front and never touches your keyboard or mouse.
- **It checks what it sent.** A send counts only when the new bubble shows on screen. If it cannot confirm, it says so and stops.
- **Fast.** Sending a text and confirming it took 0.5 to 0.7 s; reading the last 20 messages took 0.3 to 0.5 s.

<sub>Measured on a Mac Studio with KakaoTalk 26.8, releases 1.14 to 1.18. [Measurements](bench/results.csv)</sub>

<details>
<summary><b>How it works</b></summary>

It reads and presses only what KakaoTalk exposes through macOS Accessibility. Before it starts, it checks that the running app carries Kakao's official code signature. It is fast because it reads the app's UI structure directly instead of capturing the screen and matching images.

Each action has its own test for success.

| Action | Counts as done when |
|---|---|
| Text | the new bubble appears |
| Photo or file | the upload finishes and shows 공유 (share) |
| Edit | the bubble shows 수정됨 (edited) |
| Reaction | the reaction count goes up |

A KakaoTalk window on another desktop (Space) is read and sent text where it is.

</details>

## What it can do

<p align="center">
  <img src="assets/readme/card-read-en.svg" alt="Example: ax-read printing the last 3 messages of a family chat" width="410">
  <img src="assets/readme/card-send-en.svg" alt="Example: local-send, with the sent bubble found on screen" width="410">
  <img src="assets/readme/card-approve-en.svg" alt="Example: an agent proposes a message with safe-send and a person approves it with a 12-character code" width="410">
  <img src="assets/readme/card-watch-en.svg" alt="Example: notif-watch printing one JSON line per new message" width="410">
</p>

<p align="center"><sub>Example drawings with made-up chats. The output is shortened.</sub></p>

- **Read:** recent messages (`ax-read`), unread chats (`ax-chats --unread`), incoming messages (`notif-watch`)
- **Send:** text (`local-send`), photos (`local-send-photo`), files (`local-send-file`)
- **Reply, edit, delete, react (experimental):** `local-reply`, `local-edit`, `local-delete`, `local-react`
- **History:** back up a whole chat (`ax-export`) and search it (`ax-search`)
- **Tidy up:** mark as read (`local-mark-read`), block ad channels (`ax-friend --block`), leave chats (`local-leave-chat`)
- **Friends:** find them (`ax-friends`), birthdays (`ax-friends --birthdays`), memos and opening a 1:1 chat (`ax-friend`)
- **Your own tone:** it learns how you write in each chat (`style`)
- **Propose and approve:** the agent proposes, a person approves (`safe-send`)
- **Set up and check:** `init`, `doctor`, and signing a signed-out KakaoTalk back in (`ax-login`)

Every command takes `--json` and `--help`. All options and error codes are in [SKILL.md](skills/openkakao-cli/SKILL.md).

## Getting started

You need macOS with KakaoTalk for Mac running and signed in.

### 1. Install

```bash
curl -fsSL https://raw.githubusercontent.com/JungHoonGhae/openkakao-cli/main/install.sh | sh
openkakao-cli init
```

`init` checks Accessibility and sign-in, registers the chats you want to send to, and can install the agent skill. It is safe to re-run.

> [!WARNING]
> Registered chats can be sent to right away, with no approval step. Register only chats that are fine to send to. See [Safeguards](#safeguards).

<details>
<summary><b>Homebrew, updates and install location</b></summary>

```bash
brew tap JungHoonGhae/openkakao
brew trust --formula junghoonghae/openkakao/openkakao-cli
brew install openkakao-cli
openkakao-cli init
```

`brew trust` is required since Homebrew 7.

The [install script](install.sh) downloads the latest release binary, checks its checksum and puts it in `~/.local/bin`. If that folder is not on your PATH, it prints the line to add. Run the same line again to update.

</details>

### 2. Read and send

```bash
# Read-only checks
openkakao-cli doctor

# Read recent messages
openkakao-cli ax-read "Family" -n 20

# Preview what would go out, then send
openkakao-cli local-send "Family" "I'll call after the meeting" --dry-run
openkakao-cli local-send "Family" "I'll call after the meeting"

# Send a file, search a chat's whole history
openkakao-cli local-send-file "Mina" ~/Downloads/quote.pdf
openkakao-cli ax-search "Mina" "contract"
```

- Write a chat's name exactly as KakaoTalk shows it. When several chats share a name, it waits until you pick one.
- Add `--open-if-needed` for a chat whose window is closed. **A chat opened this way is marked as read.**
- `ax-chats --unread` takes about 20 s with hundreds of chats.

### 3. Use it over SSH (optional)

```bash
ssh my-mac '~/.local/bin/openkakao-cli ax-chats --unread'
```

On the Mac that runs KakaoTalk, grant Accessibility to `/usr/libexec/sshd-keygen-wrapper` once. After that, every SSH session can control that Mac's screen, so allow key-only SSH logins. The Touch ID prompt for an unregistered chat appears on that Mac's screen.

## For AI agents

Install the skill and just say what you want. Any agent that runs shell commands works: Claude Code, Codex, OpenClaw, Cursor.

```bash
npx skills add JungHoonGhae/openkakao-cli
```

To hand over the setup too, paste this to your agent.

```text
Install openkakao-cli on this Mac and help me with KakaoTalk.

1. Read the README and install.sh at https://github.com/JungHoonGhae/openkakao-cli and install it.
2. Run `openkakao-cli doctor --ax-only` and tell me about any permission I have to turn on myself.
3. Ask me which chats you may send to. Register only those with
   `openkakao-cli init --yes --allow-chat "chat name" --skill claude`.
   If you are Codex, use `--skill codex`.
4. Only propose messages with `openkakao-cli safe-send propose`, then stop. I will approve them.
5. If a result is `delivery_uncertain`, do not send again. Tell me.
```

Then try asking:

> Sum up the KakaoTalk messages since lunch. In the family chat, reply in my tone: "I'll call after the meeting."

> Mark the unread channels that hold only ads as read. Tell me about order and payment notices first.

> Find "contract" in the whole history of my chat with Mina.

> Tell me whose birthday it is today, and draft the greetings to send.

<details>
<summary><b>For agent builders: JSON output, errors, waiting for messages</b></summary>

- **Failures are JSON too.** With `--json`, a failed command prints one object like the one below and exits with code 1. `disposition` tells whether a retry is safe.
- **It can wait for new messages.** `openkakao-cli --json notif-watch` prints one line per incoming message. It reads macOS notifications, so the chat window can stay closed.
- **The skill updates with the CLI.** The [skill](skills/openkakao-cli/SKILL.md) lives in this repository and ships with every CLI release. `openkakao-cli init` can install it too.

```json
{
  "error": {
    "code": "chat_window_not_open",
    "message": "…",
    "fix": "…",
    "disposition": { "delivery": "not_delivered", "retry": "safe" }
  }
}
```

</details>

## Safeguards

> [!WARNING]
> The list of registered chats is a config file your account can write. Shells and agents on this Mac **can send to registered chats without a prompt.**

- **You choose where it may send.** Any unregistered chat needs Touch ID or the login password on that Mac for every send.
- **It shows the chat before it sends.** Member count, recent senders and last activity, plus the three newest messages when the chat is not registered.
- **You can limit it to proposals.** A message proposed with `safe-send` goes out only after a person types its 12-character code in a terminal.
- **No guessing.** When several chats share a name, it stops. A half-written draft in the composer is never cleared without your say.
- **No second send.** It never retries on its own, even when it could not confirm a message, so a message never goes out twice.
- **What cannot be undone is stricter.** Leaving a chat needs Touch ID. Only channels can be blocked, never a person.
- **It leaves a mark.** Messages sent by the tool end with a small signature line and an invisible watermark. You can send without the signature if you prefer: turn it off in the config for every chat (`signature = ""`) or for chosen chats (`no_signature_chats`).

The option that skips the Touch ID check works only where a person allowed it in the config file.

### Good to know

- **macOS only.** KakaoTalk for Mac must be running and signed in. If it gets signed out, `ax-login` signs it back in with the password you saved in the keychain.
- **`ax-read` reads only the recent messages drawn in the chat window.** For the whole history, use `ax-export` or `ax-search`.
- **Reply, edit, delete and react are experimental.** They were built and measured on KakaoTalk 26.8 and 26.9. When an update changes the screen, they stop with an error code instead of guessing.
- **A chat window on another desktop cannot take files, photos or exports.** Text, replies, edits and deletes work there.
- **The old server-login and LOCO commands are deprecated.** Commands such as `login`, `send`, `read` and `watch` do not work on recent KakaoTalk builds. The research is kept in the [protocol docs](https://openkakao.vercel.app/docs/protocol/overview).

## How it compares

People automate KakaoTalk in five broad ways. openkakao drives the official app through Accessibility.

<details>
<summary><b>Show the comparison table</b> (checked 2026-11-07)</summary>

The table only carries what each project states in its own README and docs. "Not stated" marks what their docs do not settle.

| Approach | Project | Own login | Reads local DB | Takes keyboard/mouse | Sends | Verifies send | Platform |
|---|---|---|---|---|---|---|---|
| Protocol (LOCO) client that signs in as another device | [node-kakao](https://github.com/storycraft/node-kakao) | Yes, registers a sub-device | No | No | Yes | Not stated | Node.js library, marked not maintained |
| | [KiwiTalk](https://github.com/KiwiTalk/KiwiTalk) | Yes, its own login screen | No | No | Not stated | Not stated | Desktop app for OSes without KakaoTalk (Ubuntu, Arch…) |
| Reads the local encrypted DB | [kakaocli](https://github.com/silver-flight-group/kakaocli) | No, auto-signs in the official app | Yes, read-only (Full Disk Access) | Not stated | Yes, via Accessibility | Not stated | macOS 14+ |
| Mouse/keyboard macro on the screen | [kakaotalk_automation](https://github.com/rainmankim/kakaotalk_automation) (pyautogui) | No, the official app | No | Yes, clicks and types where screen images match | Yes | Not stated | Not stated |
| Android bot bridge | [remote-kakao](https://github.com/remote-kakao/core) | No, KakaoTalk on the phone | Not stated | Not stated | Yes | Not stated | Android phone (KakaoTalk, MessengerBot) + Node.js |
| Accessibility on the official app | [kmsg](https://github.com/channprj/kmsg) | No | No | Regular commands may activate KakaoTalk (not `--background-safe` reads) | Yes, text and images | Not stated | macOS 13+ |
| | [katok](https://github.com/sunghyun-k/katok-cli) | No | No | Not stated | Yes, text | Not stated | macOS 13+ |
| | **openkakao-cli** | No | No | No (default paths) | Yes: text, photos, files, replies, edits, deletes, reactions | Yes, reads the result back from the screen | macOS |

kakaocli is a hybrid: it reads through the database and sends through Accessibility. openkakao's Accessibility automation also started from kakaocli (see [Contributing](#contributing)).

</details>

## Docs

- [SKILL.md](skills/openkakao-cli/SKILL.md): every command and option, error codes and their fixes
- [Send and read reference](https://openkakao.vercel.app/docs/cli/local-send): `local-send`, `local-send-photo`, `ax-read`
- [CHANGELOG](CHANGELOG.md): what changed in each version

If something is stuck, start with `openkakao-cli doctor` (read-only).

## Contributing

Bug reports and PRs are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md) first and follow the [Code of Conduct](CODE_OF_CONDUCT.md). Development builds use `cargo build --release`.

Thank you to everyone who helped build it.

<a href="https://github.com/twoimo"><img src="https://github.com/twoimo.png?size=96" alt="@twoimo" width="48" height="48"></a>
<a href="https://github.com/e-jung"><img src="https://github.com/e-jung.png?size=96" alt="@e-jung" width="48" height="48"></a>
<a href="https://github.com/NetRiceCake"><img src="https://github.com/NetRiceCake.png?size=96" alt="@NetRiceCake" width="48" height="48"></a>
<a href="https://github.com/zinoopark"><img src="https://github.com/zinoopark.png?size=96" alt="@zinoopark" width="48" height="48"></a>
<a href="https://github.com/iyeaaa"><img src="https://github.com/iyeaaa.png?size=96" alt="@iyeaaa" width="48" height="48"></a>
<a href="https://github.com/mickb0t-cell"><img src="https://github.com/mickb0t-cell.png?size=96" alt="@mickb0t-cell" width="48" height="48"></a>

[@twoimo](https://github.com/twoimo) ([#36](https://github.com/JungHoonGhae/openkakao-cli/pull/36)) ·
[@e-jung](https://github.com/e-jung) ([#51](https://github.com/JungHoonGhae/openkakao-cli/pull/51), [#57](https://github.com/JungHoonGhae/openkakao-cli/pull/57)) ·
[@NetRiceCake](https://github.com/NetRiceCake) ([#60](https://github.com/JungHoonGhae/openkakao-cli/pull/60)) ·
[@zinoopark](https://github.com/zinoopark) ([#62](https://github.com/JungHoonGhae/openkakao-cli/pull/62)) ·
[@iyeaaa](https://github.com/iyeaaa) ([#102](https://github.com/JungHoonGhae/openkakao-cli/issues/102), [#103](https://github.com/JungHoonGhae/openkakao-cli/pull/103)) ·
[@mickb0t-cell](https://github.com/mickb0t-cell) ([#16](https://github.com/JungHoonGhae/openkakao-cli/pull/16))

**Code we ported or learned from**

- [kakaocli](https://github.com/silver-flight-group/kakaocli) (MIT): `local-send`'s Accessibility automation was ported to Rust from it.
- [Peekaboo](https://github.com/openclaw/Peekaboo) (MIT): the `CGEventPostToPid` event delivery follows it.
- [AltTab](https://github.com/lwouis/alt-tab-macos): the lookup of windows on other desktops follows it.

If this project helps you, you can support it on [Buy Me a Coffee](https://www.buymeacoffee.com/lucas.ghae).

## Security

Found a vulnerability? Report it through [GitHub private reporting](https://github.com/JungHoonGhae/openkakao-cli/security/advisories/new), not a public issue. Details are in [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). Unofficial project; not affiliated with or endorsed by Kakao Corp.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/banner-en-dark-mobile.svg">
  <source media="(max-width: 640px)" srcset="assets/readme/banner-en-light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/banner-en-dark.svg">
  <img src="assets/readme/banner-en-light.svg" alt="openkakao: agents handle the chat, you make the call. Unofficial open-source macOS CLI" width="100%">
</picture>

[한국어](README.md) · **English**

# The KakaoTalk CLI<br>for AI agents

It reads and sends through the KakaoTalk Mac app you are already signed in to.<br>
You choose the chats. It checks every sent message on screen.

[Get started](#getting-started) · [Connect an agent](#ai-native-ready-for-your-agent) · [Safeguards](#safe-when-in-doubt-it-stops) · [Command docs](skills/openkakao-cli/SKILL.md)

[![CI](https://img.shields.io/github/actions/workflow/status/JungHoonGhae/openkakao-cli/openkakao-cli-ci.yml?branch=main&style=flat-square&label=ci&labelColor=27272A)](https://github.com/JungHoonGhae/openkakao-cli/actions/workflows/openkakao-cli-ci.yml)
[![Release](https://img.shields.io/github/v/release/JungHoonGhae/openkakao-cli?style=flat-square&label=release&labelColor=27272A&color=52525B)](https://github.com/JungHoonGhae/openkakao-cli/releases/latest)
[![MIT License](https://img.shields.io/badge/license-MIT-52525B?style=flat-square&labelColor=27272A)](LICENSE)

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/tour-en-dark-mobile.gif">
  <source media="(max-width: 640px)" srcset="assets/readme/tour-en-light-mobile.gif">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/tour-en-dark.gif">
  <img src="assets/readme/tour-en-light.gif" alt="A tour of openkakao: Ask, Propose, Approve, Verify, Stop, Wait. The agent reads unread chats and proposes a reply, a person approves it with a code and Touch ID, and the new bubble is verified on screen" width="100%">
</picture>

<sub>The drawings on this page are redrawn screens with made-up chats. JSON is wrapped and shortened.</sub>

</div>

## AI native: ready for your agent

Install the skill and just say what you want. Any agent that runs shell commands works: Claude Code, Codex, OpenClaw, Cursor.

```bash
npx skills add JungHoonGhae/openkakao-cli
```

> Sum up the KakaoTalk messages since lunch. In the family chat, reply in my tone: "I'll call after the meeting."

> Find "contract" in the whole history of my chat with Mina.

> Tell me whose birthday it is today, and draft the greetings to send.

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/agent-en-dark-mobile.svg">
  <source media="(max-width: 640px)" srcset="assets/readme/agent-en-light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/agent-en-dark.svg">
  <img src="assets/readme/agent-en-light.svg" alt="The JSON an agent gets and its next move: propose a reply to a new message, open the chat and retry when retry is safe, stop and tell a person when it is unsafe" width="100%">
</picture>

- **Results and errors are JSON.** An error's `disposition` says whether a retry is safe.
- **It waits for new messages.** `notif-watch` reads macOS notifications and prints one line per incoming message, even with the chat window closed.
- **Proposing and approving are separate.** The agent runs `safe-send propose`; a person runs `safe-send approve`.
- **It stays out of your way.** By default it never brings KakaoTalk to the front and never touches your keyboard or mouse.

<a name="safeguards"></a>

## Safe: when in doubt, it stops

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/safety-en-dark-mobile.svg">
  <source media="(max-width: 640px)" srcset="assets/readme/safety-en-light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/safety-en-dark.svg">
  <img src="assets/readme/safety-en-light.svg" alt="What one message goes through: the app, chat, composer, permission and text are checked in turn, then Send is pressed and the new bubble is verified on screen. If any check fails, Send is never pressed, and an unconfirmed message is not sent again" width="100%">
</picture>

- **The official app only.** This tool does not connect to Kakao's servers and does not open KakaoTalk's chat database. It reads and presses the app's own screen through macOS Accessibility.
- **You choose where it may send.** An unregistered chat needs Touch ID or the login password on that Mac. Before sending, it shows the member count and recent senders, plus the three newest messages when the chat is not registered.
- **You can limit it to proposals.** A message proposed with `safe-send` goes out only after a person types its 12-character code in a terminal.
- **It checks after sending.** A send counts only when the new bubble shows. Photos and files count once the upload finishes.
- **It does not send again.** If it cannot confirm, it reports `delivery_uncertain` and stops. There is no automatic retry.
- **It leaves a mark.** Messages sent by the tool end with a small signature line and an invisible watermark. Turn the signature off in the config for every chat (`signature = ""`) or for chosen chats (`no_signature_chats`).

> [!WARNING]
> **Registered chats can be sent to right away, with no approval step.** The list is a config file your account can write, so this also holds for shells and agents on this Mac. Register only chats that are fine to send to.

The options that skip the Touch ID check, or reuse one approval for a short time, are off by default and work only once enabled in the config file.

## Getting started

You need macOS with KakaoTalk for Mac running and signed in.

```bash
curl -fsSL https://raw.githubusercontent.com/JungHoonGhae/openkakao-cli/main/install.sh | sh
openkakao-cli init
```

`init` checks Accessibility and sign-in, registers the chats you want to send to, and can install the agent skill. It is safe to re-run.

```bash
# Read recent messages
openkakao-cli ax-read "Family" -n 20

# Preview what would go out, then send
openkakao-cli local-send "Family" "I'll call after the meeting" --dry-run
openkakao-cli local-send "Family" "I'll call after the meeting"
```

- Write a chat's name exactly as KakaoTalk shows it.
- Add `--open-if-needed` for a chat whose window is closed. **A chat opened this way is marked as read.** With several displays, it opens on the one KakaoTalk's main window is on.

<details>
<summary><b>Let your agent do the setup</b></summary>

Paste this to your agent.

```text
Install openkakao-cli on this Mac and help me with KakaoTalk.

1. Read the README and install.sh at https://github.com/JungHoonGhae/openkakao-cli and install it.
2. Run `openkakao-cli doctor` and tell me about any permission I have to turn on myself.
3. Ask me which chats you may send to. Register only those with
   `openkakao-cli init --yes --allow-chat "chat name" --skill claude`.
   If you are Codex, use `--skill codex`.
4. Only propose messages with `openkakao-cli safe-send propose`, then stop. I will approve them.
5. If a result is `delivery_uncertain`, do not send again. Tell me.
```

</details>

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

<details>
<summary><b>Use it over SSH</b></summary>

```bash
ssh my-mac '~/.local/bin/openkakao-cli ax-chats --unread'
```

On the Mac that runs KakaoTalk, grant Accessibility to `/usr/libexec/sshd-keygen-wrapper` once. After that, every SSH session can control that Mac's screen, so allow key-only SSH logins. The Touch ID prompt for an unregistered chat appears on that Mac's screen.

</details>

## What it can do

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

<img src="assets/demo.gif" alt="Real screen: a client asks for a quote on KakaoTalk, and Claude Code uses openkakao to send the quote PDF and schedule image, reply with a summary and react" width="100%">

<sub>Real screen at 8x speed. The chat is a demo chat; personal names and file lists are hidden.</sub>

Sending a text and confirming it took 0.5 to 0.7 s; reading the last 20 messages took 0.3 to 0.5 s.<br>
<sub>Measured on a Mac Studio with KakaoTalk 26.8, releases 1.14 to 1.18. [Measurements](bench/results.csv)</sub>

### Good to know

- **macOS only.** KakaoTalk for Mac must be running and signed in. If it gets signed out, `ax-login` signs it back in with the password you saved in the keychain.
- **`ax-read` reads only the recent messages drawn in the chat window.** For the whole history, use `ax-export` or `ax-search`.
- **Reply, edit, delete and react are experimental.** They were built and measured on KakaoTalk 26.8 and 26.9. When an update changes the screen, they stop with an error code instead of guessing.
- **A chat window on another desktop cannot take files, photos or exports.** Text, replies, edits and deletes work there.
- **`ax-chats --unread`** takes about 20 s with hundreds of chats.

If something is stuck, start with `openkakao-cli doctor` (read-only). [CHANGELOG](CHANGELOG.md) lists what changed in each version.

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

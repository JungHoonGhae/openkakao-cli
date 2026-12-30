<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/banner-ko-dark.svg">
  <img src="assets/readme/banner-ko-light.svg" alt="openkakao: 카톡을 읽고, 보내고, 화면에서 다시 확인하는 비공식 오픈소스 macOS CLI" width="100%">
</picture>

**한국어** · [English](README.en.md)

# 카톡 확인부터 답장까지<br>AI 에이전트에게 맡기세요

이미 로그인된 카카오톡 Mac 앱을 그대로 쓰는 명령줄 도구입니다.<br>
하던 일을 방해하지 않고 읽고, 보내고, 정리합니다.<br>
보낸 메시지는 화면에서 다시 읽어 확인합니다.

<a href="#시작하기"><img src="assets/readme/button-install-ko.svg" alt="설치하기" height="40"></a>
<a href="#ai-에이전트에서-쓰기"><img src="assets/readme/button-agents-ko.svg" alt="에이전트에 연결" height="40"></a>
<a href="skills/openkakao-cli/SKILL.md"><img src="assets/readme/button-docs-ko.svg" alt="명령 문서" height="40"></a>

[![CI](https://img.shields.io/github/actions/workflow/status/JungHoonGhae/openkakao-cli/openkakao-cli-ci.yml?branch=main&label=ci)](https://github.com/JungHoonGhae/openkakao-cli/actions/workflows/openkakao-cli-ci.yml)
[![Release](https://img.shields.io/github/v/release/JungHoonGhae/openkakao-cli?label=release)](https://github.com/JungHoonGhae/openkakao-cli/releases/latest)
[![MIT License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

<img src="assets/demo.gif" alt="실제 화면: 고객이 카톡으로 견적을 물으면 Claude Code가 openkakao로 견적서 PDF와 일정표 이미지를 보내고, 요약 답장과 리액션까지 합니다" width="100%">

<sub>실제 화면, 8배속. 데모용 대화방이며 개인 이름과 파일 목록은 가렸습니다.</sub>

</div>

## 왜 openkakao인가요

하나의 도구를 상황에 맞게 씁니다. 쓰는 방법은 세 가지입니다.

- **직접 명령으로.** 터미널에서 대화를 읽고, 파일을 보내고, 지난 대화를 찾습니다.
- **AI 에이전트로.** "안 읽은 카톡 요약해 줘"라고 말하면 Claude Code나 Codex가 명령을 대신 실행합니다.
- **밖에서 SSH로.** 휴대폰이나 다른 컴퓨터로 접속해 집이나 사무실 Mac의 카카오톡을 씁니다.

## 무엇이 다른가요

- **공식 앱을 그대로 씁니다.** 추가 로그인도, 카카오 서버와의 직접 통신도, 대화 DB 복호화도 없습니다.
- **화면을 뺏지 않습니다.** 기본 동작은 카카오톡을 앞으로 띄우지 않고, 키보드와 마우스도 건드리지 않습니다.
- **보낸 결과를 확인합니다.** 화면에 새 말풍선이 보여야 성공입니다. 확인하지 못하면 그렇다고 알리고 멈춥니다.
- **빠릅니다.** 텍스트를 보내고 확인하는 데 0.5\~0.7초, 최근 메시지 20개를 읽는 데 0.3\~0.5초가 걸렸습니다.

<sub>측정 조건: Mac Studio, 카카오톡 26.8, 1.14\~1.18 릴리스. [측정 기록](bench/results.csv)</sub>

<details>
<summary><b>어떻게 동작하나요</b></summary>

macOS 손쉬운 사용(Accessibility)으로 카카오톡이 보여 주는 화면만 읽고 누릅니다. 시작하기 전에 실행 중인 앱이 카카오의 공식 코드 서명을 가졌는지 확인합니다. 화면을 캡처해 이미지로 맞춰 보지 않고 앱의 UI 구조를 바로 읽기 때문에 빠릅니다.

동작마다 성공을 확인하는 기준이 있습니다.

| 동작 | 성공 기준 |
|---|---|
| 텍스트 | 새 말풍선이 생김 |
| 사진·파일 | 업로드가 끝나 '공유' 버튼이 뜸 |
| 수정 | '수정됨'이 붙음 |
| 리액션 | 리액션 수가 늘어남 |

카카오톡 창이 다른 데스크톱(Space)에 있어도 그 자리에서 읽고 텍스트를 보냅니다.

</details>

## 할 수 있는 일

<p align="center">
  <img src="assets/readme/card-read-ko.svg" alt="예시: ax-read로 가족 방의 최근 메시지 3개를 읽은 화면" width="410">
  <img src="assets/readme/card-send-ko.svg" alt="예시: local-send로 보낸 메시지의 말풍선을 화면에서 확인하는 모습" width="410">
  <img src="assets/readme/card-approve-ko.svg" alt="예시: 에이전트가 safe-send로 메시지를 제안하고 사람이 12자리 코드로 승인하는 화면" width="410">
  <img src="assets/readme/card-watch-ko.svg" alt="예시: notif-watch가 새 메시지를 한 줄에 하나씩 JSON으로 내보내는 화면" width="410">
</p>

<p align="center"><sub>지어낸 대화로 만든 예시 그림입니다. 출력은 줄여서 옮겼습니다.</sub></p>

- **읽기:** 최근 대화(`ax-read`), 안 읽은 방 목록(`ax-chats --unread`), 새 메시지 알아채기(`notif-watch`)
- **보내기:** 텍스트(`local-send`), 사진(`local-send-photo`), 파일(`local-send-file`)
- **답장·수정·삭제·리액션(실험 기능):** `local-reply`, `local-edit`, `local-delete`, `local-react`
- **기록:** 전체 대화 백업(`ax-export`)과 검색(`ax-search`)
- **정리:** 읽음 처리(`local-mark-read`), 광고 채널 차단(`ax-friend --block`), 방 나가기(`local-leave-chat`)
- **친구:** 찾기(`ax-friends`), 생일(`ax-friends --birthdays`), 메모와 1:1 채팅 열기(`ax-friend`)
- **내 말투로 쓰기:** 방마다 다른 말투를 배웁니다(`style`)
- **제안과 승인:** 에이전트는 제안만 하고 사람이 승인합니다(`safe-send`)
- **설정과 점검:** `init`, `doctor`, 로그아웃된 카카오톡 다시 로그인(`ax-login`)

모든 명령에 `--json`과 `--help`가 있습니다. 전체 옵션과 오류 코드는 [SKILL.md](skills/openkakao-cli/SKILL.md)에 있습니다.

## 시작하기

macOS에서 카카오톡 Mac 앱을 실행하고 로그인해 두세요.

### 1. 설치

```bash
curl -fsSL https://raw.githubusercontent.com/JungHoonGhae/openkakao-cli/main/install.sh | sh
openkakao-cli init
```

`init`이 손쉬운 사용 권한과 로그인 상태를 점검하고, 보낼 방을 등록하고, 원하면 에이전트 스킬도 설치합니다. 여러 번 실행해도 안전합니다.

> [!WARNING]
> 등록한 방에는 확인 절차 없이 바로 보낼 수 있습니다. 정말 보내도 되는 방만 등록하세요. 자세한 내용은 [안전장치](#안전장치)에 있습니다.

<details>
<summary><b>Homebrew로 설치하기, 업데이트, 설치 위치</b></summary>

```bash
brew tap JungHoonGhae/openkakao
brew trust --formula junghoonghae/openkakao/openkakao-cli
brew install openkakao-cli
openkakao-cli init
```

`brew trust`는 Homebrew 7부터 필요합니다.

[설치 스크립트](install.sh)는 최신 릴리스 바이너리를 받아 체크섬을 확인하고 `~/.local/bin`에 넣습니다. 이 폴더가 PATH에 없으면 추가할 줄을 알려 줍니다. 업데이트할 때도 같은 줄을 다시 실행하면 됩니다.

</details>

### 2. 읽고 보내기

```bash
# 읽기 전용 점검
openkakao-cli doctor

# 최근 메시지 읽기
openkakao-cli ax-read "가족" -n 20

# 무엇이 나갈지 미리 보고, 보내기
openkakao-cli local-send "가족" "회의 끝나고 전화할게" --dry-run
openkakao-cli local-send "가족" "회의 끝나고 전화할게"

# 파일 보내기, 전체 기록에서 찾기
openkakao-cli local-send-file "김대리" ~/Downloads/견적서.pdf
openkakao-cli ax-search "김대리" "계약서"
```

- 방 이름은 카카오톡에 보이는 그대로 적습니다. 이름이 같은 방이 여럿이면 고를 때까지 멈춥니다.
- 창이 닫힌 방은 `--open-if-needed`를 붙이면 열어서 처리합니다. **이렇게 연 방은 읽음 처리됩니다.**
- `ax-chats --unread`는 방이 수백 개면 20초쯤 걸립니다.

### 3. 밖에서 SSH로 쓰기 (선택)

```bash
ssh my-mac '~/.local/bin/openkakao-cli ax-chats --unread'
```

카카오톡이 켜진 Mac에서 `/usr/libexec/sshd-keygen-wrapper`에 손쉬운 사용 권한을 한 번 주세요. 그 뒤로는 모든 SSH 접속이 그 Mac의 화면을 조작할 수 있으니, SSH는 키로만 접속하게 해 두세요. 등록하지 않은 방으로 보낼 때 뜨는 Touch ID 창은 그 Mac 화면에 나타납니다.

## AI 에이전트에서 쓰기

스킬을 설치하고 평소처럼 말하면 됩니다. Claude Code, Codex, OpenClaw, Cursor처럼 셸 명령을 실행하는 에이전트에서 쓸 수 있습니다.

```bash
npx skills add JungHoonGhae/openkakao-cli
```

설치부터 맡기려면 아래 글을 에이전트에게 붙여 넣으세요.

```text
이 Mac에 openkakao-cli를 설치하고 카카오톡 일을 도와줘.

1. https://github.com/JungHoonGhae/openkakao-cli 의 README와 install.sh를 읽고 설치해.
2. `openkakao-cli doctor --ax-only`로 점검하고, 내가 직접 켜야 할 권한이 있으면 알려 줘.
3. 메시지를 보내도 되는 방 이름을 나에게 물어봐. 내가 말한 방만
   `openkakao-cli init --yes --allow-chat "방 이름" --skill claude`로 등록해.
   네가 Codex면 `--skill codex`를 써.
4. 메시지는 `openkakao-cli safe-send propose`로 제안만 하고 멈춰. 승인은 내가 할게.
5. 결과가 `delivery_uncertain`이면 다시 보내지 말고 나에게 알려 줘.
```

그다음에는 이렇게 말해 보세요.

> 점심 이후에 온 카톡 요약해 줘. 가족방에는 내 말투로 "회의 끝나고 전화할게"라고 답해 줘.

> 안 읽은 방 중에 광고만 쌓인 채널은 읽음 처리해 줘. 주문·결제 알림은 먼저 알려 주고.

> 김대리 방 전체 기록에서 "계약서"를 찾아 줘.

> 오늘 생일인 친구를 알려 주고, 보낼 인사말 초안을 써 줘.

<details>
<summary><b>에이전트를 만드는 분께: JSON 출력, 오류, 새 메시지 기다리기</b></summary>

- **실패도 JSON입니다.** `--json`을 붙인 명령이 실패하면 아래 같은 객체 하나를 출력하고 종료 코드 1로 끝납니다. 다시 시도해도 되는지는 `disposition`으로 판단합니다.
- **새 메시지를 기다릴 수 있습니다.** `openkakao-cli --json notif-watch`는 받은 메시지를 한 줄에 하나씩 내보냅니다. macOS 알림을 읽기 때문에 채팅 창이 닫혀 있어도 됩니다.
- **스킬이 CLI와 함께 갱신됩니다.** [스킬](skills/openkakao-cli/SKILL.md)은 이 저장소에 있어 CLI와 같은 릴리스로 나갑니다. `openkakao-cli init`에서도 설치할 수 있습니다.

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

## 안전장치

> [!WARNING]
> 등록 목록은 내 계정이 쓸 수 있는 설정 파일입니다. 이 Mac의 셸이나 에이전트도 **등록된 방에는 바로 보낼 수 있습니다.**

- **보낼 방은 내가 정합니다.** 등록하지 않은 방은 보낼 때마다 그 Mac에서 Touch ID나 로그인 암호를 거칩니다.
- **보내기 전에 방을 보여 줍니다.** 인원수, 최근에 말한 사람, 마지막 대화 시각이 나옵니다. 등록하지 않은 방이면 최근 메시지 3개도 나옵니다.
- **제안만 하게 할 수 있습니다.** `safe-send`로 제안한 메시지는 사람이 터미널에서 12자리 코드를 입력해야 나갑니다.
- **추측하지 않습니다.** 이름이 같은 방이 여럿이면 멈춥니다. 입력창에 쓰다 만 글은 허락 없이 지우지 않습니다.
- **다시 보내지 않습니다.** 확인하지 못한 메시지도 자동으로 재시도하지 않아, 같은 메시지가 두 번 가지 않습니다.
- **되돌릴 수 없는 일은 더 까다롭습니다.** 방 나가기는 Touch ID를 거칩니다. 차단은 채널만 되고 사람은 차단하지 않습니다.
- **표시를 남깁니다.** 도구가 보낸 메시지 끝에는 작은 서명 줄과 보이지 않는 워터마크가 붙습니다. 원하면 서명 없이 보낼 수 있습니다. 설정 파일에서 모든 방(`signature = ""`)이나 정한 방(`no_signature_chats`)의 서명을 끌 수 있습니다.

Touch ID 확인을 건너뛰는 옵션은 사람이 설정 파일에서 직접 허용했을 때만 동작합니다.

### 알아 둘 점

- **macOS 전용입니다.** 카카오톡 Mac 앱이 실행 중이고 로그인돼 있어야 합니다. 로그아웃됐다면 `ax-login`이 키체인에 저장해 둔 암호로 다시 로그인합니다.
- **`ax-read`는 채팅 창에 그려진 최근 메시지만 읽습니다.** 전체 기록은 `ax-export`나 `ax-search`를 쓰세요.
- **답장·수정·삭제·리액션은 실험 기능입니다.** 카카오톡 26.8과 26.9에서 개발하고 측정했습니다. 업데이트로 화면이 달라지면 추측하지 않고 오류 코드와 함께 멈춥니다.
- **다른 데스크톱에 있는 채팅 창으로는 파일·사진 전송과 내보내기를 할 수 없습니다.** 텍스트, 답장, 수정, 삭제는 됩니다.
- **예전 서버 로그인·LOCO 명령은 지원을 중단했습니다.** `login`, `send`, `read`, `watch` 같은 명령은 최근 카카오톡에서 동작하지 않습니다. 분석 기록은 [프로토콜 문서](https://openkakao.vercel.app/docs/protocol/overview)에 남아 있습니다.

## 다른 방법과 비교

카카오톡을 자동화하는 방법은 크게 다섯 갈래입니다. openkakao는 공식 앱을 손쉬운 사용으로 움직입니다.

<details>
<summary><b>비교표 펼치기</b> (2026-11-07 확인)</summary>

각 프로젝트가 README와 문서에 직접 적은 내용만 옮겼습니다. 문서에서 확인하지 못한 칸은 '미확인'입니다.

| 방식 | 프로젝트 | 별도 로그인 | 로컬 DB 읽기 | 키보드·마우스 점유 | 보내기 | 전송 확인 | 플랫폼 |
|---|---|---|---|---|---|---|---|
| 다른 기기로 로그인하는 프로토콜(LOCO) 클라이언트 | [node-kakao](https://github.com/storycraft/node-kakao) | 예, 서브 기기로 등록 | 아니요 | 아니요 | 예 | 미확인 | Node.js 라이브러리, 유지보수 중단 표기 |
| | [KiwiTalk](https://github.com/KiwiTalk/KiwiTalk) | 예, 자체 로그인 화면 | 아니요 | 아니요 | 미확인 | 미확인 | 카카오톡이 없는 OS(Ubuntu, Arch 등)를 위한 데스크톱 앱 |
| 로컬 암호화 DB 읽기 | [kakaocli](https://github.com/silver-flight-group/kakaocli) | 아니요, 공식 앱에 자동 로그인 | 예, 읽기 전용 (전체 디스크 접근 권한) | 미확인 | 예, 손쉬운 사용으로 | 미확인 | macOS 14+ |
| 화면을 차지하는 마우스·키보드 매크로 | [kakaotalk_automation](https://github.com/rainmankim/kakaotalk_automation) (pyautogui) | 아니요, 공식 앱 | 아니요 | 예, 화면 이미지로 위치를 찾아 클릭·입력 | 예 | 미확인 | 미확인 |
| 안드로이드 봇 앱 연결 | [remote-kakao](https://github.com/remote-kakao/core) | 아니요, 폰의 카카오톡 | 미확인 | 미확인 | 예 | 미확인 | 안드로이드 폰(카카오톡, MessengerBot) + Node.js |
| 공식 앱 손쉬운 사용 자동화 | [kmsg](https://github.com/channprj/kmsg) | 아니요 | 아니요 | 일반 명령은 카카오톡을 활성화할 수 있음 (`--background-safe` 읽기는 제외) | 예, 텍스트·이미지 | 미확인 | macOS 13+ |
| | [katok](https://github.com/sunghyun-k/katok-cli) | 아니요 | 아니요 | 미확인 | 예, 텍스트 | 미확인 | macOS 13+ |
| | **openkakao-cli** | 아니요 | 아니요 | 아니요 (기본 경로) | 예, 텍스트·사진·파일·답장·수정·삭제·리액션 | 예, 화면에서 결과를 다시 읽음 | macOS |

kakaocli는 읽기는 DB로, 보내기는 손쉬운 사용으로 하는 혼합 방식입니다. openkakao의 손쉬운 사용 조작도 kakaocli에서 출발했습니다([기여](#기여) 참고).

</details>

## 문서

- [SKILL.md](skills/openkakao-cli/SKILL.md): 전체 명령과 옵션, 오류 코드와 해결법
- [보내기·읽기 레퍼런스](https://openkakao.vercel.app/docs/cli/local-send): `local-send`, `local-send-photo`, `ax-read`
- [CHANGELOG](CHANGELOG.md): 버전별 변경 내역

막히면 `openkakao-cli doctor`(읽기 전용)부터 실행해 보세요.

## 기여

버그 제보와 PR을 환영합니다. [CONTRIBUTING.md](CONTRIBUTING.md)를 먼저 읽고, [행동 강령](CODE_OF_CONDUCT.md)을 지켜 주세요. 개발 빌드는 `cargo build --release`입니다.

함께 만들어 주신 분들, 고맙습니다.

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

**가져오거나 참고한 코드**

- [kakaocli](https://github.com/silver-flight-group/kakaocli)(MIT): `local-send`의 손쉬운 사용 조작 로직을 Rust로 옮겨 왔습니다.
- [Peekaboo](https://github.com/openclaw/Peekaboo)(MIT): `CGEventPostToPid`로 이벤트를 직접 전달하는 방식을 참고했습니다.
- [AltTab](https://github.com/lwouis/alt-tab-macos): 다른 데스크톱의 창을 찾는 방식을 참고했습니다.

도움이 되셨다면 [Buy Me a Coffee](https://www.buymeacoffee.com/lucas.ghae)로 응원해 주세요.

## 보안

취약점을 찾았다면 공개 이슈 대신 [GitHub 비공개 신고](https://github.com/JungHoonGhae/openkakao-cli/security/advisories/new)로 알려 주세요. 자세한 방법은 [SECURITY.md](SECURITY.md)에 있습니다.

## 라이선스

[MIT](LICENSE). 카카오(Kakao Corp.)와 제휴하거나 보증받지 않은 비공식 프로젝트입니다.

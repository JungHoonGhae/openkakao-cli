<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/banner-ko-dark-mobile.svg">
  <source media="(max-width: 640px)" srcset="assets/readme/banner-ko-light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/banner-ko-dark.svg">
  <img src="assets/readme/banner-ko-light.svg" alt="openkakao: 카톡은 에이전트가, 결정은 내가. 비공식 오픈소스 macOS CLI" width="100%">
</picture>

**한국어** · [English](README.en.md)

# AI 에이전트가 쓰는<br>카카오톡 CLI

이미 로그인된 카카오톡 Mac 앱으로 읽고 보냅니다.<br>
보낼 방은 내가 정하고, 화면에서 확인합니다.

[시작하기](#시작하기) · [에이전트에 연결](#ai-native-에이전트가-바로-씁니다) · [안전장치](#안전함-애매하면-멈춥니다) · [명령 문서](skills/openkakao-cli/SKILL.md)

[![CI](https://img.shields.io/github/actions/workflow/status/JungHoonGhae/openkakao-cli/openkakao-cli-ci.yml?branch=main&style=flat-square&label=ci&labelColor=27272A)](https://github.com/JungHoonGhae/openkakao-cli/actions/workflows/openkakao-cli-ci.yml)
[![Release](https://img.shields.io/github/v/release/JungHoonGhae/openkakao-cli?style=flat-square&label=release&labelColor=27272A&color=52525B)](https://github.com/JungHoonGhae/openkakao-cli/releases/latest)
[![MIT License](https://img.shields.io/badge/license-MIT-52525B?style=flat-square&labelColor=27272A)](LICENSE)

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/tour-ko-dark-mobile.gif">
  <source media="(max-width: 640px)" srcset="assets/readme/tour-ko-light-mobile.gif">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/tour-ko-dark.gif">
  <img src="assets/readme/tour-ko-light.gif" alt="요청, 제안, 승인, 확인, 멈춤, 대기 순서로 보는 openkakao: 에이전트가 안 읽은 대화를 읽고 답장을 제안하면, 사람이 코드와 Touch ID로 승인하고, 새 말풍선을 화면에서 확인합니다" width="100%">
</picture>

<sub>이 문서의 그림은 합성 대화로 다시 그린 화면입니다. JSON은 줄을 나누고 일부를 줄였습니다.</sub>

</div>

## AI native: 에이전트가 바로 씁니다

스킬을 설치하고 평소처럼 말하면 됩니다. Claude Code, Codex, OpenClaw, Cursor처럼 셸 명령을 실행하는 에이전트에서 쓸 수 있습니다.

```bash
npx skills add JungHoonGhae/openkakao-cli
```

> 점심 이후에 온 카톡 요약해 줘. 가족방에는 내 말투로 "회의 끝나고 전화할게"라고 답해 줘.

> 김대리 방 전체 기록에서 "계약서"를 찾아 줘.

> 오늘 생일인 친구를 알려 주고, 보낼 인사말 초안을 써 줘.

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/agent-ko-dark-mobile.svg">
  <source media="(max-width: 640px)" srcset="assets/readme/agent-ko-light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/agent-ko-dark.svg">
  <img src="assets/readme/agent-ko-light.svg" alt="에이전트가 받는 JSON과 다음 행동: 새 메시지가 오면 답장을 제안하고, retry가 safe면 방을 열어 다시 시도하고, unsafe면 멈추고 사람에게 알립니다" width="100%">
</picture>

- **결과도 오류도 JSON입니다.** 오류의 `disposition`이 다시 시도해도 되는지 알려 줍니다.
- **새 메시지를 기다립니다.** `notif-watch`가 macOS 알림을 읽어 받은 메시지를 한 줄에 하나씩 내보냅니다. 채팅 창이 닫혀 있어도 됩니다.
- **제안과 승인이 나뉘어 있습니다.** 에이전트는 `safe-send propose`로 제안하고, 사람이 `safe-send approve`로 승인합니다.
- **하던 일을 방해하지 않습니다.** 기본 동작은 카카오톡을 앞으로 띄우지 않고, 키보드와 마우스도 건드리지 않습니다.

<a name="안전장치"></a>

## 안전함: 애매하면 멈춥니다

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 640px)" srcset="assets/readme/safety-ko-dark-mobile.svg">
  <source media="(max-width: 640px)" srcset="assets/readme/safety-ko-light-mobile.svg">
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/safety-ko-dark.svg">
  <img src="assets/readme/safety-ko-light.svg" alt="메시지 하나가 나가기까지: 공식 앱, 방, 입력창, 허락, 적은 글을 차례로 확인한 뒤 전송을 누르고 화면에서 새 말풍선을 확인합니다. 하나라도 어긋나면 전송을 누르지 않고, 확인하지 못한 메시지는 다시 보내지 않습니다" width="100%">
</picture>

- **공식 앱만 씁니다.** 이 도구는 카카오 서버에 접속하지 않고, 카카오톡의 대화 DB도 열지 않습니다. macOS 손쉬운 사용으로 앱 화면을 읽고 누릅니다.
- **보낼 방은 내가 정합니다.** 등록하지 않은 방은 그 Mac에서 Touch ID나 로그인 암호를 거칩니다. 보내기 전에 인원수와 최근에 말한 사람을 보여 주고, 등록하지 않은 방이면 최근 메시지 3개도 보여 줍니다.
- **제안만 하게 할 수 있습니다.** `safe-send`로 제안한 메시지는 사람이 터미널에서 12자리 코드를 입력해야 나갑니다.
- **보낸 뒤 확인합니다.** 새 말풍선이 보여야 성공입니다. 사진과 파일은 업로드가 끝나야 성공입니다.
- **다시 보내지 않습니다.** 확인하지 못하면 `delivery_uncertain`으로 알리고 멈춥니다. 자동 재시도는 없습니다.
- **표시를 남깁니다.** 도구가 보낸 메시지 끝에는 작은 서명 줄과 보이지 않는 워터마크가 붙습니다. 설정 파일에서 모든 방(`signature = ""`)이나 정한 방(`no_signature_chats`)의 서명을 끌 수 있습니다.

> [!WARNING]
> **등록한 방에는 확인 절차 없이 바로 보낼 수 있습니다.** 등록 목록은 내 계정이 쓸 수 있는 설정 파일이라, 이 Mac의 셸이나 에이전트도 마찬가지입니다. 정말 보내도 되는 방만 등록하세요.

Touch ID 확인을 건너뛰거나 한 번의 확인을 잠시 이어 쓰는 옵션은 기본으로 꺼져 있고, 설정 파일에서 켜야 동작합니다.

## 시작하기

macOS에서 카카오톡 Mac 앱을 실행하고 로그인해 두세요.

```bash
curl -fsSL https://raw.githubusercontent.com/JungHoonGhae/openkakao-cli/main/install.sh | sh
openkakao-cli init
```

`init`이 손쉬운 사용 권한과 로그인 상태를 점검하고, 보낼 방을 등록하고, 원하면 에이전트 스킬도 설치합니다. 여러 번 실행해도 안전합니다.

```bash
# 최근 메시지 읽기
openkakao-cli ax-read "가족" -n 20

# 무엇이 나갈지 미리 보고, 보내기
openkakao-cli local-send "가족" "회의 끝나고 전화할게" --dry-run
openkakao-cli local-send "가족" "회의 끝나고 전화할게"
```

- 방 이름은 카카오톡에 보이는 그대로 적습니다.
- 창이 닫힌 방은 `--open-if-needed`를 붙이면 열어서 처리합니다. **이렇게 연 방은 읽음 처리됩니다.** 모니터가 여러 대면 카카오톡 메인 창이 있는 모니터에 열립니다.

<details>
<summary><b>설치부터 에이전트에게 맡기기</b></summary>

아래 글을 에이전트에게 붙여 넣으세요.

```text
이 Mac에 openkakao-cli를 설치하고 카카오톡 일을 도와줘.

1. https://github.com/JungHoonGhae/openkakao-cli 의 README와 install.sh를 읽고 설치해.
2. `openkakao-cli doctor`로 점검하고, 내가 직접 켜야 할 권한이 있으면 알려 줘.
3. 메시지를 보내도 되는 방 이름을 나에게 물어봐. 내가 말한 방만
   `openkakao-cli init --yes --allow-chat "방 이름" --skill claude`로 등록해.
   네가 Codex면 `--skill codex`를 써.
4. 메시지는 `openkakao-cli safe-send propose`로 제안만 하고 멈춰. 승인은 내가 할게.
5. 결과가 `delivery_uncertain`이면 다시 보내지 말고 나에게 알려 줘.
```

</details>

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

<details>
<summary><b>밖에서 SSH로 쓰기</b></summary>

```bash
ssh my-mac '~/.local/bin/openkakao-cli ax-chats --unread'
```

카카오톡이 켜진 Mac에서 `/usr/libexec/sshd-keygen-wrapper`에 손쉬운 사용 권한을 한 번 주세요. 그 뒤로는 모든 SSH 접속이 그 Mac의 화면을 조작할 수 있으니, SSH는 키로만 접속하게 해 두세요. 등록하지 않은 방으로 보낼 때 뜨는 Touch ID 창은 그 Mac 화면에 나타납니다.

</details>

## 할 수 있는 일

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

<img src="assets/demo.gif" alt="실제 화면: 고객이 카톡으로 견적을 물으면 Claude Code가 openkakao로 견적서 PDF와 일정표 이미지를 보내고, 요약 답장과 리액션까지 합니다" width="100%">

<sub>실제 화면, 8배속. 데모용 대화방이며 개인 이름과 파일 목록은 가렸습니다.</sub>

텍스트를 보내고 확인하는 데 0.5\~0.7초, 최근 메시지 20개를 읽는 데 0.3\~0.5초가 걸렸습니다.<br>
<sub>Mac Studio, 카카오톡 26.8, 1.14\~1.18 릴리스에서 측정. [측정 기록](bench/results.csv)</sub>

### 알아 둘 점

- **macOS 전용입니다.** 카카오톡 Mac 앱이 실행 중이고 로그인돼 있어야 합니다. 로그아웃됐다면 `ax-login`이 키체인에 저장해 둔 암호로 다시 로그인합니다.
- **`ax-read`는 채팅 창에 그려진 최근 메시지만 읽습니다.** 전체 기록은 `ax-export`나 `ax-search`를 쓰세요.
- **답장·수정·삭제·리액션은 실험 기능입니다.** 카카오톡 26.8과 26.9에서 개발하고 측정했습니다. 업데이트로 화면이 달라지면 추측하지 않고 오류 코드와 함께 멈춥니다.
- **다른 데스크톱에 있는 채팅 창으로는 파일·사진 전송과 내보내기를 할 수 없습니다.** 텍스트, 답장, 수정, 삭제는 됩니다.
- **`ax-chats --unread`는** 방이 수백 개면 20초쯤 걸립니다.

막히면 `openkakao-cli doctor`(읽기 전용)부터 실행해 보세요. 버전별 변경 내역은 [CHANGELOG](CHANGELOG.md)에 있습니다.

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

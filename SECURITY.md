# 보안 정책

[English](#security-policy)

## 지원 버전

보안 수정은 최신 릴리스에만 들어갑니다. 신고하기 전에 최신 버전에서도 같은 문제가 있는지 확인해 주세요.

## 취약점 신고

**보안 문제는 공개 이슈로 올리지 마세요.** GitHub에서 비공개로 신고해 주세요.

<https://github.com/JungHoonGhae/openkakao-cli/security/advisories/new>

이 페이지가 열리지 않으면 [이슈](https://github.com/JungHoonGhae/openkakao-cli/issues/new/choose)에 "비공개로 신고할 보안 문제가 있다"고만 적어 주세요. 내용과 재현 방법은 적지 마세요.

신고에는 다음을 적어 주세요.

- 무엇이 문제이고, 공격자가 무엇을 할 수 있는지
- 재현하는 명령이나 순서
- `openkakao-cli --version`, macOS, 카카오톡 버전

실제 대화 내용, 사람 이름, 방 이름, 암호와 토큰은 빼거나 가려 주세요.

## 특히 알고 싶은 문제

- 등록하지 않은 방에 Touch ID나 로그인 암호 없이 보내지는 경우
- `safe-send` 승인 코드를 건너뛰는 경우
- 받은 메시지의 내용으로 명령이 실행되거나 터미널 출력이 조작되는 경우
- 저장한 대화, 암호, 토큰이 다른 사용자나 외부로 새는 경우
- 설치 스크립트의 체크섬 확인을 피하는 경우

등록된 방에 확인 없이 보내지는 것은 [의도한 동작](README.md#안전장치)입니다.

---

# Security Policy

## Supported versions

Security fixes go into the latest release only. Please check that the problem still exists there before you report it.

## Reporting a vulnerability

**Do not open a public issue for a security problem.** Report it privately on GitHub:

<https://github.com/JungHoonGhae/openkakao-cli/security/advisories/new>

If that page is not available, open an [issue](https://github.com/JungHoonGhae/openkakao-cli/issues/new/choose) that says only that you have a security problem to report privately. Leave out the details and the steps to reproduce it.

Please include:

- what the problem is and what an attacker can do with it
- the command or steps to reproduce it
- the output of `openkakao-cli --version`, and your macOS and KakaoTalk versions

Remove or mask real messages, people's names, chat names, passwords and tokens.

## What we most want to hear about

- a message sent to an unregistered chat without Touch ID or the login password
- a way around the `safe-send` approval code
- a received message that runs a command or manipulates terminal output
- saved chats, passwords or tokens leaking to another user or off the Mac
- a way around the install script's checksum check

Sending to a registered chat without a prompt is [intended](README.en.md#safeguards).

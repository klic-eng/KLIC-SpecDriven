---
name: gido:browser-snapshot
description: 현재 페이지의 AI 친화적 스냅샷 생성
arguments: []
delegates_to: gido browser snapshot
tool: agent-browser
---

# /gido:browser-snapshot - 페이지 스냅샷

현재 브라우저 페이지의 AI 친화적 접근성 트리(Accessibility Tree)를 생성합니다.

## 사용법

```bash
/gido:browser-snapshot
```

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser snapshot
```

### 직접 호출 (npx)
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx agent-browser snapshot
```

## 반환값

```
@e1 button "로그인"
@e2 input[type=text] "이메일"
@e3 input[type=password] "비밀번호"
@e4 link "회원가입"
@e5 heading "환영합니다"
```

- `@eN` 형식의 요소 참조 ID
- 요소 타입 (button, input, link 등)
- 텍스트 또는 라벨

## AI 활용

이 스냅샷을 분석하여:
1. 페이지 구조 이해
2. 인터랙션 대상 식별
3. 자동화 스크립트 작성

## 관련 명령어

- `/gido:browser-click @e1` - 요소 클릭
- `/gido:browser-type @e2 "text"` - 텍스트 입력

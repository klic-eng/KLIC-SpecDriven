---
name: gido:browser-click
description: 브라우저 요소 클릭
arguments:
  - name: element
    description: 요소 참조 (예: @e1, @e2)
    required: true
delegates_to: gido browser click
tool: agent-browser
---

# /gido:browser-click - 요소 클릭

브라우저에서 지정된 요소를 클릭합니다.

## 사용법

```bash
/gido:browser-click @e1
/gido:browser-click @e5
```

## 요소 참조 형식

- `@eN` - 스냅샷에서 얻은 요소 ID
- 예: `@e1`, `@e2`, `@e15`

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser click @e1
```

### 직접 호출 (npx)
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx agent-browser click @e1
```

## 워크플로우 예시

```bash
# 1. 페이지 열기
/gido:browser-open https://example.com/login

# 2. 스냅샷으로 요소 확인
/gido:browser-snapshot
# 출력: @e1 input "Email", @e2 input "Password", @e3 button "Login"

# 3. 이메일 입력
/gido:browser-type @e1 "user@example.com"

# 4. 비밀번호 입력
/gido:browser-type @e2 "password123"

# 5. 로그인 버튼 클릭
/gido:browser-click @e3
```

## 관련 명령어

- `/gido:browser-snapshot` - 클릭 가능한 요소 확인
- `/gido:browser-type` - 텍스트 입력

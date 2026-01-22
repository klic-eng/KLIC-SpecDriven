---
name: gido:browser-type
description: 브라우저 요소에 텍스트 입력
arguments:
  - name: element
    description: 요소 참조 (예: @e1)
    required: true
  - name: text
    description: 입력할 텍스트
    required: true
delegates_to: gido browser type
tool: agent-browser
---

# /gido:browser-type - 텍스트 입력

브라우저의 입력 필드에 텍스트를 입력합니다.

## 사용법

```bash
/gido:browser-type @e1 "user@example.com"
/gido:browser-type @e2 "my password"
```

## 인자

| 인자 | 설명 | 필수 |
|------|------|------|
| element | 요소 참조 (@eN 형식) | ✓ |
| text | 입력할 텍스트 | ✓ |

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser type @e1 "user@example.com"
```

### 직접 호출 (npx)
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx agent-browser type @e1 "user@example.com"
```

## 특수 키 입력

```bash
# Enter 키
/gido:browser-type @e1 "{Enter}"

# Tab 키
/gido:browser-type @e1 "{Tab}"

# 조합
/gido:browser-type @e1 "검색어{Enter}"
```

## 관련 명령어

- `/gido:browser-snapshot` - 입력 필드 확인
- `/gido:browser-click` - 요소 클릭

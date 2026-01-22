---
name: gido:browser-scroll
description: 브라우저 페이지 스크롤
arguments:
  - name: direction
    description: 스크롤 방향 (up, down, left, right)
    required: true
delegates_to: gido browser scroll
tool: agent-browser
---

# /gido:browser-scroll - 페이지 스크롤

브라우저 페이지를 지정 방향으로 스크롤합니다.

## 사용법

```bash
/gido:browser-scroll down
/gido:browser-scroll up
/gido:browser-scroll left
/gido:browser-scroll right
```

## 방향 옵션

| 방향 | 설명 |
|------|------|
| `down` | 아래로 스크롤 |
| `up` | 위로 스크롤 |
| `left` | 왼쪽으로 스크롤 |
| `right` | 오른쪽으로 스크롤 |

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser scroll down
```

### 직접 호출 (npx)
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx agent-browser scroll down
```

## 워크플로우 예시

```bash
# 페이지 하단 요소 접근
/gido:browser-scroll down
/gido:browser-scroll down
/gido:browser-snapshot  # 새로운 요소 확인
```

## 관련 명령어

- `/gido:browser-snapshot` - 스크롤 후 새 요소 확인

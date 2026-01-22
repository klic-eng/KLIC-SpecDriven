---
name: gido:browser-open
description: AI 브라우저로 URL 열기
arguments:
  - name: url
    description: 열 URL
    required: true
delegates_to: gido browser open
tool: agent-browser
---

# /gido:browser-open - AI 브라우저 URL 열기

agent-browser를 사용하여 URL을 엽니다.

## 사용법

```bash
/gido:browser-open https://example.com
/gido:browser-open https://github.com/vercel-labs/agent-browser
```

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser open <url>
```

### 직접 호출 (npx)
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx agent-browser open <url>
```

## 반환값

브라우저 세션 ID와 초기 페이지 스냅샷을 반환합니다.

## 관련 명령어

- `/gido:browser-snapshot` - 현재 페이지 스냅샷
- `/gido:browser-click` - 요소 클릭
- `/gido:browser-close` - 브라우저 닫기

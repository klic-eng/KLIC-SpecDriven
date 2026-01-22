---
name: gido:browser-close
description: AI 브라우저 세션 종료
arguments: []
delegates_to: gido browser close
tool: agent-browser
---

# /gido:browser-close - 브라우저 닫기

현재 agent-browser 세션을 종료합니다.

## 사용법

```bash
/gido:browser-close
```

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser close
```

### 직접 호출 (npx)
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx agent-browser close
```

## 주의사항

- 브라우저 종료 시 모든 탭과 세션이 닫힙니다
- 저장되지 않은 폼 데이터는 유실됩니다
- 다시 사용하려면 `/gido:browser-open`으로 새 세션 시작

## 관련 명령어

- `/gido:browser-open` - 새 브라우저 세션 시작
- `/gido:browser-status` - 브라우저 상태 확인

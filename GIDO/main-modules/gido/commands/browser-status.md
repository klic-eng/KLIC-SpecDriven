---
name: gido:browser-status
description: agent-browser 설치/실행 상태 확인
arguments: []
delegates_to: gido browser status
tool: agent-browser
---

# /gido:browser-status - 브라우저 상태 확인

agent-browser의 설치 상태와 현재 세션 상태를 확인합니다.

## 사용법

```bash
/gido:browser-status
```

## 실행 방식

### CLI (gido 바이너리)
```bash
gido browser status
```

## 출력 예시

```
📊 agent-browser 상태

  ✓ 경로: /home/user/.gido-dev/sub-modules/tools/agent-browser
  ✓ 타입: Node.js 프로젝트
  ✓ 의존성: 설치됨 (node_modules)
  ✓ Playwright: 설치됨

사용법:
  gido browser open <url>         - URL 열기
  gido browser snapshot           - 페이지 스냅샷
  gido browser click <element>    - 요소 클릭
  gido browser type <el> <text>   - 텍스트 입력
  gido browser scroll <dir>       - 스크롤
  gido browser close              - 브라우저 닫기
```

## 문제 해결

### agent-browser 미설치
```bash
gido deps install -m agent-browser
```

### Playwright 미설치
```bash
cd .gido-dev/sub-modules/tools/agent-browser
npx playwright install
```

## 관련 명령어

- `/gido:browser-open` - 브라우저 시작
- `gido deps status` - 전체 의존성 상태

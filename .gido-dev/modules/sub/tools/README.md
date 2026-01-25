# Tools

AI 에이전트용 유틸리티 도구를 위한 디렉토리입니다.

## 모듈 목록

| 도구 | 설명 | 상태 |
|-----|------|------|
| agent-browser/ | AI용 헤드리스 브라우저 자동화 CLI | ✅ 추가됨 |

## 추가 방법

```bash
# Git submodule로 추가
git submodule add <repo-url> .gido/sub-modules/tools/<name>
```

## agent-browser 추가 예정

```bash
git submodule add https://github.com/vercel-labs/agent-browser .gido/sub-modules/tools/agent-browser
```

### agent-browser 기능
- 헤드리스 브라우저 자동화
- 접근성 기반 요소 선택
- AI 친화적 스냅샷 출력
- Rust 기반 고성능 (Node.js 폴백)

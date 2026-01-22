---
name: gido:skills-react
description: React/Next.js 성능 최적화 리뷰
arguments:
  - name: file
    description: 리뷰할 파일 경로 (선택)
    required: false
delegates_to: agent-skills/react-best-practices
tool: agent-skills
---

# /gido:skills-react - React 성능 최적화 리뷰

Vercel Engineering의 React/Next.js 성능 최적화 가이드라인으로 코드를 리뷰합니다.

## 사용법

```bash
/gido:skills-react
/gido:skills-react src/components/ProductList.tsx
```

## 검사 항목 (40+ 규칙)

### Critical (필수)
- Eliminating waterfalls (데이터 폭포 제거)
- Bundle size optimization (번들 크기 최적화)

### High Priority
- Server-side performance (서버 사이드 성능)

### Medium Priority
- Client-side data fetching
- Re-render optimization
- Rendering performance

### Low Priority
- JavaScript micro-optimizations

## 스킬 경로

```
.gido-dev/sub-modules/tools/agent-skills/
└── skills/react-best-practices/
```

## 관련 명령어

- `/gido:skills-web` - 웹 디자인 가이드라인
- `/gido:uiux-review` - UI/UX 리뷰

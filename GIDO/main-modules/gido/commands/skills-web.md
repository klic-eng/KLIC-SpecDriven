---
name: gido:skills-web
description: 웹 인터페이스 디자인 가이드라인 리뷰
arguments:
  - name: file
    description: 리뷰할 파일 경로 (선택)
    required: false
delegates_to: agent-skills/web-design-guidelines
tool: agent-skills
---

# /gido:skills-web - 웹 디자인 가이드라인 리뷰

100+ 규칙으로 접근성, 성능, UX를 감사합니다.

## 사용법

```bash
/gido:skills-web
/gido:skills-web src/pages/index.tsx
```

## 검사 카테고리

| 카테고리 | 검사 항목 |
|----------|----------|
| Accessibility | aria-labels, semantic HTML, keyboard handlers |
| Focus States | visible focus, focus-visible patterns |
| Forms | autocomplete, validation, error handling |
| Animation | prefers-reduced-motion, compositor-friendly |
| Typography | curly quotes, ellipsis, tabular-nums |
| Images | dimensions, lazy loading, alt text |
| Performance | virtualization, layout thrashing, preconnect |
| Navigation | URL reflects state, deep-linking |
| Dark Mode | color-scheme, theme-color meta |
| Touch | touch-action, tap-highlight |
| i18n | Intl.DateTimeFormat, Intl.NumberFormat |

## 트리거 예시

- "Review my UI"
- "Check accessibility"
- "Audit design"
- "Review UX"
- "Check my site against best practices"

## 스킬 경로

```
.gido-dev/sub-modules/tools/agent-skills/
└── skills/web-design-guidelines/
```

## 관련 명령어

- `/gido:skills-react` - React 성능 최적화
- `/gido:uiux-review` - UI/UX 전체 리뷰

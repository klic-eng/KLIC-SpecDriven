# Sponte Goal — code-web

## 목표
GIDO 웹 대시보드의 UI 품질 점수를 자율적으로 개선한다.
현재 78/100 → 목표 95/100.

## 메트릭 구성 (100점 만점)
- [40] Functionality: 콘솔 에러, TS 에러, 테스트 통과
- [30] Accessibility: aria-label, alt 속성, semantic HTML
- [20] Structure: 컴포넌트 수, 파일 크기, 코드 분할
- [10] Build Health: 빌드 성공, 번들 크기, 린트

## 현재 감점 항목 (우선순위)
1. Build 실패 (-10) — 빌드 에러 수정
2. aria-label 1% (-10) — 버튼/링크에 aria-label 추가
3. 800줄 초과 파일 1개 (-2) — 파일 분리

## 수정 가능한 파일
- web/src/components/**/*.tsx
- web/src/pages/**/*.tsx
- web/src/hooks/**/*.ts
- web/src/utils/**/*.ts
- web/src/index.css
- web/src/types/**/*.ts

## 수정 불가 파일
- web/src/main.tsx
- web/src/App.tsx
- web/package.json
- web/vite.config.ts
- web/scripts/eval-ui.mjs

## 제약 조건
- 기존 15개 Vitest 테스트 깨뜨리지 않는다
- 새 npm 의존성 추가 금지
- TypeScript strict 모드 유지
- 컴포넌트 삭제 금지 (추가/수정만)

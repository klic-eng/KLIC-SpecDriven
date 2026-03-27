# Sponte Goal — code-web

## 목표
GIDO 웹 대시보드의 UI 품질 점수를 자율적으로 개선한다.
현재 49/100 → 목표 80/100.

## 메트릭 구성 (100점 만점, v2)
- [30] Functionality: 콘솔 에러, TS 에러, 테스트 통과
- [25] Design System: rounded/shadow/색상 위반, serif, 타이포, transition
- [20] Accessibility: focus-visible, aria-label, semantic, skip link, 터치 타겟
- [15] Structure: 컴포넌트 수, 파일 크기, CSS 변수 중앙화
- [10] Build Health: 빌드 성공, 번들 크기, 린트

## 현재 감점 항목 (우선순위)
1. Build 실패 (-10) — 빌드 에러 수정
2. rounded 415개 (-5) — rounded-* 클래스 일괄 제거
3. color 위반 1628개 (-5) — 비허용 색상 제거/교체
4. shadow 40개 (-5) — shadow-* 클래스 제거
5. focus-visible 없음 (-5) — 버튼/링크에 focus-visible 추가
6. aria-label 1% (-4) — 버튼에 aria-label 추가
7. serif 폰트 없음 (-3) — Playfair Display/Source Serif 추가
8. 대형 타이포 없음 (-3) — hero에 text-5xl+ 추가
9. skip link 없음 (-2) — skip-to-content 추가
10. CSS 변수 없음 (-2) — --foreground/--background 정의
11. 느린 transition (-2) — duration-200+ → duration-100
12. 800줄 파일 1개 (-2) — 파일 분리
13. 작은 터치 타겟 24개 (-3) — min-h-11 추가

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

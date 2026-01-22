---
name: gido:uiux-review
description: UI/UX 코드 리뷰 (100개 추론 규칙)
arguments:
  - name: file
    description: 리뷰할 파일/디렉토리 경로
    required: false
  - name: stack
    description: "기술 스택 (자동 감지)"
    required: false
delegates_to: ui-ux-pro-max-skill
tool: ui-ux-pro-max
---

# /gido:uiux-review - UI/UX 코드 리뷰

100개의 추론 규칙으로 UI/UX 품질을 분석합니다.

## 사용법

```bash
/gido:uiux-review                           # 전체 프로젝트
/gido:uiux-review src/components/           # 특정 디렉토리
/gido:uiux-review src/pages/Home.tsx        # 특정 파일
```

## 검사 영역

### 1. 시각적 계층 (Visual Hierarchy)
- 타이포그래피 스케일
- 색상 대비
- 여백/간격 일관성

### 2. 인터랙션 (Interaction)
- 버튼/링크 피드백
- 로딩 상태
- 에러 처리

### 3. 접근성 (Accessibility)
- WCAG 2.1 준수
- 키보드 내비게이션
- 스크린 리더 지원

### 4. 성능 (Performance)
- 이미지 최적화
- 번들 크기
- 렌더링 효율

### 5. 반응형 (Responsive)
- 브레이크포인트
- 터치 타겟 크기
- 모바일 UX

## 출력 예시

```
┌─────────────────────────────────────────────────────┐
│  UI/UX REVIEW: src/components/ProductCard.tsx       │
├─────────────────────────────────────────────────────┤
│  ✅ PASS: Visual hierarchy                          │
│  ✅ PASS: Color contrast (WCAG AA)                  │
│  ⚠️  WARN: Button lacks hover state                 │
│  ❌ FAIL: Missing alt text on image                 │
│  ❌ FAIL: Touch target < 44px                       │
├─────────────────────────────────────────────────────┤
│  Score: 72/100                                      │
│  Critical: 2 | Warning: 1 | Passed: 2               │
└─────────────────────────────────────────────────────┘
```

## 스택별 규칙

| 스택 | 추가 검사 |
|------|----------|
| Next.js | Image 컴포넌트, Link 사용 |
| React | memo, useMemo 최적화 |
| Vue | v-bind 스타일, transition |
| Svelte | animate, transition 디렉티브 |
| Flutter | Material 3 가이드라인 |

## 스킬 경로

```
.gido-dev/sub-modules/tools/ui-ux-pro-max-skill/
└── src/ui-ux-pro-max/data/
    ├── react-performance.csv
    └── stacks/*.csv
```

## 관련 명령어

- `/gido:uiux-design` - 디자인 시스템 생성
- `/gido:skills-react` - React 성능 최적화
- `/gido:skills-web` - 웹 디자인 가이드라인

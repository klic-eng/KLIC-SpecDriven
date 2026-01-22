---
name: gido:uiux-design
description: AI 기반 디자인 시스템 생성
arguments:
  - name: project
    description: 프로젝트 이름/설명
    required: true
  - name: stack
    description: "기술 스택 (nextjs, react, vue, svelte, flutter, swiftui)"
    required: false
delegates_to: ui-ux-pro-max-skill
tool: ui-ux-pro-max
---

# /gido:uiux-design - AI 디자인 시스템 생성

프로젝트 요구사항을 분석하여 맞춤형 디자인 시스템을 생성합니다.

## 사용법

```bash
/gido:uiux-design "Serenity Spa - 웰니스 예약 사이트"
/gido:uiux-design "E-commerce Dashboard" --stack nextjs
/gido:uiux-design "모바일 피트니스 앱" --stack flutter
```

## 생성 항목

### 1. 레이아웃 패턴
- Hero-Centric
- Social Proof
- Feature Grid
- Conversion-focused

### 2. UI 스타일 (67개)
- Soft UI Evolution
- Glassmorphism
- Neumorphism
- Brutalism
- 등...

### 3. 색상 팔레트
```
Primary:    #E8B4B8 (Soft Pink)
Secondary:  #A8D5BA (Sage Green)
CTA:        #D4AF37 (Gold)
Background: #FFF5F5 (Warm White)
Text:       #2D3436 (Charcoal)
```

### 4. 섹션 구조
1. Hero
2. Features/Services
3. Testimonials
4. Pricing
5. CTA
6. Footer

## 지원 스택

| 스택 | 최적화 |
|------|--------|
| Next.js | App Router, Server Components |
| React | Hooks, Context |
| Vue | Composition API |
| Svelte | Runes, SvelteKit |
| Flutter | Material 3, Cupertino |
| SwiftUI | iOS 17+ |

## CLI 사용

```bash
npx uipro-cli generate "프로젝트 설명"
```

## 스킬 경로

```
.gido-dev/sub-modules/tools/ui-ux-pro-max-skill/
├── .claude/skills/ui-ux-pro-max/
└── src/ui-ux-pro-max/data/
    ├── styles.csv       # 67 UI 스타일
    ├── colors.csv       # 색상 팔레트
    └── stacks/          # 프레임워크별 규칙
```

## 관련 명령어

- `/gido:uiux-review` - 기존 UI 리뷰
- `/gido:skills-web` - 웹 디자인 가이드라인

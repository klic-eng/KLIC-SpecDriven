---
name: gido:skills-sveltekit
description: SvelteKit 데이터 흐름 및 구조 가이드
arguments:
  - name: topic
    description: "주제 (data-flow, structure, remote)"
    required: false
delegates_to: svelte-claude-skills
tool: svelte-claude-skills
---

# /gido:skills-sveltekit - SvelteKit 개발 가이드

SvelteKit의 데이터 흐름, 파일 구조, 라우팅을 안내합니다.

## 사용법

```bash
/gido:skills-sveltekit                # 전체 가이드
/gido:skills-sveltekit data-flow      # load, actions
/gido:skills-sveltekit structure      # 파일 기반 라우팅
```

## 데이터 흐름 (95% 검증됨)

### Load 함수

| 파일 | 실행 위치 | 용도 |
|------|----------|------|
| `+page.server.ts` | 서버만 | DB 접근, 인증 |
| `+page.ts` | 서버+클라이언트 | API 호출 |

### Form Actions

```typescript
// +page.server.ts
export const actions = {
  default: async ({ request }) => {
    const data = await request.formData();
    // 처리...

    // ⚠️ throw 필수! (return 아님)
    throw redirect(303, '/success');
  }
};
```

### 핵심 규칙

- ✅ `redirect()`, `error()`는 항상 **throw**
- ✅ Form actions는 `+page.server.ts`에만
- ✅ 서버 load 데이터는 universal load의 `data` 파라미터로 전달

## 파일 구조 (92% 검증됨)

```
src/routes/
├── +layout.svelte        # 공통 레이아웃
├── +layout.server.ts     # 레이아웃 서버 데이터
├── +page.svelte          # 페이지 컴포넌트
├── +page.ts              # Universal load
├── +page.server.ts       # Server load + Actions
├── +error.svelte         # 에러 페이지
└── [slug]/               # 동적 라우트
    └── +page.svelte
```

## 스킬 경로

```
.gido-dev/sub-modules/tools/svelte-claude-skills/
└── .claude/skills/
    ├── sveltekit-data-flow/
    ├── sveltekit-structure/
    └── sveltekit-remote-functions/
```

## 관련 명령어

- `/gido:skills-svelte` - Svelte 5 runes

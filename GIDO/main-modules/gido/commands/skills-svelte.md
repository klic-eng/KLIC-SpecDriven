---
name: gido:skills-svelte
description: Svelte 5 runes 가이드
arguments:
  - name: topic
    description: "주제 (runes, components, deployment)"
    required: false
delegates_to: svelte-claude-skills
tool: svelte-claude-skills
---

# /gido:skills-svelte - Svelte 5 개발 가이드

Svelte 5의 runes 시스템과 컴포넌트 패턴을 안내합니다.

## 사용법

```bash
/gido:skills-svelte                  # 전체 가이드
/gido:skills-svelte runes            # $state, $derived, $effect
/gido:skills-svelte components       # 컴포넌트 패턴
```

## Svelte 5 Runes (90% 검증됨)

| Rune | 용도 |
|------|------|
| `$state()` | 반응형 상태 (깊은 반응성) |
| `$derived()` | 계산된 값 (지연 평가) |
| `$effect()` | 부수 효과, 라이프사이클 |
| `$props()` | 컴포넌트 props |
| `$bindable()` | 양방향 바인딩 |

## 마이그레이션 패턴

```svelte
<!-- Svelte 4 -->
<script>
  let count = 0;
  $: doubled = count * 2;
</script>

<!-- Svelte 5 -->
<script>
  let count = $state(0);
  let doubled = $derived(count * 2);
</script>
```

## 스킬 경로

```
.gido-dev/sub-modules/tools/svelte-claude-skills/
└── .claude/skills/
    ├── svelte-runes/
    ├── svelte-components/
    └── svelte-deployment/
```

## 관련 명령어

- `/gido:skills-sveltekit` - SvelteKit 데이터 흐름

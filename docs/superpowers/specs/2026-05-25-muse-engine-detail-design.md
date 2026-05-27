# MUSE Engine Detail 설계

**날짜:** 2026-05-25
**상태:** Draft
**범위:** `/engines/muse` 상세 화면을 MUSE 기억·패턴·규칙·제안 관리 화면으로 분리
**목표:** MUSE 전용 API를 직접 연결해 self-improvement 운영 상태를 한 화면에서 탐색하고 조작할 수 있게 한다.

---

## 1. 배경

MUSE 관련 API는 `/api/muse/*`로 이미 폭넓게 존재한다. 반면 `/engines/muse`는 `AiEngines.tsx`의 공통 상세 레이아웃에 묶여 있어 observations, patterns, instincts, suggestions, rules, memory search를 충분히 활용하지 못한다.

---

## 2. 구현 대상

| 영역 | 작업 |
|------|------|
| 라우팅 | 기존 `/engines/muse` 유지 |
| 페이지 | `MuseEngine.tsx` 신규 생성 |
| 데이터 | `api/muse.ts`의 status, patterns, instincts, suggestions, rules, errors, memory |
| 액션 | suggestion accept/reject, rule enable/disable, evolve domain |
| 기존 파일 | `AiEngines.tsx`에서 MUSE 상세 분기 제거 |

---

## 3. 범위 외

- MUSE 저장소 포맷 변경
- Memvid schema 변경
- Copula graph 통합
- Sponte/FDE 화면 개편

---

## 4. 아키텍처

```
GIDO/web/src/pages/
└── MuseEngine.tsx

GIDO/web/src/components/engines/muse/
├── MuseStatusPanel.tsx
├── MuseMemoryPanel.tsx
├── MusePatternsPanel.tsx
├── MuseInstinctsPanel.tsx
├── MuseSuggestionsPanel.tsx
├── MuseRulesPanel.tsx
└── MuseErrorsPanel.tsx
```

`MuseEngine.tsx`는 탭 컨테이너 역할만 수행한다. 각 패널은 `api/muse.ts` 기반 hook을 사용하거나 필요한 hook을 신규 생성한다.

---

## 5. 패널 상세

| 패널 | 내용 |
|------|------|
| Status | MUSE 상태, memory count, feedback acceptance |
| Memory | memory summary, context search |
| Patterns | patterns list/filter/detail |
| Instincts | instincts list/export/import entry |
| Suggestions | suggestions list + accept/reject |
| Rules | rules list + enable/disable/delete |
| Errors | errors list + generate hook |

---

## 6. 수용 기준

- `/engines/muse`가 `MuseEngine`을 렌더링한다.
- MUSE 전용 `/api/muse/*` 계약을 사용한다.
- suggestion/rule mutation은 성공 후 관련 query를 invalidate한다.
- `AiEngines.tsx`에 MUSE 상세 전용 JSX가 남지 않는다.
- 대상 테스트와 build가 통과한다.


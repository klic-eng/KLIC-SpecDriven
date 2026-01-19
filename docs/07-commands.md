# 7. 명령어 레퍼런스 & 예시

## 7.1 명령어 레퍼런스

### 기획/스펙

| 명령어 | 설명 |
|--------|------|
| `gido init` | 프로젝트 초기화 |
| `/gido-plan` | 21개 질문 기반 기획 |
| `/gido-plan --analyze` | 레거시 분석 후 기획 |
| `/gido-hada {idea}` | 창의적 도메인 연결 (10개 분야) |
| `/gido-spec new {name}` | 새 스펙 생성 |
| `/gido-spec validate` | 스펙 유효성 검증 |
| `/gido-spec list` | 스펙 목록 |
| `gido spec status {id}` | 스펙 상태 확인 |

### 역공학

| 명령어 | 설명 |
|--------|------|
| `/gido-reverse` | 전체 역공학 프로세스 |
| `/gido-reverse scan` | 파일/심볼 스캔 |
| `/gido-reverse scan --suggest-domains` | 도메인 경계 자동 식별 |
| `/gido-reverse scan --complexity` | 코드 복잡도 분석 |
| `/gido-reverse extract` | 스펙 초안 추출 |
| `/gido-reverse review` | 초안 검토 |
| `/gido-reverse finalize` | 스펙 확정 |

**복잡도 분석 지표:**
- **LOC**: 코드 줄 수
- **순환 복잡도**: 분기 복잡도 (McCabe)
- **의존성 깊이**: 모듈 간 결합도
- **테스트 커버리지**: 테스트 존재 비율

### 실행/품질

| 명령어 | 설명 |
|--------|------|
| `gido amen {id}` | 기도 강림 (코드 생성) |
| `gido amen {id} --dry-run` | 시뮬레이션 모드 |
| `gido push {id}` | 기도 올림 (PR 생성) |
| `gido push {id} --to github` | GitHub PR 생성 |
| `/gido-trust` | TRUST 5 전체 검증 |
| `/gido-trust --testable` | 개별 원칙 검증 |
| `gido report` | 품질 리포트 생성 |
| `/gido-debug` | 체계적 디버깅 시작 |
| `/gido-review` | 2단계 코드 리뷰 |
| `/gido-bootstrap` | 프로젝트 스캐폴딩 |

### 기도북 (Prayer Book)

| 명령어 | 설명 |
|--------|------|
| `gido prayer-book list` | 기도 목록 |
| `gido prayer-book list --status draft` | 상태별 필터링 |
| `gido prayer-book answer {id}` | 응답 표시 |
| `gido prayer-book archive {id}` | 아카이빙 |
| `gido prayer-book delete {id}` | 삭제 |

### 통합 (Integration)

| 명령어 | 설명 |
|--------|------|
| `gido integrate github` | GitHub 연동 |
| `gido integrate jira` | Jira 연동 |
| `gido integrate slack` | Slack 연동 |

### 워크플로우

| 명령어 | 설명 |
|--------|------|
| `gido workflow start` | 워크플로우 시작 |
| `gido workflow status` | 상태 확인 |

### 분석

| 명령어 | 설명 |
|--------|------|
| `gido impact {id}` | 영향 분석 |
| `gido impact {id} --dot` | DOT 형식 출력 |
| `gido check-update` | 업데이트 확인 |
| `gido self-update` | 자동 업데이트 |

### Git

| 명령어 | 설명 |
|--------|------|
| `gido git setup-hooks` | Git 훅 설정 |
| `gido git commit` | 기반 커밋 생성 |

---

## 7.2 예시 시나리오

### 예시 1: 초보 개발자가 새 프로젝트 시작

```
User: /gido-plan

Claude: 안녕하세요! 프로젝트 기획을 도와드리겠습니다.

        Q1/21. 만들고 싶은 프로젝트의 이름은 무엇인가요?

User: 헬스메이트

Claude: Q2/21. "헬스메이트"를 한 문장으로 요약해 볼 수 있을까요?

User: 바쁜 직장인을 위한 간편 식단 기록 앱

... (Q3~Q21 진행) ...

Claude: Q7/21. 핵심 기능은 무엇인가요?
        hada를 실행하여 창의적 영감을 얻으시겠습니까?

User: 네

Claude: [/gido-hada 실행]
        10가지 도메인 중 연결: 역사 📜
        조선시대 사열찬(四節饌) - 계절별 4가지 식단 기록 시스템에서 영감!
        계절별 추천 식단 기능을 추가하면 어떨까요?

User: 좋아요!

Claude: 기획이 완료되었습니다!

        📁 생성된 스펙:
        .specs/health-mate/
        ├── requirements.md (EARS + RFC 2119 형식)
        ├── design.md
        └── tasks.md

        gido amen으로 코드 생성을 시작하시겠습니까?

User: gido amen health-mate --dry-run

Claude: [시뮬레이션 모드]
        다음 작업이 실행됩니다:
        - Phase 1: 데이터베이스 스키마 (3 태스크)
        - Phase 2: API 엔드포인트 (5 태스크)
        - Phase 3: React 컴포넌트 (4 태스크)

        실행하시겠습니까?

User: 네

Claude: [TDD 시작]
        Phase 1, Task 1.1: 데이터베이스 스키마 생성

        [RED] 테스트 작성 중...
```

### 예시 2: 개발자가 레거시 프로젝트 분석

```
User: /gido-reverse

Claude: 프로젝트를 분석합니다...

        📊 분석 결과:

        파일: 120개
        언어: TypeScript (85%), JavaScript (15%)

        추정 도메인:
          - auth (신뢰도 92%) - 15개 파일
          - core (신뢰도 88%) - 25개 파일
          - api (신뢰도 75%) - 10개 파일

        역공학을 진행할까요?

User: 네

Claude: [scan] 파일/심볼 스캔 중...
        [extract] 스펙 초안 생성 중...

        📋 추출된 스펙 (auth 도메인):

        1.1 WHEN 사용자가 로그인하면
            THE SYSTEM SHALL JWT 토큰을 발급해야 한다 (MUST)
            (신뢰도: 높음)

        검토가 필요합니다. 수정하시겠습니까?

User: 승인

Claude: [finalize] 스펙 확정 완료

        📁 생성된 스펙:
        .specs/auth/
        ├── requirements.md
        ├── design.md
        └── tasks.md

        추가 개발이 필요하신가요?

User: gido amen auth --template rest-api

Claude: [코드 생성 시작]
```

### 예시 3: 기도 사이클 완료

```
User: gido amen user-auth

Claude: 기도 강림 (코드 생성)을 시작합니다...

        [Phase 1] 기반 구조
        ✅ Task 1.1: 데이터베이스 스키마
        ✅ Task 1.2: API 기본 구조
        ✅ Task 1.3: 인증 미들웨어

        [Phase 2] 핵심 기능
        ✅ Task 2.1: 로그인 API
        ✅ Task 2.2: 회원가입 API
        ✅ Task 2.3: 토큰 갱신

        모든 태스크 완료!

        TRUST 5 검증을 시작합니다...

Claude: [/gido-trust 자동 실행]

        📊 TRUST 5 점수: 87/100

        T  (Test-first)  : ✅ 92/100 - 커버리지 91%
        R  (Readable)    : ✅ 85/100 - 복잡도 평균 7.2
        U  (Unified)     : ✅ 88/100 - 패턴 일관성 유지
        S  (Secured)     : ✅ 90/100 - OWASP 준수
        T  (Trackable)   : ✅ 80/100 - 커밋 메시지 규칙 준수

        2단계 리뷰를 진행합니다...

Claude: [/gido-review 자동 실행]

        [Stage 1] Spec Compliance Review
        ✅ 모든 요구사항 충족
        ✅ 누락된 기능 없음
        ✅ 불필요한 기능 없음

        [Stage 2] Code Quality Review
        ✅ 코드 품질 양호
        ✅ 테스트 품질 양호
        ✅ 성능/보안 양호

        PR을 생성하시겠습니까?

User: gido push user-auth --to github

Claude: 기도 올림 (PR 생성)을 시작합니다...

        📝 PR 생성 완료!
        URL: https://github.com/username/repo/pull/123

        제목: [user-auth] 사용자 인증 기능 구현
        본문: ## Summary
              • JWT 기반 인증 구현
              • 로그인/회원가입/토큰 갱신 API

              ## Test plan
              • ✅ 단위 테스트 42개 통과
              • ✅ 통합 테스트 8개 통과
              • ✅ 커버리지 91%

User: gido prayer-book answer user-auth --quality 95

Claude: 🙏 기도 응답 완료!

        user-auth 기도가 응답되었습니다.
        품질 점수: 95/100

User: gido prayer-book archive user-auth

Claude: ✅ 기도북에 아카이빙되었습니다.
```

---

## 7.3 마이그레이션 가이드

### 이전 명령어 → 새 명령어

| 이전 | 새 명령어 |
|------|----------|
| `/socrates` | `/gido-plan` |
| `/serendipity` | `/gido-hada` |
| `/spec` | `gido spec` |
| `/sdd-reverse` | `/gido-reverse` |
| `/sdd-analyze` | `/gido-reverse scan` |
| `/run` | `gido amen` |
| `/trust` | `/gido-trust` |
| `/debug` | `/gido-debug` |
| `/review` | `/gido-review` |
| `/bootstrap` | `/gido-bootstrap` |

---

[← Superpowers](./06-superpowers.md) | [목차](../SKILL-DESIGN.md) | [설정 →](./08-preferences.md)

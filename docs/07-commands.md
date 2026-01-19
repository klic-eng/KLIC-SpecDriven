# 7. 명령어 레퍼런스 & 예시

## 9. 명령어 레퍼런스

### 9.1 KLIC 테마

#### 기획/스펙

| 명령어 | 설명 |
|--------|------|
| `klic init` | 프로젝트 초기화 |
| `/klic-plan` | 21개 질문 기반 기획 |
| `/klic-plan --analyze` | 레거시 분석 후 기획 |
| `/klic-hada {idea}` | 창의적 도메인 연결 (10개 분야) |
| `/klic-spec new {name}` | 새 스펙 생성 |
| `/klic-spec validate` | 스펙 유효성 검증 |
| `/klic-spec list` | 스펙 목록 |

#### 역공학

| 명령어 | 설명 |
|--------|------|
| `/klic-reverse` | 전체 역공학 프로세스 |
| `/klic-reverse scan` | 파일/심볼 스캔 |
| `/klic-reverse scan --suggest-domains` | 도메인 경계 자동 식별 |
| `/klic-reverse scan --complexity` | 코드 복잡도 분석 |
| `/klic-reverse extract` | 스펙 초안 추출 |
| `/klic-reverse review` | 초안 검토 |
| `/klic-reverse finalize` | 스펙 확정 |

**복잡도 분석 지표:**
- **LOC**: 코드 줄 수
- **순환 복잡도**: 분기 복잡도 (McCabe)
- **의존성 깊이**: 모듈 간 결합도
- **테스트 커버리지**: 테스트 존재 비율

#### 실행/품질

| 명령어 | 설명 |
|--------|------|
| `/klic-run {feature}` | 스펙 기반 구현 시작 |
| `/klic-run --task {id}` | 특정 태스크 실행 |
| `/klic-trust` | TRUST 5 전체 검증 |
| `/klic-trust --report` | 품질 리포트 생성 |
| `/klic-debug` | 체계적 디버깅 시작 |
| `/klic-review` | 2단계 코드 리뷰 |
| `/klic-bootstrap` | 프로젝트 스캐폴딩 |

### 9.2 GIDO 테마

#### 기획/스펙

| 명령어 | 설명 |
|--------|------|
| `gido init` | 프로젝트 초기화 |
| `/gido-plan` | 21개 질문 기반 기획 |
| `/gido-plan --analyze` | 레거시 분석 후 기획 |
| `/gido-hada {idea}` | 창의적 도메인 연결 (10개 분야) |
| `/gido-spec new {name}` | 새 스펙 생성 |
| `/gido-spec validate` | 스펙 유효성 검증 |
| `/gido-spec list` | 스펙 목록 |

#### 역공학

| 명령어 | 설명 |
|--------|------|
| `/gido-reverse` | 전체 역공학 프로세스 |
| `/gido-reverse scan` | 파일/심볼 스캔 |
| `/gido-reverse scan --suggest-domains` | 도메인 경계 자동 식별 |
| `/gido-reverse scan --complexity` | 코드 복잡도 분석 |
| `/gido-reverse extract` | 스펙 초안 추출 |
| `/gido-reverse review` | 초안 검토 |
| `/gido-reverse finalize` | 스펙 확정 |

#### 실행/품질

| 명령어 | 설명 |
|--------|------|
| `/gido-run {feature}` | 스펙 기반 구현 시작 |
| `/gido-run --task {id}` | 특정 태스크 실행 |
| `/gido-trust` | TRUST 5 전체 검증 |
| `/gido-trust --report` | 품질 리포트 생성 |
| `/gido-debug` | 체계적 디버깅 시작 |
| `/gido-review` | 2단계 코드 리뷰 |
| `/gido-bootstrap` | 프로젝트 스캐폴딩 |

---

## 10. 예시 시나리오

### 10.1 비개발자가 새 프로젝트 시작 (KLIC)

```
User: /klic-plan

Claude: 안녕하세요! 프로젝트 기획을 도와드리겠습니다.

        Q1/21. 만들고 싶은 프로젝트의 이름은 무엇인가요?

User: 헬스메이트

Claude: Q2/21. "헬스메이트"를 한 문장으로 요약해 볼 수 있을까요?

User: 바쁜 직장인을 위한 간편 식단 기록 앱

... (Q3~Q21 진행) ...

Claude: 기획이 완료되었습니다!

        📁 생성된 스펙:
        .specs/health-mate/
        ├── requirements.md (EARS 형식)
        ├── design.md
        └── tasks.md

        구현을 시작하시겠습니까?

User: /klic-run health-mate

Claude: [TDD 시작]
        Task 1.1: 데이터베이스 스키마 생성

        [RED] 테스트 작성 중...
```

### 10.2 개발자가 레거시 프로젝트 분석 (GIDO)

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
            THE SYSTEM SHALL JWT 토큰을 발급해야 한다
            (신뢰도: 높음)

        검토가 필요합니다. 수정하시겠습니까?

User: 승인

Claude: [finalize] 스펙 확정 완료

        📁 생성된 스펙:
        .specs/auth/
        ├── requirements.md
        ├── design.md
        └── tasks.md
```

---

## 11. 마이그레이션 가이드

### 11.1 이전 명령어 → 새 명령어

| 이전 | KLIC | GIDO |
|------|------|------|
| `/socrates` | `/klic-plan` | `/gido-plan` |
| `/spec` | `/klic-spec` | `/gido-spec` |
| `/sdd-reverse` | `/klic-reverse` | `/gido-reverse` |
| `/sdd-analyze` | `/klic-reverse scan` | `/gido-reverse scan` |
| `/run` | `/klic-run` | `/gido-run` |
| `/trust` | `/klic-trust` | `/gido-trust` |
| `/debug` | `/klic-debug` | `/gido-debug` |
| `/review` | `/klic-review` | `/gido-review` |
| `/bootstrap` | `/klic-bootstrap` | `/gido-bootstrap` |

### 11.2 설정 파일 위치

| 이전 | KLIC | GIDO |
|------|------|------|
| `.klic/` | `.klic/` | `.gido/` |

---

[← Superpowers](./06-superpowers.md) | [목차](../SKILL-DESIGN.md) | [설정 →](./08-preferences.md)

---
name: gido:muse:read
description: MUSE 메모리 파일 읽기 시 사용 (soul, memory, heartbeat)
cli_command: gido muse read --type <type>
category: muse
arguments:
  - name: --type
    description: 읽을 파일 유형 (soul, memory, heartbeat, instincts)
    required: true
    type: string
  - name: --format
    description: 출력 형식 (text, markdown, json)
    required: false
    type: string
examples:
  - command: gido muse read --type soul
    description: 프로젝트 soul 읽기
  - command: gido muse read --type memory --format json
    description: 메모리를 JSON으로 읽기
related:
  - gido:muse:list
  - gido:muse:write
  - gido:muse:append
workflows:
  - name: "MUSE 읽기 워크플로우"
    steps:
      - gido:muse:list
      - gido:muse:read
      - 내용 검토
      - gido:muse:append 또는 gido:muse:write
---

# /gido:muse:read - MUSE 파일 읽기

## 개요

MUSE 메모리 파일을 읽고 표시합니다. 프로젝트 soul, 학습된 메모리, 활동 heartbeat, 또는 직관 패턴에 액세스합니다.

**핵심 원칙**: 학습된 지식 액세스. 무엇이 학습되었는지 이해하기 위해 메모리를 읽으세요.

## 사용 시기

**다음 경우에 사용:**
- 프로젝트 정체성과 비전 검토 시
- 학습된 패턴과 지식 확인 시
- 활동 기록 보기 시
- 분석을 위한 직관 패턴 읽기 시

**다음 경우에 사용하지 마세요:**
- 새 엔트리 추가 시 (`/gido:muse:append` 사용)
- 파일 내용 쓰기 시 (`/gido:muse:write` 사용)
- 패턴 분석 실행 시 (`/gido:muse:analyze` 사용)

## CLI 명령어

```bash
gido muse read --type <type> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `--type` | string | 예 | 파일 유형: soul, memory, heartbeat, instincts |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--format` | string | 출력: text, markdown, json | text |
| `--limit` | number | 출력 줄 제한 (큰 파일용) | 100 |
| `--filter` | string | 키워드로 내용 필터링 | - |

## 사용 예시

### 프로젝트 Soul 읽기

```bash
gido muse read --type soul
```

**출력:**
```markdown
# 프로젝트 Soul

## 비전
단순화된 워크플로우를 통해 모두에게 테스트 주도 개발을 접근 가능하게 하는 스펙 주도 개발 도구.

## 철학
- **간단한 스펙, 공식적 구현**: PM은 Chobo (PDCA) 작성, 개발자는 GIDO (EARS + RFC 2119) 구현
- **세계 연결**: 비기술적 요구사항과 공식적 스펙 사이 번역
- **자동화를 통한 품질**: 자동화된 검증, 테스트, 준수 검사
- **지속적 학습**: 모든 세션과 코드베이스에서 학습하는 MUSE 시스템

## 정체성
**GIDO CLI**: Get It Done with Order

우리는 스펙 주도 개발을 위한 Rust 기반 명령줄 도구입니다. 다음을 사용합니다:
- 명확한 요구사항을 위한 EARS (Easy Approach to Requirements Syntax)
- 모호하지 않은 스펙을 위한 RFC 2119 키워드 (MUST/SHOULD/MAY)
- 품질 코드를 위한 TDD (Test-Driven Development)
- 비개발자를 위한 PDCA 워크플로우

## 가치
- **품질 우선**: 코드 품질을 타협하지 않음
- **모든 곳에 자동화**: 자동화할 수 있다면 해야 함
- **지속적 학습**: 모든 세션은 새로운 것을 가르침
- **사용자 공감**: PM과 기획자에게도 도구를 접근 가능하게
- **표준 준수**: 한국 AI 기본법과 헌법 규칙 준수

## 목표

### 단기 (0-3개월)
- 티어 1-5 스킬 개선 완료 (44/58 스킬)
- MUSE 학습 시스템 통합
- 168+ 테스트 커버리지 달성
- 웹 대시보드 다듬기

### 중기 (3-6개월)
- Claude Code와 완전한 MUSE 자동화
- 다국어 지원 (Rust 이상)
- 엔터프라이즈 기능 (팀 협업)
- 인기 도구와 통합

### 장기 (6개월 이상)
- 자기 개선 AI 시스템
- 자율 패턴 발견
- 프로젝트 간 지식 전이
- 업계 표준 스펙 주도 개발

## 핵심 원칙

1. **K-SPEC-001**: 요구사항이 구현을 주도
2. **K-TDD-001**: 코드 전에 테스트
3. **K-THINK-001**: 영어로 생각, 한국어로 출력
4. **KLAW 준수**: 한국 AI 기본법 준수

---
*마지막 업데이트: 2026-02-09*
```

### 학습된 메모리 읽기

```bash
gido muse read --type memory
```

**출력:**
```markdown
# MUSE 메모리

## 학습 통계

- **전체 패턴**: 142개
- **추출된 스킬**: 5개
- **확립된 규칙**: 3개
- **학습 속도**: 하루 12개 패턴

## 도메인 지식

### 인증 (42개 패턴)
**가장 일반적인 패턴:**
- 15분 만료 JWT 토큰 생성 (95% 신뢰도)
- bcrypt를 사용한 비밀번호 해싱 (88% 신뢰도)
- `?` 연산자로 오류 전파 (92% 신뢰도)

**학습 출처:**
- `src/auth/login.rs` (23회 발생)
- `src/auth/token.rs` (15회 발생)
- `src/api/auth.rs` (4회 발생)

### 데이터베이스 (38개 패턴)
**가장 일반적인 패턴:**
- Diesel ORM 쿼리 구조 (91% 신뢰도)
- 트랜잭션 블록 처리 (85% 신뢰도)
- 연결 풀링 구성 (78% 신뢰도)

### API 설계 (35개 패턴)
**가장 일반적인 패턴:**
- `/:id` 파라미터와 Axum 라우터 (87% 신뢰도)
- JSON 응답 형식 일관성 (94% 신뢰도)
- `ApiError` 열거형으로 오류 처리 (89% 신뢰도)

### 테스트 (31개 패턴)
**가장 일반적인 패턴:**
- 단위 테스트 파일 명명: `*_test.rs` (98% 신뢰도)
- Testcontainers로 통합 테스트 설정 (76% 신뢰도)
- 테스트 케이스 설명 형식 (82% 신뢰도)

## 코드 패턴

### Rust 패턴 (67개 패턴)
- Result 타입 오류 처리
- tokio와 비동기/await
- 복잡한 구조체용 빌더 패턴
- Clone vs Copy 의미론
- 수명 주석

### TypeScript 패턴 (28개 패턴)
- 인터페이스 우선 설계
- 비동기/await 패턴
- React 훅 패턴
- 판별된 공용체를 위한 타입 가드

### Python 패턴 (15개 패턴)
- 모든 함수에 타입 힌트
- 리소스를 위한 컨텍스트 관리자
- 구조화된 데이터를 위한 데이터클래스
- 시퀀스를 위한 제너레이터 패턴

## 학습한 교훈

### 세션 2026-02-09: 스펙 개선 프로젝트
**학습된 패턴**: 향상된 스킬 템플릿 형식
- **이전**: 간단한 frontmatter
- **이후**: name, description, cli_command, category, arguments, examples, related, workflows가 포함된 포괄적 frontmatter
- **결과**: 더 나은 발견 가능성과 사용

**핵심 통찰**: 사용자는 다음이 필요합니다:
- 명확한 "사용 시기" 지침
- 포괄적인 예시
- 관련 명령어 참조
- 워크플로우 다이어그램

### 세션 2026-02-08: Chobo PDCA 구현
**학습된 패턴**: 비개발자를 위한 PDCA
- Chobo (단순화) → GIDO (공식) 변환
- 5개 파일 구조: requirements, design, tasks, acceptance, report
- PM 사용자와 성공적으로 테스트 완료

**핵심 통찰**: 언어와 복잡성이 중요합니다
- 비개발자는 EARS + RFC 2119를 어렵게 느낌
- PM에는 간단한 대화 형식이 더 효과적
- 변환 브릿지가 개발자 인수인계를 가능하게 함

### 세션 2026-02-07: MUSE 시스템 설계
**학습된 패턴**: 자기 강화 학습
- 원자적 패턴을 위한 instincts.jsonl
- 재사용 가능한 기능을 위한 skills/
- 강제 가능한 표준을 위한 rules/
- 자동화 트리거를 위한 hooks/

**핵심 통찰**: 체계적인 패턴 캡처
- 모든 세션은 학습 가능한 패턴을 생성
- 신뢰도 점수는 신뢰성을 나타냄
- 높은 신뢰도 (90%+) = 자동 적용
- 중간 신뢰도 (70-89%) = 확인과 제안
- 낮은 신뢰도 (<70%) = 수동 검토만

---
*전체 패턴: 142개*
*마지막 업데이트: 2026-02-09 17:00*
```

### 활동 Heartbeat 읽기

```bash
gido muse read --type heartbeat
```

**출력:**
```markdown
# MUSE Heartbeat

## 활동 로그

| 날짜 | 이벤트 | 상세 | 영향 |
|------|-------|---------|--------|
| 2026-02-09 17:00 | 패턴 학습 | 코드 분석에서 12개 새 패턴 학습 | +12 직관 |
| 2026-02-09 16:45 | 스킬 추출 | 오류 처리 스킬 추출 | +1 스킬 |
| 2026-02-09 15:30 | 스펙 개선 | 티어 5 스킬 완료 (9개 Chobo 명령) | +9 스킬 |
| 2026-02-09 14:30 | MUSE 초기화 | MUSE 메모리 시스템 초기화 | 시스템 준비 |
| 2026-02-08 10:00 | Chobo 생성 | PM을 위한 PDCA 워크플로우 생성 | +1 워크플로우 |
| 2026-02-07 09:15 | 규칙 추가 | K-THINK-001 추가 (영어로 생각) | +1 규칙 |

## 학습 속도

| 기간 | 패턴 | 스킬 | 규칙 | 평균 신뢰도 |
|--------|----------|--------|-------|-------------------|
| 1주차 | 45 | 2 | 1 | 82% |
| 2주차 | 67 | 3 | 1 | 85% |
| 3주차 | 30 | 0 | 1 | 88% |
| **전체** | **142** | **5** | **3** | **85%** |

## 마일스톤

- [x] MUSE 시스템 초기화됨
- [x] 첫 패턴 학습됨
- [x] 첫 스킬 추출됨
- [x] 100 패턴 마일스톤
- [x] 첫 자동화 훅 활성화
- [ ] 200 패턴 마일스톤
- [ ] 10개 스킬 추출
- [ ] 완전한 Claude Code 통합

## 학습 추세

```
학습된 패턴
      |
  180  |                    ● 최신
      |               ●
  120  |          ● ●
      |     ● ● ●
   60  |● ● ● ● ●
      +---------------------
        1주  2주  3주  4주  5주
```

## 건강 상태

**전체**: 🟢 건강함
- **학습률**: 하루 12 패턴 (활동)
- **패턴 품질**: 85% 평균 신뢰도 (높음)
- **메모리 성장**: 지속 가능
- **자동화**: 4개 훅 활성화

---
*마지막 Heartbeat: 2026-02-09 17:00*
```

### 직관 패턴 읽기

```bash
gido muse read --type instincts --limit 20
```

**출력:**
```json
{"id": "instinct_001", "pattern": "jwt_creation", "trigger": "user_authenticated", "action": "create_jwt_token_with_15min_expiration", "confidence": 0.95, "occurrences": 42, "created_at": "2026-02-08T10:00:00Z", "source": "code_analysis"}
{"id": "instinct_002", "pattern": "error_propagation", "trigger": "function_returns_result", "action": "use_question_operator_for_propagation", "confidence": 0.92, "occurrences": 67, "created_at": "2026-02-08T10:05:00Z", "source": "code_analysis"}
{"id": "instinct_003", "pattern": "password_hashing", "trigger": "storing_password", "action": "use_bcrypt_with_minimum_12_rounds", "confidence": 0.88, "occurrences": 15, "created_at": "2026-02-08T10:10:00Z", "source": "code_analysis"}
{"id": "instinct_004", "pattern": "transaction_handling", "trigger": "database_write_operation", "action": "use_transaction_blocks", "confidence": 0.85, "occurrences": 23, "created_at": "2026-02-08T10:15:00Z", "source": "code_analysis"}
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:muse:list` | 모든 MUSE 파일 나열 |
| `/gido:muse:write` | MUSE 파일 직접 쓰기 |
| `/guse:muse:append` | MUSE 파일에 엔트리 추가 |
| `/gido:muse:analyze` | 학습을 위한 패턴 분석 |

## 팁

- **--limit 사용**: instincts.jsonl 같은 큰 파일의 경우 `--limit`로 미리보기
- **내용 필터링**: 특정 키워드 검색에 `--filter` 사용
- **JSON 형식**: 프로그래밍 방식 액세스에 `--format json` 사용
- **정기 검토**: 학습된 패턴 새로고침을 위해 주간으로 메모리 읽기

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "파일을 찾을 수 없음" | 먼저 `gido muse init` 실행 |
| "파일 비어있음" | 아직 학습된 패턴 없음, `gido muse analyze` 실행 |
| "권한 거부됨" | 파일 권한 확인 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 파일 읽기 성공 | 내용 검토 |
| 1 | 파일을 찾을 수 없음 | `gido muse init` 실행 |
| 2 | 유효하지 않은 유형 | 유효한 유형 사용: soul, memory, heartbeat, instincts |
| 3 | 읽기 오류 | 권한과 파일 형식 확인 |

## 필터링 예시

### 키워드로 메모리 필터링

```bash
gido muse read --type memory --filter "authentication"
```

인증 관련 패턴만 표시합니다.

### 출력 제한

```bash
gido muse read --type instincts --limit 10
```

처음 10개 직관 패턴만 표시합니다.

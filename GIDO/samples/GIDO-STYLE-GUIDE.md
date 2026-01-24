# GIDO Style 요구사항 작성 가이드

## 1. 요구사항 ID 체계

### 1.1 GIDO Style 접두사

| 접두사 | 전체명 | 의미 | 색상 코드 |
|--------|--------|------|-----------|
| **G-FUN-** | GIDO Functional | 기능적 요구사항 | `#4CAF50` (녹색) |
| **G-OPS-** | GIDO Operational | 운영/품질/비기능 | `#FF9800` (주황) |
| **G-BIZ-** | GIDO Business | 비즈니스 로직/규칙 | `#2196F3` (파랑) |
| **G-DAT-** | GIDO Data | 데이터 스키마/구조 | `#9C27B0` (보라) |

### 1.2 ID 구조

```
G-{TYPE}-{DOMAIN}-{NUMBER}
```

| 부분 | 설명 | 예시 |
|------|------|------|
| `G-` | GIDO 접두사 | 고정 |
| `{TYPE}` | 요구사항 유형 | FUN, OPS, BIZ, DAT |
| `{DOMAIN}` | 도메인 (선택) | AUTH, PAY, USER |
| `{NUMBER}` | 순번 | 001, 002, 010 |

### 1.3 ID 예시

```
G-FUN-AUTH-001    # 기능: 인증 도메인 1번
G-OPS-PERF-001    # 운영: 성능 관련 1번
G-BIZ-PRICE-001   # 비즈니스: 가격 규칙 1번
G-DAT-USER-001    # 데이터: 사용자 스키마 1번
```

---

## 2. EARS 형식 (Easy Approach to Requirements Syntax)

### 2.1 기본 패턴

| 패턴 | 형식 | 용도 |
|------|------|------|
| **Ubiquitous** | THE SYSTEM SHALL [action] | 항상 적용되는 요구사항 |
| **Event-driven** | WHEN [event] THE SYSTEM SHALL [action] | 이벤트 발생 시 |
| **State-driven** | WHILE [state] THE SYSTEM SHALL [action] | 특정 상태 동안 |
| **Optional** | WHERE [condition] THE SYSTEM SHALL [action] | 특정 조건에서 |
| **Unwanted** | IF [condition] THEN THE SYSTEM SHALL [action] | 예외/에러 처리 |

### 2.2 작성 예시

#### Ubiquitous (항상)
```markdown
**G-OPS-SEC-001**: THE SYSTEM SHALL 모든 비밀번호를 bcrypt로 해시해야 한다 (MUST)
```

#### Event-driven (이벤트)
```markdown
**G-FUN-AUTH-001**: WHEN 사용자가 로그인하면
    THE SYSTEM SHALL JWT 토큰을 발급해야 한다 (MUST)
```

#### State-driven (상태)
```markdown
**G-BIZ-CART-001**: WHILE 장바구니에 상품이 있으면
    THE SYSTEM SHALL 결제 버튼을 활성화해야 한다 (MUST)
```

#### Optional (조건)
```markdown
**G-BIZ-SHIP-001**: WHERE 배송지가 제주도이면
    THE SYSTEM SHALL 추가 배송비 3,000원을 적용해야 한다 (MUST)
```

#### Unwanted (예외)
```markdown
**G-FUN-PAY-003**: IF 결제가 실패하면
    THEN THE SYSTEM SHALL 실패 사유를 표시해야 한다 (MUST)
```

---

## 3. RFC 2119 키워드

### 3.1 의무 수준

| 키워드 | 수준 | 의미 | 예외 허용 |
|--------|------|------|-----------|
| **MUST** | 필수 | 절대적으로 필요함 | ❌ |
| **SHALL** | 필수 | MUST와 동일 | ❌ |
| **MUST NOT** | 금지 | 절대 해서는 안됨 | ❌ |
| **SHOULD** | 권장 | 강력히 권장하나 예외 가능 | ⚠️ 정당한 사유 필요 |
| **SHOULD NOT** | 비권장 | 피해야 하나 예외 가능 | ⚠️ 정당한 사유 필요 |
| **MAY** | 선택 | 구현 여부 선택 가능 | ✅ |

### 3.2 우선순위 매핑

| RFC 2119 | 우선순위 | 의미 |
|----------|----------|------|
| MUST / SHALL | **P0** | 반드시 구현 |
| SHOULD | **P1** | 구현 권장 |
| MAY | **P2** | 선택적 구현 |

### 3.3 사용 예시

```markdown
# P0 (필수)
THE SYSTEM SHALL 비밀번호를 암호화해야 한다 (MUST)
THE SYSTEM MUST NOT 평문 비밀번호를 저장해서는 안 된다

# P1 (권장)
THE SYSTEM SHOULD 로그인 기록을 보관해야 한다

# P2 (선택)
THE SYSTEM MAY 2단계 인증을 제공할 수 있다
```

---

## 4. 요구사항 유형별 가이드

### 4.1 G-FUN (기능 요구사항)

**특징:**
- 시스템이 "무엇을 해야 하는가"
- 사용자 관점의 기능
- 입력 → 처리 → 출력

**좋은 예:**
```markdown
**G-FUN-AUTH-001**: WHEN 사용자가 유효한 이메일과 비밀번호를 입력하면
    THE SYSTEM SHALL 인증하고 JWT 토큰을 반환해야 한다 (MUST)
```

**나쁜 예:**
```markdown
# ❌ 너무 모호함
**G-FUN-AUTH-001**: THE SYSTEM SHALL 로그인 기능을 제공해야 한다

# ❌ 구현 세부사항 포함
**G-FUN-AUTH-001**: THE SYSTEM SHALL bcrypt로 비밀번호를 검증해야 한다
```

### 4.2 G-OPS (운영/품질 요구사항)

**특징:**
- 시스템이 "어떻게 동작해야 하는가"
- 성능, 보안, 가용성, 확장성
- 측정 가능한 지표 포함

**카테고리:**
- `G-OPS-PERF-*`: 성능 (Performance)
- `G-OPS-SEC-*`: 보안 (Security)
- `G-OPS-AVAIL-*`: 가용성 (Availability)
- `G-OPS-SCALE-*`: 확장성 (Scalability)

**좋은 예:**
```markdown
**G-OPS-PERF-001**: THE SYSTEM SHALL 로그인 요청을 200ms 이내에 처리해야 한다 (MUST)

**G-OPS-SEC-001**: THE SYSTEM SHALL 비밀번호를 bcrypt(cost=12)로 해시해야 한다 (MUST)
```

### 4.3 G-BIZ (비즈니스 요구사항)

**특징:**
- 비즈니스 규칙과 정책
- 도메인 로직
- 계산/검증 규칙

**좋은 예:**
```markdown
**G-BIZ-PRICE-001**: WHEN 할인 코드가 적용되면
    THE SYSTEM SHALL 최종 가격에서 할인율을 차감해야 한다 (MUST)

**G-BIZ-POLICY-001**: WHEN 계정이 90일간 비활성 상태이면
    THE SYSTEM SHALL 휴면 계정으로 전환해야 한다 (MUST)
```

### 4.4 G-DAT (데이터 요구사항)

**특징:**
- 데이터 구조 정의
- 필드, 타입, 제약조건
- 관계 정의

**형식:**
```markdown
**G-DAT-{ENTITY}-001**: {Entity} 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `field_name`: TYPE [CONSTRAINT]
```

**좋은 예:**
```markdown
**G-DAT-USER-001**: User 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `id`: UUID (PK)
- `email`: VARCHAR(255) UNIQUE NOT NULL
- `password_hash`: VARCHAR(255) NOT NULL
- `created_at`: TIMESTAMP DEFAULT NOW()
```

---

## 5. 파일 구조

```
.specs/{spec-name}/
├── requirements.md     # 요구사항 명세 (필수)
├── design.md           # 설계 문서 (권장)
├── tasks.md            # 태스크 목록 (권장)
└── status.toml         # 상태 추적 (자동 생성)
```

### 5.1 requirements.md 템플릿

```markdown
# {Feature Name} - 요구사항 명세서

> GIDO Style + EARS + RFC 2119 형식

## 1. 기능 요구사항 (G-FUN)

### 1.1 {Sub-feature}

**G-FUN-{DOMAIN}-001**: WHEN [조건]
    THE SYSTEM SHALL [행동] (MUST/SHOULD/MAY)

## 2. 운영/품질 요구사항 (G-OPS)

**G-OPS-{CATEGORY}-001**: THE SYSTEM SHALL [요구사항] (MUST)

## 3. 비즈니스 요구사항 (G-BIZ)

**G-BIZ-{DOMAIN}-001**: WHEN [조건]
    THE SYSTEM SHALL [비즈니스 규칙] (MUST)

## 4. 데이터 요구사항 (G-DAT)

**G-DAT-{ENTITY}-001**: {Entity} 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `field`: TYPE CONSTRAINT

---

## 용어 정의

| 용어 | 정의 |
|------|------|
| ... | ... |

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0 | YYYY-MM-DD | 초안 작성 | ... |
```

---

## 6. CLI 명령어

```bash
# 스펙 생성
gido spec new user-auth

# 스펙 검증 (EARS + RFC 2119)
gido validate spec user-auth

# 동기화 검사 (코드에서 G-* ID 검색)
gido sync check user-auth -v

# 스펙 검색
gido search id G-FUN-AUTH-001 --code

# 스펙 내보내기
gido export html user-auth --theme dark
gido export csv -o requirements.csv
```

---

## 7. 레거시 호환성

GIDO CLI는 기존 표준 접두사도 지원합니다:

| GIDO Style | Legacy | 호환 |
|------------|--------|------|
| G-FUN-* | REQ-* | ✅ |
| G-OPS-* | NFR-* | ✅ |
| G-BIZ-* | BIZ-* | ✅ |
| G-DAT-* | DATA-* | ✅ |

기존 프로젝트는 점진적으로 GIDO Style로 마이그레이션할 수 있습니다.

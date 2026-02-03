# GIDO 요구사항 명세 가이드

## 요구사항 분류 체계

### 1. 12-카테고리 시스템

| 코드 | 카테고리 | 영문 | 설명 |
|------|----------|------|------|
| **G-SFR** | 기능 | Functional | 시스템이 수행해야 할 동작 |
| **G-DAR** | 데이터 | Data | 데이터 구조, 저장, 형식 |
| **G-INR(SIR)** | 인터페이스 | Interface | API, 연동, 프로토콜 |
| **G-COR** | 제약 | Constraint | 호환성, 환경, 제한사항 |
| **G-PER** | 성능 | Performance | 응답시간, 처리량, 용량 |
| **G-SER** | 보안 | Security | 인증, 암호화, 접근제어 |
| **G-TER** | 테스트 | Test | 테스트 요구사항, 품질 게이트 |
| **G-ACR** | 접근성 | Accessibility | 장애인 접근성, WCAG |
| **G-OPR** | 운영 | Operations | 배포, 모니터링, 로깅 |
| **G-MNR** | 유지보수 | Maintenance | 업데이트, 마이그레이션 |
| **G-USR** | 사용자경험 | User Experience | UX/UI, 사용성 |
| **G-SUR** | 지속가능성 | Sustainability | 확장성, 아키텍처 |

---

### 2. 4-티어 시스템

| 마커 | 티어 | 대상 | 범위 |
|------|------|------|------|
| ✅ | **MVP** | 최소 기능 제품 | 핵심 기능만, 빠른 검증 |
| 🔵 | **Core** | 핵심 제품 | MVP + 필수 품질 요소 |
| 🟡 | **Product** | 상용 제품 | Core + 사용자 편의 |
| 🔴 | **RFP** | 엔터프라이즈 | 전체 요구사항, 규정 준수 |

#### 티어 포함 관계

```
🔴 RFP     = MVP + Core + Product + RFP 전용
🟡 Product = MVP + Core + Product 전용
🔵 Core    = MVP + Core 전용
✅ MVP     = MVP 전용
```

---

### 3. 요구사항 ID 형식

```
[G-{카테고리}-{기능}-{번호}]

예시:
[G-SFR-AUTH-001]  → 기능/인증/1번
[G-PER-API-001]   → 성능/API/1번
[G-SER-ENC-001]   → 보안/암호화/1번
```

---

### 4. 요구사항 작성 형식

```markdown
{티어마커} **[G-{CAT}-{FUNC}-{NUM}]** {티어}
WHEN {조건}, 시스템은 **{MUST|SHOULD|MAY}** {동작}해야 한다
```

#### 예시

```markdown
✅ **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 입력하면, 시스템은 **MUST** JWT 토큰을 발급해야 한다

🔵 **[G-PER-AUTH-001]** Core+
시스템은 **SHOULD** 로그인 응답을 500ms 이내에 반환해야 한다

🟡 **[G-ACR-AUTH-001]** Product+
시스템은 **SHOULD** 스크린리더 호환 로그인 폼을 제공해야 한다
```

---

### 5. RFC 2119 키워드

| 키워드 | 의미 | 티어 기본값 |
|--------|------|-------------|
| **MUST** / **SHALL** | 절대 필수 | MVP |
| **SHOULD** | 강력 권장 | Core |
| **MAY** | 선택 사항 | Product |

---

### 6. GIDO 디렉토리 구조

```
.gido/                         # gido init 시 생성 (개발: .gido-dev/)
├── config/                    # 설정 파일
│   ├── preferences.toml       # 사용자 설정
│   ├── constitution.toml      # 프로젝트 규칙
│   └── skills.toml            # 스킬 설정
├── specs/                     # 스펙 문서 (이 디렉토리)
│   ├── README.md              # 이 파일
│   └── {spec-id}/
│       ├── requirements.md    # 요구사항 명세
│       ├── design.md          # 설계 문서
│       └── tasks.md           # 구현 작업 목록
├── guidelines/                # 코딩 가이드라인
├── modules/                   # 모듈
│   ├── main/                  # 메인 모듈
│   ├── sub/                   # 서브 모듈
│   └── themes/                # HTML 내보내기 테마
│       ├── default/
│       ├── company-example/
│       └── neon-startup/
├── cache/                     # 캐시 (gitignore)
└── CHANGELOG.md               # 변경 이력
```

---

### 7. YAML Frontmatter

```yaml
---
spec_id: "feature-name"
version: "1.0.0"
title: "기능 이름"
title_en: "Feature Name"
tier: "mvp|core|product|rfp"
status: "draft|review|approved|implemented"
priority: "critical|high|medium|low"
created_at: "2026-01-25"
updated_at: "2026-01-25"
tags: ["tag1", "tag2"]
estimation:
  complexity: "low|medium|high"
  scope: "small|medium|large"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/path/to/file"
dependencies:
  - "other-spec-id"
---
```

---

### 8. 카테고리별 키워드 힌트

| 카테고리 | 키워드 |
|----------|--------|
| G-SFR | 기능, 수행, 처리, 생성, 삭제, 조회, 등록 |
| G-DAR | 데이터, 저장, 형식, 스키마, DB, 테이블, JSON |
| G-INR(SIR) | API, 연동, 인터페이스, 프로토콜, REST, GraphQL |
| G-COR | 제약, 호환, 환경, 브라우저, 버전, 의존성 |
| G-PER | 성능, 응답시간, 처리량, TPS, 지연, 용량 |
| G-SER | 보안, 인증, 암호화, 권한, 접근제어, JWT |
| G-TER | 테스트, 검증, 커버리지, QA, 단위, 통합 |
| G-ACR | 접근성, 장애인, 스크린리더, WCAG, 키보드 |
| G-OPR | 운영, 배포, 모니터링, 로그, 알림, CI/CD |
| G-MNR | 유지보수, 업데이트, 마이그레이션, 패치 |
| G-USR | 사용자, UX, UI, 경험, 편의성, 브랜딩 |
| G-SUR | 지속가능, 확장, 스케일, 아키텍처, 모듈화 |

---

### 9. 필수 요구사항 (헌법 준수)

모든 스펙은 다음 필수 요구사항을 포함해야 한다 (헌법 K-SPEC-004 준수):

> **CLI 검증**: `gido sync --constitution` 명령으로 모든 스펙의 헌법 준수 여부를 자동 검증
> **자동 수정**: `gido sync --fix` 명령으로 누락된 필수 요구사항을 자동 삽입

#### 9.1 헌법 준수 (G-COR-CONST-*)

```markdown
✅ **[G-COR-CONST-001]** MVP
시스템은 **MUST** GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다

🔵 **[G-COR-CONST-002]** Core+
WHEN AI 기능을 사용하면, 시스템은 **MUST** 한국 AI 기본법 제10장을 준수해야 한다
```

#### 9.2 AI 투명성 (G-SER-AI-*) - AI 기능 사용 시 필수

```markdown
✅ **[G-SER-AI-001]** MVP
WHEN AI가 콘텐츠를 생성하면, 시스템은 **MUST** AI 생성 표시를 포함해야 한다

🔵 **[G-SER-AI-002]** Core+
WHEN AI가 콘텐츠를 생성하면, 시스템은 **SHOULD** 투명성 메타데이터를 포함해야 한다:
- `generated_by: "AI"`
- `model: "{model_name}"`
- `timestamp: "{ISO8601}"`

🟡 **[G-SER-AI-003]** Product+
시스템은 **MAY** AI 생성 콘텐츠에 비가시 워터마크를 삽입할 수 있다
```

#### 9.3 개인정보 보호 (G-SER-PII-*) - 외부 데이터 처리 시 필수

```markdown
✅ **[G-SER-PII-001]** MVP
WHEN 외부 문서를 AI에 전달하면, 시스템은 **MUST** PII 경고를 표시해야 한다

🔵 **[G-SER-PII-002]** Core+
시스템은 **SHOULD** 민감 정보 자동 마스킹 옵션을 제공해야 한다
```

---

### 10. 스펙 목록

| 스펙 ID | 제목 | 티어 | 상태 |
|---------|------|------|------|
| cli-cicd | CI/CD 파이프라인 | Core | draft |
| docs-site | 문서 사이트 | Core | draft |
| export-html-ui | HTML 내보내기 UI 개선 | Core | draft |
| export-report | 문서 보고용 내보내기 | Core | draft |
| llm-prompt-repeat | 프롬프트 반복 | Product | draft |
| spec-diff | 스펙 변경사항 시각화 | Core | draft |
| spec-export | 스펙 내보내기 | Core | draft |
| spec-sync | 스펙-코드 동기화 검증 | Core | draft |
| spec-workflow | 스펙 워크플로우 통합 | RFP | draft |
| web-dashboard | GIDO 웹 대시보드 (스펙 웹 뷰어 포함) | Core | draft |

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 |
|------|------|----------|
| 1.0.0 | 2026-01-25 | 초안 작성 |
| 1.1.0 | 2026-01-25 | 헌법 준수 필수 요구사항 섹션 추가 (G-COR-CONST, G-SER-AI, G-SER-PII) |
| 1.2.0 | 2026-01-25 | CLI 검증 명령어 안내 추가 (gido sync --constitution, --fix) |

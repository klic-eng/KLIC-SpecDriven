---
name: gido:help
description: GIDO 통합 명령어 도움말
arguments:
  - name: command
    description: 특정 명령어 상세 도움말 (예: spec, amen)
    required: false
---

# /gido:help - GIDO 도움말

GIDO 스펙 기반 개발 도구의 통합 명령어 도움말입니다.

## 핵심 개념

```
기도 (Prayer) = 스펙/요구사항  →  /gido:spec
아멘 (Amen)   = 코드 구현      →  /gido:amen
기도북        = 스펙 대시보드   →  /gido:progress
```

## 명령어 목록

### 스펙 관련

| 명령어 | 설명 |
|--------|------|
| `/gido:spec` | 스펙 작성 (EARS + RFC 2119) |
| `/gido:validate` | 스펙 검증 |
| `/gido:start` | 새 기능 시작 (대화형) |

### 계획 및 구현

| 명령어 | 설명 |
|--------|------|
| `/gido:plan` | 구현 계획 수립 |
| `/gido:amen` | TDD 기반 구현 |
| `/gido:implement` | 순차적 구현 실행 |
| `/gido:tdd` | TDD 사이클 실행 |

### 검증 및 리뷰

| 명령어 | 설명 |
|--------|------|
| `/gido:verify` | 작업 검증 |
| `/gido:review` | 코드 리뷰 |

### 자동화

| 명령어 | 설명 |
|--------|------|
| `/gido:auto` | 완전 자동 실행 |

### 디버깅 및 수정

| 명령어 | 설명 |
|--------|------|
| `/gido:fix` | 빌드/오류 수정 |
| `/gido:debug` | 디버깅 |

### 한국 AI 기본법 준수 (2026-01-22 시행)

| 명령어 | 설명 |
|--------|------|
| `/gido:compliance` | AI 기본법 준수 검사 |
| `/gido:pii-check` | 개인정보 포함 여부 검사 |
| `/gido:deepfake-check` | 딥페이크 위험도 평가 |
| `/gido:beginner-check` | 초보자용 안전 체크 (5가지 질문) |

#### 초보자용 빠른 체크 🔰

AI 사용 전 5가지 질문으로 안전 여부를 확인하세요:

1. **개인정보가 포함되어 있나요?** → 주민번호, 계좌번호, 비밀번호 = ❌ 절대 NO
2. **다른 사람의 얼굴/목소리를 사용하나요?** → 동의 필수
3. **그 사람의 동의를 받았나요?** → 미동의 시 법적 처벌 가능
4. **AI로 만들었다고 표시할 건가요?** → 표시 권장
5. **회사 업무용인가요?** → 회사 정책 확인 필수

#### 직장인 체크리스트 👔

- ☐ 회사가 허용한 AI 도구만 사용
- ☐ 주민번호, 계좌번호 미입력
- ☐ 고객 정보 미입력
- ☐ 회사 기밀/계약서 미입력
- ☐ AI 결과물 사람이 최종 검토

#### 크리에이터 체크리스트 🎨

- ☐ AI 이미지/영상 라이선스 확인
- ☐ "AI로 생성" 문구 표시
- ☐ 타인 얼굴/목소리 동의 확인
- ☐ 특정 작가/브랜드 스타일 주의
- ☐ 유명인 합성 시 법적 위험 인지

### 기타

| 명령어 | 설명 |
|--------|------|
| `/gido:progress` | 진행 상황 확인 |
| `/gido:brainstorm` | 브레인스토밍 |
| `/gido:help` | 이 도움말 |

## 워크플로우 설정

활성 워크플로우는 `.gido/plugins.toml`에서 설정합니다:

```toml
[meta]
version = "1.0"
primary_workflow = "gsd"  # 다중 활성화 시 우선순위

[workflows]
gsd = true          # 빠른 반복 개발
superpowers = false # 서브에이전트 TDD
moai = false        # 완전 자동화
```

## 위임 로직

GIDO 통합 명령어는 활성화된 워크플로우에 따라 내부적으로 위임됩니다:

- **gsd**: GSD (get-shit-done) 명령어로 위임
- **superpowers**: Superpowers 명령어/스킬로 위임
- **moai**: MoAI-ADK 명령어로 위임
- **기본**: GIDO 기본 TDD 로직 실행

## 기본 워크플로우

```
1. /gido:spec post-editor   # 스펙 작성
2. /gido:validate           # 스펙 검증
3. /gido:plan               # 구현 계획
4. /gido:amen               # TDD 구현
5. /gido:verify             # 검증
6. /gido:review             # 코드 리뷰
```

## 관련 파일

- `CLAUDE.md` - 프로젝트 가이드라인
- `.gido/constitution.toml` - 절대 규칙 (한국 AI 기본법 포함)
- `.gido/constitution.md` - 헌법 마크다운 버전
- `.gido/plugins.toml` - 워크플로우 설정
- `.specs/` - 스펙 문서

### AI 기본법 준수 모듈 (Rust)

- `src/compliance/mod.rs` - 준법성 검사기
- `src/compliance/pii_filter.rs` - 개인정보 필터링
- `src/compliance/deepfake.rs` - 딥페이크 위험 평가
- `src/compliance/beginner.rs` - 초보자용 체크리스트
- `src/compliance/watermark.rs` - AI 콘텐츠 워터마크
- `src/compliance/bias_filter.rs` - 편향성 필터링

## 사용 예시

```bash
# 전체 도움말
/gido:help

# 특정 명령어 상세 도움말
/gido:help spec
/gido:help amen
```

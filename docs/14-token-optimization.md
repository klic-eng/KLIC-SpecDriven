# 14. 토큰 최적화 (Token Optimization)

## 14.1 개요

LLM API 사용 시 토큰 비용을 절감하기 위해 **toon 압축 형식**을 사용합니다.

| 단계 | 형식 | 설명 |
|------|------|------|
| **질문** | JSON → toon | 압축하여 토큰 절약 |
| **답변** | JSON | 기존과 동일 (해석 용이) |

> **토큰 절감 효과**: 약 30~50% 절감 (질문 크기에 따라 다름)

---

## 14.2 toon 형식

### 기본 원리

**toon**은 데이터를 키 축약, 배열화, 공백 제거 방식으로 압축합니다.

### 예시 비교

#### JSON 형식 (기존)

```json
{
  "questions": [{
    "question": "만들고 싶은 프로젝트의 이름은 무엇인가요?",
    "header": "프로젝트명",
    "options": [
      {"label": "헬스메이트", "description": "건강/운동 관련 앱"},
      {"label": "가계부앱", "description": "지출/수입 관리 앱"}
    ],
    "multiSelect": false
  }]
}
```
**≈ 280 토큰**

#### toon 형식 (압축)

```
q=[{Q:"만들고 싶은 프로젝트의 이름은 무엇인가요?",H:"프로젝트명",O:[{L:"헬스메이트",D:"건강/운동 관련 앱"},{L:"가계부앱",D:"지출/수입 관리 앱"}],M:0}]
```
**≈ 150 토큰 (46% 절감)**

---

## 14.3 압축 규칙

### 키 축약

| 원본 키 | 압축 키 | 설명 |
|---------|---------|------|
| `questions` | `q` | 질문 배열 |
| `question` | `Q` | 질문 텍스트 |
| `header` | `H` | 헤더/제목 |
| `options` | `O` | 선택지 배열 |
| `label` | `L` | 라벨 |
| `description` | `D` | 설명 |
| `multiSelect` | `M` | 다중 선택 여부 (0/1) |
| `requirements` | `r` | 요구사항 |
| `design` | `d` | 디자인 |
| `tasks` | `t` | 태스크 |

### 값 축약

| 타입 | 규칙 | 예시 |
|------|------|------|
| **Boolean** | `true`→`1`, `false`→`0` | `M:1` |
| **String** | 불필요한 공백 제거 | `"Q":"text"` |
| **Array** | 대괄호 유지 | `O:[{L:"a"},{L:"b"}]` |
| **Null** | `n` | `value:n` |

### 구조 최적화

```javascript
// Before (JSON)
{
  "questions": [
    {
      "question": "Q1 내용",
      "header": "제목",
      "options": [
        {"label": "A", "description": "설명A"},
        {"label": "B", "description": "설명B"}
      ],
      "multiSelect": false
    }
  ]
}

// After (toon)
q=[{Q:"Q1 내용",H:"제목",O:[{L:"A",D:"설명A"},{L:"B",D:"설명B"}],M:0}]
```

---

## 14.4 구현 아키텍처

### 1. 설치 시 자동 적용

```bash
gido init
```

**설치 과정:**
1. `toon` 라이브러리 자동 다운로드
2. 프로젝트 의존성에 추가
3. 설정 파일 자동 생성

### 2. 질문 압축 흐름

```
사용자 입력
    ↓
AskUserQuestion (JSON)
    ↓
[Toon Compressor]
    ↓
toon 형식 변환
    ↓
LLM API 요청 (압축된 형식)
```

### 3. 답변 처리 흐름

```
LLM API 응답 (JSON)
    ↓
[Parser]
    ↓
객체 변환
    ↓
사용자에게 표시
```

---

## 14.5 파일 구조

```
.gido/
├── token-optimization/
│   ├── toon.js              # toon 라이브러리
│   ├── compressor.js        # JSON → toon 변환기
│   └── parser.js            # toon → JSON 파서
│
└── config/
    └── token-config.toml    # 토큰 최적화 설정
```

### token-config.toml

```toml
[token_optimization]
enabled = true
compression_format = "toon"
min_size_threshold = 1000  # 1000토큰 이상만 압축

[compression_rules]
abbreviate_keys = true
remove_whitespace = true
compress_booleans = true

[reporting]
show_savings = true
log_compression_ratio = true
```

---

## 14.6 사용 예시

### AskUserQuestion 도구 사용

```javascript
// 개발자가 작성하는 코드 (JSON)
{
  "questions": [{
    "question": "백엔드 프레임워크를 선택해주세요.",
    "header": "백엔드",
    "options": [
      {"label": "FastAPI", "description": "Python, 빠른 개발"},
      {"label": "Django", "description": "Python, 풀스택"}
    ],
    "multiSelect": false
  }]
}

// GIDO가 자동 변환하여 LLM에 전송 (toon)
q=[{Q:"백엔드 프레임워크를 선택해주세요.",H:"백엔드",O:[{L:"FastAPI",D:"Python, 빠른 개발"},{L:"Django",D:"Python, 풀스택"}],M:0}]
```

### 스펙 전송

```javascript
// requirements.md → LLM 전송 시

// Before (JSON 전송)
{
  "requirements": [
    {"id": "REQ-001", "text": "WHEN 사용자가 로그인하면 THE SYSTEM SHALL 토큰을 발급해야 한다", "priority": "critical"},
    {"id": "REQ-002", "text": "WHEN 비밀번호가 틀리면 THE SYSTEM SHALL 에러를 표시해야 한다", "priority": "high"}
  ]
}

// After (toon 전송)
r=[{i:"REQ-001",t:"WHEN 사용자가 로그인하면 THE SYSTEM SHALL 토큰을 발급해야 한다",p:"c"},{i:"REQ-002",t:"WHEN 비밀번호가 틀리면 THE SYSTEM SHALL 에러를 표시해야 한다",p:"h"}]
```

---

## 14.7 압축률 예시

| 데이터 유형 | JSON 토큰 | toon 토큰 | 절감률 |
|-----------|-----------|-----------|--------|
| AskUserQuestion (1개) | 280 | 150 | 46% |
| AskUserQuestion (5개) | 1,200 | 650 | 46% |
| 스펙 요구사항 (10개) | 800 | 420 | 47% |
| 전체 기획 질문 (21개) | 5,000 | 2,700 | 46% |

---

## 14.8 CLI 옵션

```bash
# 토큰 최적화 상태 확인
gido token-stats

# 압축 비활성화 (디버깅용)
gido amen user-auth --no-compression

# 압축률 리포트
gido token-report --format html
```

---

## 14.9 주의사항

| 항목 | 설명 |
|------|------|
| **답변은 JSON** | LLM 답변은 JSON으로 받아서 기존 파서 사용 |
| **역호환성** | `--no-compression` 옵션으로 JSON 전송 가능 |
| **디버깅** | 개발 환경에서는 압축 건너뛰기 권장 |
| **크기 임계값** | 작은 데이터(<500토큰)는 압축하지 않음 |

---

## 14.10 구현 체크리스트

- [ ] toon 라이브러리 구현 (compressor, parser)
- [ ] `gido init` 시 자동 설치 로직
- [ ] AskUserQuestion 도구 압축 통합
- [ ] 스펙 전송 압축 로직
- [ ] 토큰 절감률 리포트 기능
- [ ] `--no-compression` 옵션 구현
- [ ] 단위 테스트 (압축/압축해제)
- [ ] 성능 벤치마크

---

[← Bootstrap](./12-bootstrap.md) | [목차](../SKILL-DESIGN.md) | [21개 질문 →](./13-21-questions.md)

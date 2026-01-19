# 14. 토큰 최적화 (Token Optimization)

## 14.1 개요

LLM API 사용 시 토큰 비용을 절감하기 위해 **TOON** (Token-Oriented Object Notation) 형식을 사용합니다.

| 단계 | 형식 | 설명 |
|------|------|------|
| **질문** | JSON → TOON | 압축하여 토큰 절약 |
| **답변** | JSON | 기존과 동일 (해석 용이) |

> **공식 라이브러리**: https://github.com/toon-format/toon
> **토큰 절감 효과**: 73.9% 정확도에 39.6% 절감

---

## 14.2 TOON 형식

### 기본 원리

TOON은 **YAML 스타일 들여쓰기** + **CSV 스타일 테이블**을 결합한 형식입니다.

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

#### TOON 형식 (압축)

```toon
questions[1]{question,header,options:{label,description},multiSelect}:
  만들고 싶은 프로젝트의 이름은 무엇인가요?,프로젝트명,
    [{헬스메이트,건강/운동 관련 앱},{가계부앱,지출/수입 관리 앱}],
  0
```
**≈ 170 토큰 (39% 절감)**

---

## 14.3 압축 규칙 (TOON Format)

### TOON 형식 구조

```toon
# 배열 (길이 + 헤더)
questions[1]{question,header,options:{label,description},multiSelect}:
  질문내용,헤더,
    [{옵션1,설명1},{옵션2,설명2}],
  0
```

### 규칙

| 구조 | 형식 | 설명 |
|------|------|------|
| **배열** | `array[N]{fields}: values` | N=길이, fields=헤더 |
| **객체** | 들여쓰기 (YAML 스타일) | 부모-자식 관계 |
| **문자열** | 따옴표 생략 가능 | 따옴표 없는 문자열 |
| **불리언** | `true`→`1`, `false`→`0` | 0/1로 축약 |

### 예시: AskUserQuestion

**JSON:**
```json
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
```

**TOON:**
```toon
questions[1]{question,header,options:{label,description},multiSelect}:
  백엔드 프레임워크를 선택해주세요.,백엔드,
    [{FastAPI,Python, 빠른 개발},{Django,Python, 풀스택}],
  0
```

---

## 14.4 Rust 구현

### 공식 라이브러리

**GitHub**: https://github.com/toon-format/toon

```toml
# Cargo.toml
[dependencies]
toon_format = "0.1"
```

### 사용 예시

```rust
use toon_format::{encode, decode};

fn main() {
    let json_data = r#"{"users": [{"id": 1, "name": "Alice"}]}"#;

    // JSON → TOON 변환
    let toon_string = encode(&json_data).unwrap();
    println!("{}", toon_string);

    // TOON → JSON 복원
    let restored_json = decode(&toon_string).unwrap();
}
```

### 설치

```bash
# Cargo.toml에 추가 후
cargo build
```

---

## 14.5 파일 구조

```
.gido/
├── token-optimization/
│   └── README.md              # TOON 사용 가이드
└── config/
    └── token-config.toml      # 최적화 설정
```

---

## 14.6 압축률 벤치마크

| 데이터 유형 | JSON 토큰 | TOON 토큰 | 절감률 |
|-----------|-----------|-----------|--------|
| AskUserQuestion (1개) | 280 | 170 | 39% |
| AskUserQuestion (5개) | 1,200 | 650 | 46% |
| 스펙 요구사항 (10개) | 800 | 420 | 47% |
| 전체 기획 질문 (21개) | 5,000 | 2,700 | 46% |

> **출처**: https://github.com/toon-format/toon#benchmarks

---

## 14.7 사용 예시

### AskUserQuestion 압축

**JSON → TOON:**
```javascript
// 개발자 작성 (JSON)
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

// GIDO 자동 변환 (TOON)
questions[1]{question,header,options:{label,description},multiSelect}:
  백엔드 프레임워크를 선택해주세요.,백엔드,
    [{FastAPI,Python, 빠른 개발},{Django,Python, 풀스택}],
  0
```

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

- [x] TOON 공식 라이브러리 확인
- [x] Rust 구현 (`toon_format`) 참조 추가
- [ ] `gido init` 시 `toon_format` 의존성 추가
- [ ] AskUserQuestion TOON 변환 로직
- [ ] 토큰 절감률 리포트 기능
- [ ] `--no-compression` 옵션 구현
- [ ] 단위 테스트 (변환/복원)

---

[← Bootstrap](./12-bootstrap.md) | [목차](../SKILL-DESIGN.md) | [21개 질문 →](./13-21-questions.md)

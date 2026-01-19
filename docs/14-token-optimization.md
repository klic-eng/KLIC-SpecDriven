# 14. 토큰 최적화 (Token Optimization)

## 14.1 개요

LLM API 사용 시 토큰 비용을 절감하기 위해 **TOON** (Token-Oriented Object Notation) 형식을 사용합니다.

| 단계 | 형식 | 설명 |
|------|------|------|
| **질문** | JSON → TOON | 압축하여 토큰 절약 |
| **답변** | JSON | 기존과 동일 (해석 용이) |

> **라이브러리**: [jimmystridh/toon-rs](https://github.com/jimmystridh/toon-rs) v2.1.0
> **TOON 스펙**: v3.0 (zero-copy parsing, streaming serialization)

---

## 14.2 TOON 형식

### 기본 원리

TOON은 **YAML 스타일 들여쓰기** + **CSV 스타일 테이블**을 결합한 형식입니다.

### 예시 비교

#### JSON 형식 (기존)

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

#### TOON 형식 (압축)

```toon
questions[1]:
  - question: 백엔드 프레임워크를 선택해주세요.
    header: 백엔드
    options[2]{label,description}:
      FastAPI,"Python, 빠른 개발"
      Django,"Python, 풀스택"
    multiSelect: false
```

---

## 14.3 Rust 구현

### 라이브러리

**GitHub**: https://github.com/jimmystridh/toon-rs
**Crates.io**: https://crates.io/crates/toon-rs
**버전**: v2.1.0
**스펙**: TOON v3.0

```toml
# Cargo.toml
[dependencies]
toon-rs = "2.1"
serde_json = "1"
```

### 사용 예시

```rust
use toon_rs::{encode_to_string, decode_from_str, Options};
use serde_json::json;

fn main() {
    let data = json!({
        "questions": [{
            "question": "백엔드 프레임워크를 선택해주세요.",
            "header": "백엔드",
            "options": [
                {"label": "FastAPI", "description": "Python"},
                {"label": "Django", "description": "Python 풀스택"}
            ],
            "multiSelect": false
        }]
    });

    let options = Options::default();

    // JSON → TOON 변환
    let toon_string = encode_to_string(&data, &options).unwrap();
    println!("{}", toon_string);

    // TOON → JSON 복원
    let restored: serde_json::Value = decode_from_str(&toon_string, &options).unwrap();
}
```

### 설치

```bash
cargo add toon-rs serde_json
```

---

## 14.4 파일 구조

```
.gido/
├── token-optimization/
│   └── README.md              # TOON 사용 가이드
└── config/
    └── token-config.toml      # 최적화 설정
```

---

## 14.5 압축률 벤치마크 (실제 테스트)

| 데이터 유형 | JSON chars | TOON chars | 절감률 |
|-----------|-----------|-----------|--------|
| AskUserQuestion (1개) | 243 | 227 | 6.6% |
| AskUserQuestion (5개) | 1,374 | 1,232 | 10.3% |
| AskUserQuestion (21개) | 4,952 | 4,129 | **16.6%** |

> **테스트 환경**: toon-rs v2.1.0, Rust 1.92.0
> **Round-trip**: ✅ 모든 테스트 통과

---

## 14.6 사용 예시

### AskUserQuestion 압축 (5개 질문)

**JSON → TOON:**
```javascript
// JSON (1,374 chars)
{
  "questions": [
    {
      "question": "백엔드 프레임워크를 선택해주세요.",
      "header": "백엔드",
      "options": [
        {"label": "FastAPI", "description": "Python, 빠른 개발"},
        {"label": "Django", "description": "Python, 풀스택"}
      ],
      "multiSelect": false
    },
    {
      "question": "프론트엔드 프레임워크를 선택해주세요.",
      "header": "프론트엔드",
      "options": [
        {"label": "React", "description": "Facebook, 컴포넌트 기반"},
        {"label": "Vue", "description": "Evan You, 진입 장벽이 낮음"},
        {"label": "Svelte", "description": "컴파일러, 가볍고 빠름"}
      ],
      "multiSelect": false
    }
    // ... 3개 더
  ]
}

// TOON (1,232 chars) - 10.3% 절감
questions[5]:
  - question: 백엔드 프레임워크를 선택해주세요.
    header: 백엔드
    options[2]{label,description}:
      FastAPI,"Python, 빠른 개발"
      Django,"Python, 풀스택"
    multiSelect: false
  - question: 프론트엔드 프레임워크를 선택해주세요.
    header: 프론트엔드
    options[3]{label,description}:
      React,"Facebook, 컴포넌트 기반"
      Vue,"Evan You, 진입 장벽이 낮음"
      Svelte,"컴파일러, 가볍고 빠름"
    multiSelect: false
  // ... 3개 더
```

---

## 14.7 CLI 옵션

```bash
# 토큰 최적화 상태 확인
gido token-stats

# 압축 비활성화 (디버깅용)
gido amen user-auth --no-compression

# 압축률 리포트
gido token-report --format html
```

---

## 14.8 주의사항

| 항목 | 설명 |
|------|------|
| **답변은 JSON** | LLM 답변은 JSON으로 받아서 기존 파서 사용 |
| **역호환성** | `--no-compression` 옵션으로 JSON 전송 가능 |
| **디버깅** | 개발 환경에서는 압축 건너뛰기 권장 |
| **크기 임계값** | 작은 데이터(<500토큰)는 압축하지 않음 |

---

## 14.9 구현 체크리스트

- [x] TOON 라이브러리 선정 (jimmystridh/toon-rs v2.1.0)
- [x] Rust 구현 테스트 완료
- [x] Round-trip 테스트 통과
- [x] 벤치마크 데이터 확보 (1/5/21개 질문)
- [ ] `gido init` 시 `toon-rs` 의존성 추가
- [ ] AskUserQuestion TOON 변환 로직
- [ ] 토큰 절감률 리포트 기능
- [ ] `--no-compression` 옵션 구현
- [ ] 단위 테스트 (변환/복원)

---

[← Bootstrap](./12-bootstrap.md) | [목차](../SKILL-DESIGN.md) | [21개 질문 →](./13-21-questions.md)

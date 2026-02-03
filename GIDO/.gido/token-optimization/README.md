# TOON Token Optimization

## 개요

**TOON** (Token-Oriented Object Notation)은 JSON 대신 토큰을 절약하기 위한 형식입니다.

- **라이브러리**: [jimmystridh/toon-rs](https://github.com/jimmystridh/toon-rs)
- **버전**: v2.1.0
- **TOON 스펙**: v3.0 (zero-copy parsing, streaming serialization)
- **실제 절감률**: 6.6% ~ 16.6% (데이터 크기에 따라)

## TOON 형식

### 기본 구조

```toon
# 객체 (YAML 스타일 들여쓰기)
context:
  task: Our favorite hikes together
  location: Boulder

# 배열 (CSV 스타일 테이블)
friends[3]: ana,luis,sam

# 객체 배열 (테이블 + 헤더)
hikes[3]{id,name,distanceKm,elevationGain}:
  1,Blue Lake Trail,7.5,320
  2,Ridge Overlook,9.2,540
  3,Wildflower Loop,5.1,180
```

### AskUserQuestion TOON 예시

**JSON (기존):**
```json
{
  "questions": [{
    "question": "백엔드 프레임워크를 선택해주세요.",
    "header": "백엔드",
    "options": [
      {"label": "FastAPI", "description": "Python"},
      {"label": "Django", "description": "Python 풀스택"}
    ],
    "multiSelect": false
  }]
}
```

**TOON (압축):**
```toon
questions[1]:
  - question: 백엔드 프레임워크를 선택해주세요.
    header: 백엔드
    options[2]{label,description}:
      FastAPI,Python
      Django,"Python 풀스택"
    multiSelect: false
```

## Rust 사용법

```toml
# Cargo.toml
[dependencies]
toon-rs = "2.1"
serde_json = "1"
```

```rust
use toon_rs::{encode_to_string, decode_from_str, Options};
use serde_json::json;

fn main() {
    let data = json!({
        "users": [
            {"id": 1, "name": "Alice"},
            {"id": 2, "name": "Bob"}
        ]
    });

    let options = Options::default();

    // JSON → TOON
    let toon_string = encode_to_string(&data, &options).unwrap();
    println!("{}", toon_string);

    // TOON → JSON
    let restored: serde_json::Value = decode_from_str(&toon_string, &options).unwrap();
}
```

## 설치

```bash
cargo add toon-rs serde_json
```

## 벤치마크 (실제 테스트)

| 데이터 유형 | JSON chars | TOON chars | 절감률 |
|-----------|-----------|-----------|--------|
| 1개 항목 | 243 | 227 | 6.6% |
| 5개 항목 | 1,374 | 1,232 | 10.3% |
| 대규모 (20+) | 4,952 | 4,129 | **16.6%** |

> **테스트 환경**: toon-rs v2.1.0, Rust 1.92.0
> **Round-trip**: ✅ 모든 테스트 통과

## 참고

- **GitHub**: https://github.com/jimmystridh/toon-rs
- **Crates.io**: https://crates.io/crates/toon-rs
- **TOON Spec**: https://github.com/toon-format/spec

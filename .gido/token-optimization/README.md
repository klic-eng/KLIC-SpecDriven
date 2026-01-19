# TOON Token Optimization

## 개요

**TOON** (Token-Oriented Object Notation)은 JSON 대신 토큰을 절약하기 위한 형식입니다.

- **공식 라이브러리**: https://github.com/toon-format/toon
- **Rust 구현**: `toon_format` (공식)
- **정확도**: 73.9% (JSON 69.7%)
- **토큰 절감**: 39.6%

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
questions[1]{question,header,options:{label,description},multiSelect}:
  백엔드 프레임워크를 선택해주세요.,백엔드,
    [{FastAPI,Python},{Django,Python 풀스택}],
  0
```

## Rust 사용법

```toml
# Cargo.toml
[dependencies]
toon_format = "0.1"
```

```rust
use toon_format::{encode, decode};

fn main() {
    let data = serde_json::json!({
        "users": [
            {"id": 1, "name": "Alice"},
            {"id": 2, "name": "Bob"}
        ]
    });

    // JSON → TOON
    let toon_string = encode(&data).unwrap();
    println!("{}", toon_string);

    // TOON → JSON
    let restored = decode(&toon_string).unwrap();
}
```

## 설치

```bash
# Rust 공식 패키지
cargo add toon_format
```

## 참고

- **Spec**: https://github.com/toon-format/toon
- **Benchmarks**: https://github.com/toon-format/toon#benchmarks
- **VS Code 확장**: `vishalraut.vscode-toon`

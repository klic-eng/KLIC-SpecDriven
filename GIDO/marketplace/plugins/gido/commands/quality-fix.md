---
name: gido:quality-fix
description: 품질 문제 자동 수정
arguments:
  - name: path
    description: 수정할 파일 또는 디렉토리 (기본: .)
    required: false
  - name: --dry-run
    description: 시뮬레이션 (실제 수정 없이 미리보기)
    required: false
---

# /gido:quality-fix - 품질 문제 자동 수정

코드 품질 위반 사항을 자동으로 수정합니다.

## 자동 수정 가능 항목

| 항목 | 동작 | 안전성 |
|------|------|--------|
| console.log/debug/info | 라인 제거 | 안전 |
| println! (디버그용) | 라인 제거 | 안전 |
| TODO/FIXME 주석 | 라인 제거 | 안전 |

## 수동 수정 필요 항목 (자동 수정 불가)

| 항목 | 이유 | 가이드 |
|------|------|--------|
| 하드코딩된 시크릿 | 환경변수명 결정 필요 | `std::env::var("KEY_NAME")` |
| SQL 인젝션 | 쿼리 구조 변경 필요 | 파라미터화된 쿼리 |
| 깊은 중첩 | 리팩토링 판단 필요 | Early return 패턴 |
| 긴 함수 | 분리 기준 판단 필요 | Extract Method |

## 실행 단계

### 1단계: 드라이런 (미리보기)

```bash
gido quality fix {path} --dry-run
```

수정 가능한 항목과 수동 수정 필요 항목을 분류하여 보여줍니다.

### 2단계: 자동 수정 실행

```bash
gido quality fix {path}
```

안전한 항목만 자동 수정합니다.

### 3단계: 수동 수정 항목 처리

자동 수정 불가 항목에 대해 AI가 구체적인 수정 코드를 제안합니다.

### 4단계: 검증

```bash
gido quality check {path}    # 위반 사항 재검사
cargo test                    # 테스트 통과 확인
```

## 출력 형식

```markdown
## 자동 수정 결과

### 수정 완료
- src/utils.rs: 3건 (console.log 2, TODO 1)
- src/api.rs: 1건 (console.log 1)

### 수동 수정 필요
- src/auth.rs:15 - 하드코딩된 시크릿
  제안: `let secret = std::env::var("AUTH_SECRET").expect("AUTH_SECRET 환경변수 필요");`

### 요약
- 자동 수정: 4건
- 수동 수정 필요: 1건
- 수정된 파일: 2개
```

## 사용 예시

```bash
# 미리보기 (권장: 먼저 실행)
/gido:quality-fix --dry-run

# 자동 수정 실행
/gido:quality-fix

# 특정 디렉토리만
/gido:quality-fix src/commands/

# CLI로 직접 실행
gido quality fix . --dry-run
gido quality fix .
```

## 안전 원칙

- 드라이런을 먼저 실행하여 변경 사항 확인
- 보안 관련 항목(시크릿)은 자동 수정하지 않음
- 수정 후 반드시 테스트 실행
- Git 커밋 전 diff 확인 권장

## 다음 단계

1. `/gido:quality-check` - 재검사로 잔여 위반 확인
2. `/gido:review` - 코드 리뷰
3. 커밋 및 PR 생성

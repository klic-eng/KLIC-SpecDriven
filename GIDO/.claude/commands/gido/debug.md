---
name: gido:debug
description: 체계적인 디버깅 수행
arguments:
  - name: file
    description: 디버깅할 파일 (예: src/content/parser.ts)
    required: false
  - name: --error
    description: 특정 에러 메시지
    required: false
  - name: --trace
    description: 스택 트레이스 분석
    required: false
---

# /gido:debug - 체계적 디버깅

5단계 체계적 디버깅을 수행합니다.

## 디버깅 프로세스

```
1. 재현 (Reproduce) → 버그 재현 조건 확인
       ↓
2. 분석 (Analyze) → 에러 메시지/스택 추적
       ↓
3. 가설 (Hypothesize) → 가능한 원인 나열
       ↓
4. 검증 (Verify) → 각 가설 테스트
       ↓
5. 수정 (Fix) → 최소 변경 적용
```

## 실행 단계

### 1단계: 재현

```markdown
**현상**: 로그인 시 500 에러 발생
**재현 조건**: email + 특수문자 포함 비밀번호
```

### 2단계: 분석

```markdown
**에러 메시지**: TypeError: Cannot read property 'hash' of undefined
**스택 트레이스**:
- src/content/parser.ts:42 - parseMarkdown()
- src/content/parser.ts:28 - processContent()
```

### 3단계: 가설

```markdown
1. [높음] 특수문자 이스케이프 미처리
2. [중간] DB 조회 실패
3. [낮음] 비밀번호 해싱 오류
```

### 4단계: 검증

```markdown
✅ 가설 1 확정: @ 문자가 이스케이프 없이 처리됨
❌ 가설 2 제외: DB 연결 정상
```

### 5단계: 수정

```diff
- const email = req.body.email;
+ const email = sanitizeEmail(req.body.email);
```

## 출력 형식

```markdown
## 디버깅 결과

### 버그 요약
- **현상**: 특수문자 포함 비밀번호로 로그인 실패
- **원인**: 이메일 입력값 미검증
- **심각도**: HIGH

### 수정 내용
- 파일: src/content/parser.ts:42
- 변경: sanitizeHtml() 함수 적용

### 검증
✅ 버그 재현 불가 (수정됨)
✅ 테스트 통과: 24/24
```

## 사용 예시

```bash
# 자동 디버깅
/gido:debug

# 특정 파일 디버깅
/gido:debug src/content/parser.ts

# 에러 메시지로 디버깅
/gido:debug --error "TypeError"

# 스택 트레이스 분석
/gido:debug --trace
```

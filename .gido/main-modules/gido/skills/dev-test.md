---
name: dev-test
description: 테스트 작성 및 실행
trigger: 테스트 작성, 테스트 실행, 커버리지, 단위 테스트 요청 시
---

# dev-test

테스트를 작성하거나 실행합니다.

> **Note**: 이 스킬은 Claude가 컨텍스트에 따라 자동으로 선택합니다.
> 명시적 실행은 `/gido:tdd` 명령어를 사용하세요.

## 트리거 조건

### 직접 요청
- "테스트 작성해줘"
- "테스트 실행해줘"
- "커버리지 확인해줘"
- "유닛 테스트 만들어줘"

### 자연어 표현
- "테스트 돌려봐"
- "테스트 코드 짜줘"
- "이거 테스트해봐"
- "검증 코드 추가"

### 질문 형태
- "테스트 통과해?"
- "커버리지 몇 퍼야?"
- "테스트 케이스 뭐 추가해?"
- "어디가 테스트 안 됐어?"

### 컨텍스트 기반 (코드 작성 후)
- "테스트"
- "검증"
- "확인해봐"
- "돌려봐"

## 테스트 작성 워크플로우

1. 대상 파일을 분석합니다
2. 함수/클래스의 시그니처를 파악합니다
3. 경계값과 에지 케이스를 식별합니다
4. 테스트 케이스를 작성합니다
5. 테스트를 실행하여 검증합니다

## 테스트 구조

```typescript
import { describe, it, expect } from 'vitest';
import { targetFunction } from './target';

describe('targetFunction', () => {
  it('정상 입력에 대해 올바른 결과 반환', () => {
    const result = targetFunction(validInput);
    expect(result).toBe(expectedOutput);
  });

  it('잘못된 입력에 대해 에러 반환', () => {
    expect(() => targetFunction(invalidInput)).toThrow();
  });
});
```

## 실행 옵션

```bash
# 패키지 매니저 우선순위: bun > pnpm > yarn > npm

# 전체 테스트
bun test          # 또는 pnpm / yarn / npm

# 특정 패턴
bun test --grep "auth"

# 커버리지
bun test --coverage
```

> **Note**: 프로젝트의 패키지 매니저를 자동 감지합니다 (bun.lockb → pnpm-lock.yaml → yarn.lock → package-lock.json)

## 참고사항

- `tdd-guide` 에이전트를 활용합니다
- TDD 방식으로 테스트를 먼저 작성합니다
- Constitution 규칙: TEST_001 (테스트 먼저)
- 80% 이상 커버리지 목표

## 관련 명령어

- `/gido:tdd` - TDD 사이클 관리
- `/gido:verify` - 최종 검증

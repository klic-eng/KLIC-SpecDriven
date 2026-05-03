---
name: code:debug
description: 6단계 체계적 디버그
cli_command: gido code debug [file] [options]
claude_only: true
category: debug
arguments:
  - name: file
    description: 디버그할 파일 (선택, 자동 감지)
    required: false
    type: string
  - name: --error
    description: 특정 에러 메시지
    required: false
    type: string
  - name: --trace
    description: 스택 트레이스 분석
    required: false
    type: boolean
examples:
  - command: gido debug
    description: 자동 감지로 디버그
  - command: gido debug src/auth.rs
    description: 특정 파일 디버그
  - command: gido debug --error "TypeError"
    description: 특정 에러 디버그
related:
  - gido:fix
  - gido:code:review
  - gido:validate
workflows:
    - name: "Debug Workflow"
    steps:
      - gido:debug
      - Identify root cause
      - Apply minimal fix
      - gido:validate
      - Test
---

# /gido:debug - 6단계 체계적 디버그

## Overview

6단계 체계적 디버그 프로세스. 재현루프 구축을 핵심 기술로 삼는다.

**핵심 원칙**: 재현루프가 있으면 버그를 찾는다. 없으면 코드를 아무리 봐도 소용없다.

## Steps

### Phase 0: 변경추적 — 필수

에러를 유발한 변경을 먼저 추적. `.gido/artifacts/`에서 관련 아티팩트(아키텍처, 스키마 등)도 함께 확인:

```bash
git log --oneline -10
git diff HEAD~1
git log --all -- <file>
```

### Phase 1: 재현루프 구축 — 핵심 기술

여기에 불균형적으로 시간을 투자한다. 빠르고 결정적인 pass/fail 신호가 있으면 버그를 반드시 찾는다.

10가지 재현루프 (우선순위 순):
1. **실패 테스트** — 가장 가까운 분기점에서의 단위/통합/e2e 테스트
2. **HTTP 스크립트** — curl로 개발 서버에 직접 요청
3. **CLI 호출** — fixture 입력으로 실행 후 정상 스냅샷과 diff
4. **헤드리스 브라우저** — Playwright/Puppeteer로 UI 구동
5. **트레이스 리플레이** — 실제 네트워크 요청/이벤트 로그를 저장 후 격리 재생
6. **임시 하네스** — 최소 서브셋으로 버그 코드 경로만 실행
7. **퍼지 루프** — 1000개 무작위 입력으로 실패 모드 탐색
8. **이등분 하네스** — 두 상태 간 자동 부팅/체크로 `git bisect run` 가능
9. **차분 루프** — 구버전 vs 신버전 동일 입력, 출력 diff
10. **수동 스크립트** — 마지막 수단. 인간 클릭을 구조화된 루프로 격인

**루프 자체를 개선**:
- 더 빠르게: 캐시, 관련 없는 초기화 건너뛰기
- 더 날카롭게: 구체적 증상에 assert, "안 죽음"이 아니라 정확한 실패 조건
- 더 결정적으로: 시간 고정, RNG 시드, 파일시스템 격리

**비결정적 버그**: 100회 병렬 반복, 스레드 추가, 타이밍 윈도우 좁히기. 50% 플레이크는 디버그 가능, 1%는 아니다.

**재현루프를 만들 수 없으면**: 명시적으로 멈추고 사용자에게 요청. 가설 수립 없이 진행하지 않는다.

### Phase 2: 재현확인

루프를 실행하여 버그가 나타나는지 확인:
- [ ] 사용자가 설명한 것과 **동일한** 실패 모드인지 확인 (다른 버그 잡았으면 안 됨)
- [ ] 여러 번 실행해도 재현되는지 (또는 비결정적이면 충분히 높은 재현율)
- [ ] 정확한 증상 캡처 (에러 메시지, 잘못된 출력, 느린 타이밍)

### Phase 3: 가설수립

**3-5개의 순위 매겨진 가설**을 먼저 생성 (단일 가설은 최초 아이디어에 고착됨).

각 가설은 **반증 가능**해야:
> 형식: "X가 원인이라면, Y를 변경하면 버그가 사라질 것이다 / Z를 변경하면 악화될 것이다"

반증 조건을 말할 수 없으면 가설이 아니라 느낌이다. 버리거나 날카롭게 다듬어라.

**사용자에게 가설 목록을 먼저 보여라.** 도메인 지식으로 즉시 순위가 바뀔 수 있다.

### Phase 4: 계측

각 탐침은 Phase 3의 특정 예측에 대응. **한 번에 하나의 변수만 변경.**

디버그 로그에 **고유 태그** 부여: `[DBG-a4f2]`. 나중에 `grep` 한 번으로 정리 가능.

### Phase 5: 수정 + 회귀테스트

회귀테스트는 **올바른 분기점**이 있을 때만 작성.

올바른 분기점 = 실제 버그 패턴을 호출 지점에서 재현할 수 있는 곳.
분기점이 너무 얕으면(단일 호출자, 체인 재현 불가) 회귀테스트가 거짓 자신감을 준다.

**적합한 분기점이 없으면 그 자체가 발견이다.** 구조개선 권장으로 기록.

### Phase 6: 정리 + 사후분석

완료 선언 전 필수:
- [ ] 원래 재현루프로 버그가 더 이상 재현되지 않는지 확인
- [ ] 회귀테스트 통과 (또는 분기점 부재 기록)
- [ ] `[DBG-...]` 계측 코드 전부 제거
- [ ] 임시 프로토타입 삭제
- [ ] commit/PR 메시지에 확정된 가설 기록

**사후 질문: 이 버그를 예방하려면 구조를 어떻게 바꿔야 했나?**
구조개선이 필요하면 `code:review`에 구체적 내용을 위임한다. 수정 전이 아니라 수정 후에 — 지금이 정보가 더 많다.

> 📎 [상세 참고](references/code-debug-reference.md)
> 📎 [트러블슈팅](references/troubleshooting.md)
> 📎 [종료 코드](references/exit-codes.md)

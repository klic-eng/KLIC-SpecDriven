---
name: gido:hooks:remove
description: 등록된 훅을 삭제할 때 사용
cli_command: gido hooks remove <id>
category: hooks
arguments:
  - name: id
    description: 훅 식별자
    required: true
    type: string
options:
  - name: --force
    description: 확인 없이 삭제
    required: false
    type: boolean
  - name: --backup
    description: 삭제 전 백업 생성
    required: false
    type: boolean
examples:
  - command: gido hooks remove fmt-rust-01
    description: 확인 절차와 함께 훅 삭제
  - command: gido hooks remove fmt-rust-01 --force
    description: 확인 없이 훅 삭제
related:
  - gido:hooks:list
  - gido:hooks:register
  - gido:hooks:run
workflows:
  - name: "훅 삭제 워크플로우"
    steps:
      - gido hooks list
      - 삭제할 훅 식별
      - gido hooks run (최종 테스트)
      - gido hooks remove
---

# /gido:hooks:remove - 훅 삭제

## 개요

시스템에서 등록된 이벤트 훅을 삭제합니다. 훅 구성을 삭제하고 실행을 중지합니다.

**핵심 원칙**: 깔끔한 삭제. 더 이상 필요 없거나 제대로 작동하지 않는 훅을 삭제하세요.

## 사용 시점

**다음 경우에 사용:**
- 사용하지 않는 훅 삭제
- 손상된 훅 교체
- 테스트 훅 정리
- 자동화 재구성

**다음 경우에는 사용하지 마세요:**
- 훅 일시 비활성화 (대신 비활성화)
- 훅 목록 (대신 `/gido:hooks:list` 사용)
- 훅 테스트 (대신 `/gido:hooks:run` 사용)

## CLI 명령어

```bash
gido hooks remove <id> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `id` | string | 예 | 훅 식별자 |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--force` | flag | 확인 없이 삭제 | false |
| `--backup` | flag | 삭제 전 백업 생성 | true |
| `--purge` | flag | 백업 파일도 삭제 | false |

## 사용 예시

### 훅 삭제 (확인 절차 포함)

```bash
gido hooks remove fmt-rust-01
```

**출력:**
```markdown
⚠️  훅 삭제 중: fmt-rust-01

### 훅 상세 정보
  ID: fmt-rust-01
  이름: Rust 코드 포맷팅
  이벤트: PostToolUse
  생성일: 2026-02-09 10:00:00Z
  트리거 횟수: 42회
  마지막 트리거: 2026-02-09 16:45

### 통계
  총 실행: 42회
  성공률: 100%
  평균 소요시간: 0.3초

### 동작
  파일: .gido/muse/hooks/fmt-rust-01.json
  백업: .gido/muse/hooks/fmt-rust-01.json.backup

### 삭제 확인? [y/N]: y

✅ 훅이 성공적으로 삭제됨

### 삭제된 항목:
  ID: fmt-rust-01
  파일: .gido/muse/hooks/fmt-rust-01.json
  백업: .gido/muse/hooks/fmt-rust-01.json.backup

### 복원 방법:
  mv .gido/muse/hooks/fmt-rust-01.json.backup \
     .gido/muse/hooks/fmt-rust-01.json
```

### 강제 삭제 (확인 없음)

```bash
gido hooks remove fmt-rust-01 --force
```

**출력:**
```markdown
✅ 훅 강제 삭제 중: fmt-rust-01

### 훅 상세 정보
  ID: fmt-rust-01
  이름: Rust 코드 포맷팅
  이벤트: PostToolUse

### 백업 생성
  → .gido/muse/hooks/fmt-rust-01.json.backup

### 훅 삭제
  ✅ 삭제됨: .gido/muse/hooks/fmt-rust-01.json
  ✅ 시스템에서 등록 해제됨

### 삭제 완료
  더 이상 훅이 트리거되지 않음
  복구를 위해 백업 저장됨
```

### 백업 없이 삭제

```bash
gido hooks remove fmt-rust-01 --no-backup
```

**출력:**
```markdown
⚠️  백업 없이 훅 삭제 중: fmt-rust-01

### 경고: 백업이 생성되지 않음
  이 작업은 되돌릴 수 없습니다

### 훅 상세 정보
  ID: fmt-rust-01
  이름: Rust 코드 포맷팅

### 훅 삭제
  ✅ 삭제됨: .gido/muse/hooks/fmt-rust-01.json
  ✅ 시스템에서 등록 해제됨

### 삭제 완료
  백업 생성되지 않음
  파일 영구 삭제됨
```

### 삭제 및 백업 제거

```bash
gido hooks remove fmt-rust-01 --purge
```

**출력:**
```markdown
✅ 훅 및 백업 제거 중: fmt-rust-01

### 모든 파일 찾기
  훅: .gido/muse/hooks/fmt-rust-01.json
  백업: .gido/muse/hooks/fmt-rust-01.json.backup

### 파일 삭제
  ✅ 삭제됨: .gido/muse/hooks/fmt-rust-01.json
  ✅ 삭제됨: .gido/muse/hooks/fmt-rust-01.json.backup

### 제거 완료
  훅의 모든 흔적이 제거됨
  복구 불가
```

### 여러 훅 삭제

```bash
gido hooks remove fmt-rust-01 ts-check validate-spec --force
```

**출력:**
```markdown
✅ 여러 훅 삭제 중...

### 처리 중: fmt-rust-01
  ✅ 삭제됨: .gido/muse/hooks/fmt-rust-01.json
  ✅ 백업 생성됨

### 처리 중: ts-check
  ✅ 삭제됨: .gido/muse/hooks/ts-check.json
  ✅ 백업 생성됨

### 처리 중: validate-spec
  ✅ 삭제됨: .gido/muse/hooks/validate-spec.json
  ✅ 백업 생성됨

### 요약
  삭제됨: 3개 훅
  실패: 0개
  백업: .gido/muse/hooks/*.backup
```

## 삭제 안전성

### 확인 프롬프트

기본 동작은 확인이 필요합니다:

```
삭제 확인? [y/N]:
```

옵션:
- `y` - 예, 훅 삭제
- `N` - 아니오, 삭제 취소 (기본값)
- `Ctrl+C` - 작업 취소

### 백업 동작

기본적으로 백업이 생성됩니다:

```
.gido/muse/hooks/
├── fmt-rust-01.json         # 삭제됨
├── fmt-rust-01.json.backup  # 백업 보존
├── ts-check.json            # 활성
└── validate-spec.json       # 활성
```

`--no-backup`으로 백업을 비활성화합니다.

## 관련 명령어

| 명령어 | 용도 |
|---------|---------|
| `/gido:hooks:list` | 등록된 훅 목록 |
| `/gido:hooks:register` | 새 훅 등록 |
| `/gido:hooks:run` | 훅 실행 테스트 |

## 팁

- **먼저 목록 확인**: 훅 ID를 보려면 `gido hooks list` 사용
- **삭제 테스트**: 삭제 전 훅 비활성화 시도
- **백업 유지**: 기본 백업으로 복구 가능
- **신중한 강제 삭제**: 확실할 때만 `--force` 사용

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "훅을 찾을 수 없음" | `gido hooks list`로 훅 ID 확인 |
| "권한 거부됨" | 파일 권한 확인 |
| "백업 실패" | 디스크 공간 확인 |
| "훅 사용 중" | 훅이 실행 중일 수 있음, 대기 후 재시도 |

## 종료 코드

| 코드 | 의미 | 작업 |
|------|---------|--------|
| 0 | 훅 삭제됨 | `gido hooks list`로 확인 |
| 1 | 훅을 찾을 수 없음 | ID 확인 |
| 2 | 삭제 취소됨 | 사용자가 확인 거부 |
| 3 | 권한 거부됨 | 권한 확인 |
| 4 | 백업 실패 | 디스크 공간 확인 |

## 복원

### 백업에서 복원

```bash
# 단일 훅 복원
mv .gido/muse/hooks/fmt-rust-01.json.backup \
   .gido/muse/hooks/fmt-rust-01.json

# 복원 검증
gido hooks list
```

### 백업 목록

```bash
# 모든 훅 백업 찾기
ls -la .gido/muse/hooks/*.backup

# 백업 개수 세기
ls .gido/muse/hooks/*.backup | wc -l
```

### 오래된 백업 정리

```bash
# 7일 이상 된 백업 삭제
find .gido/muse/hooks/ -name "*.backup" -mtime +7 -delete

# 모든 백업 삭제
rm .gido/muse/hooks/*.backup
```

## 훅 삭제 워크플로우

### 삭제 전

```bash
# 1. 대상 식별을 위해 훅 목록
gido hooks list

# 2. 훅 상세 정보 검토
gido hooks list --verbose

# 3. 훅 테스트 (최종 검증)
gido hooks run <id> --dry-run

# 4. 확실하다면 훅 삭제
gido hooks remove <id>
```

### 삭제 후

```bash
# 1. 삭제 검증
gido hooks list

# 2. 백업 확인
ls .gido/muse/hooks/*.backup

# 3. 시스템이 여전히 작동하는지 테스트
# (일반 작업 수행)

# 4. 문제가 있다면 백업에서 복원
```

## 대량 삭제

### 이벤트용 모든 훅 삭제

```bash
# 모든 PostToolUse 훅 삭제
gido hooks list --event PostToolUse --format json | \
  jq -r '.hooks[].id' | \
  xargs -I {} gido hooks remove {} --force
```

### 비활성화된 훅 삭제

```bash
# 비활성화된 훅 찾아서 삭제
gido hooks list --format json | \
  jq -r '.hooks[] | select(.enabled == false) | .id' | \
  xargs -I {} gido hooks remove {} --force
```

### 실패한 훅 삭제

```bash
# 높은 실패율의 훅 삭제
gido hooks list --format json | \
  jq -r '.hooks[] | select(.stats.success_rate < 50) | .id' | \
  xargs -I {} gido hooks remove {} --backup
```

## 안전 체크리스트

훅 삭제 전:

- [ ] 올바른 훅 ID 확인
- [ ] 훅 상세 정보 검토
- [ ] 백업 생성됨 확인
- [ ] 훅이 중요하지 않음 확인
- [ ] 없이도 시스템 작동 테스트
- [ ] 필요시 복원 방법 알음

## 삭제 vs 비활성화

| 작업 | 효과 | 복구 |
|-----------|--------|----------|
| 삭제 | 훅 구성 삭제 | 백업에서 복원 |
| 비활성화 | 훅 유지, 실행 방지 | 플래그로 재활성화 |

일시적 변경에는 비활성화가 더 안전합니다:
```bash
# 훅 JSON 편집
{
  "enabled": false  # false로 설정
}
```

## 일반적인 삭제 시나리오

### 훅 교체

```bash
# 1. 오래된 훅 삭제
gido hooks remove fmt-rust-old

# 2. 새 훅 등록
gido hooks register --file fmt-rust-new.json

# 3. 새 훅 테스트
gido hooks run fmt-rust-new
```

### 테스트 훅 정리

```bash
# 테스트 훅 찾기 위해 훅 목록
gido hooks list | grep test

# 모든 테스트 훅 삭제
gido hooks remove test-hook-01 test-hook-02 --force
```

### 손상된 훅 삭제

```bash
# 먼저 훅 테스트
gido hooks run broken-hook

# 실패시 삭제
gido hooks remove broken-hook --backup

# 수정 후 재등록
# (JSON 파일 편집)
gido hooks register --file fixed-hook.json
```

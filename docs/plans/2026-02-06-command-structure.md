# GIDO 명령어 구조 재정리 계획

## 현재 상태

`main.rs`에 **30개가 넘는** 서브커맨드가 존재합니다. 일관성 없고 기능이 중복됩니다.

### 현재 명령어 목록

| 명령어 | 설명 | 문제점 |
|-------|------|--------|
| `spec` | 스펙 관리 | `validate`, `status`와 중복 |
| `amen` | 스펙→코드 생성 | 용어가 직관적이지 않음 |
| `compliance` | AI 기본법 검사 | -
| `quality` | 품질 관리 | -
| `validate` | 스펙 검증 | `spec validate`와 중복 |
| `gap` | 갭 분석 | -
| `autofix` | 자동 수정 | -
| `reverse` | 코드→스펙 | -
| `impact` | 영향 분석 | -
| `watch` | 파일 감시 | -
| `ci` | CI/CD | -
| `lsp` | LSP | -
| `skill` | 스킬 라우터 | -
| `domain` | 도메인 관리 | -
| `change` | 변경 제안 | -
| `plan` | 구현 계획 | -
| `progress` | 진행 상황 | `status`와 중복 |
| `dev` | 개발 도구 | -
| `fix` | 문제 해결 | -
| `idea` | 아이디어 | -
| `phase` | 9단계 파이프라인 | -
| `chobo` | 초보자용 PDCA | -
| `sync` | 동기화 | -
| `diff` | 변경 시각화 | -
| `search` | 검색 | -
| `list` | 목록 | `spec list`와 중복 |
| `export` | 내보내기 | -
| `template` | 템플릿 | -
| `flow` | 병렬 에이전트 | -
| `mapping` | 매핑 | -
| `web` | 웹 대시보드 | -
| `hook` | 훅 | -
| `status` | 프로젝트 상태 | -
| `start` | 워크플로우 시작 | |

## 제안: 명령어 카테고리화 (수정)

### 0. 초보자용 PDCA (`chobo`) - 독립 유지

```bash
gido chobo new <name>        # 새 프로젝트 (5단계 PDCA)
gido chobo next <name>       # 다음 단계 안내
gido chobo guide            # 워크플로우 가이드
gido chobo status <name>     # 상태 확인
gido chobo list             # 프로젝트 목록
gido chobo convert <name>   # 정식 스펙으로 승격
gido chobo archive <name>    # 완료 후 보관
```

### 1. 스펙 관련 (`spec`)

```bash
gido spec new <name>          # 새 스펙 생성
gido spec validate [name]     # 스펙 검증
gido spec status [name]       # 스펙 상태
gido spec list                # 스펙 목록
gido spec export <format>     # 내보내기
```

### 2. 코드 관련 (`code` 또는 `amen` 유지)

**옵션 A: `code`로 변경**
```bash
gido code generate <spec>     # 스펙→코드 생성 (amen → generate)
gido code analyze <path>      # 코드 분석 (reverse → analyze)
gido code review [target]     # 코드 리뷰 (dev review → review)
gido code fix [path]          # 자동 수정 (fix auto → fix)
gido code quality <path>       # 품질 검사
```

**옵션 B: `amen` 유지**
```bash
gido amen generate <spec>     # 스펙→코드 생성
gido amen analyze <path>      # 코드 분석
gido amen review [target]     # 코드 리뷰
gido amen fix [path]          # 자동 수정
gido amen quality <path>      # 품질 검사
```

### 3. 검사/검증 관련 (`check`)

```bash
gido check compliance [file]  # AI 기본법 준수
gido check quality [path]     # 품질 검사
gido check security [path]    # 보안 검사
gido check spec [name]        # 스펙 검증
gido check all                # 전체 검사
```

### 4. 분석 관련 (`analyze`)

```bash
gido analyze gap [spec]       # 갭 분석
gido analyze impact <spec>    # 영향 분석
gido analyze sync [spec]      # 동기화 분석
gido analyze diff [spec]      # 변경 분석
gido analyze mapping          # 매핑 분석
gido analyze reverse          # 코드→스펙 분석
```

### 4.5. Reverse (코드→스펙, 완성된 도구 유지)

```bash
gido reverse scan             # 스캔
gido reverse extract          # 추출
gido reverse create           # 생성
```

### 5. 워크플로우 관련 (`workflow` 또는 `flow`)

```bash
gido flow plan <spec>         # 계획 수립
gido flow execute <spec>      # 실행 (flow 통합)
gido flow status              # 상태 확인
gido flow agents              # 에이전트 목록
```

### 6. 프로젝트 관련 (`project`)

```bash
gido project init             # 초기화 (init → project init)
gido project status           # 상태 확인 (status → project status)
gido project domain           # 도메인 관리
gido project change           # 변경 제안
```

### 7. 도구 관련 (`tools`)

```bash
gido tools web                # 웹 대시보드
gido tools lsp                # LSP
gido tools ci                 # CI/CD
gido tools hook               # 훅
gido tools skill              # 스킬
```

### 8. 유틸리티 (`util` 또는 하위 명령어)

```bash
gido search <keyword>         # 검색
gido list specs               # 목록
gido export <format>          # 내보내기
gido watch <path>             # 감시
```

## 명령어 매핑 표

| 현재 | 제안 | 변경 사유 |
|------|------|----------|
| `spec` | `spec` | 유지 |
| `amen` | `code generate` | 직관적인 용어 |
| `compliance` | `check compliance` | check 카테고리로 |
| `quality` | `check quality` | check 카테고리로 |
| `validate` | `check spec` | check 카테고리로 |
| `gap` | `analyze gap` | analyze 카테고리로 |
| `autofix` | `code fix` | code 카테고리로 |
| `reverse` | `reverse` + `analyze reverse` | **유지** + analyze 추가 |
| `impact` | `analyze impact` | analyze 카테고리로 |
| `watch` | `util watch` | 유틸리티로 |
| `ci` | `tools ci` | tools 카테고리로 |
| `lsp` | `tools lsp` | tools 카테고리로 |
| `skill` | `tools skill` | tools 카테고리로 |
| `domain` | `project domain` | project 카테고리로 |
| `change` | `project change` | project 카테고리로 |
| `plan` | `workflow plan` | workflow 카테고리로 |
| `progress` | `workflow status` | workflow 카테고리로 |
| `dev` | `code review` | code 카테고리로 |
| `fix` | `code fix` | code 카테고리로 |
| `idea` | `util idea` | 유틸리티로 |
| `phase` | `workflow phase` | workflow 카테고리로 |
| `chobo` | `chobo` | **유지** (초보자용 독립) |
| `sync` | `analyze sync` | analyze 카테고리로 |
| `diff` | `analyze diff` | analyze 카테고리로 |
| `search` | `util search` | 유틸리티로 |
| `list` | `util list` | 유틸리티로 |
| `export` | `util export` | 유틸리티로 |
| `template` | `tools template` | tools 카테고리로 |
| `flow` | `workflow` | 메인 카테고리로 |
| `mapping` | `analyze mapping` | analyze 카테고리로 |
| `web` | `tools web` | tools 카테고리로 |
| `hook` | `tools hook` | tools 카테고리로 |
| `status` | `project status` | project 카테고리로 |
| `start` | `workflow start` | workflow 카테고리로 |
| `init` | `project init` | project 카테고리로 |
| `browser` | `tools browser` | tools 카테고리로 |
| `tool` | `tools` | 메인 카테고리로 |
| `update` | `tools update` | tools 카테고리로 |
| `changelog` | `util changelog` | 유틸리티로 |
| `deps` | `tools deps` | tools 카테고리로 |

## 최종 제안 구조 (수정)

```bash
gido                          # 웹 대시보드 (기본)

# 0. 초보자용 PDCA (Chobo) - 비개발자/PM/기획자용
gido chobo new <name>        # 새 프로젝트 (5단계 PDCA)
gido chobo next <name>       # 다음 단계 안내
gido chobo guide            # 워크플로우 가이드
gido chobo status <name>     # 상태 확인
gido chobo convert <name>   # 정식 스펙으로 승격

# 1. 스펙 관리
gido spec new <name>
gido spec validate [name]
gido spec status [name]
gido spec list
gido spec export <format>

# 2. 코드 관리
gido code generate <spec>     # (amen → code generate)
gido code analyze <path>      # (reverse → code analyze)
gido code review [target]
gido code fix [path]
gido code quality <path>

# 3. 검사/검증
gido check compliance [file]
gido check quality [path]
gido check security [path]
gido check spec [name]
gido check all

# 4. 분석
gido analyze gap [spec]
gido analyze impact <spec>
gido analyze sync [spec]
gido analyze diff [spec]
gido analyze mapping
gido analyze reverse          # 코드→스펙 분석

# 4.5. Reverse (코드→스펙, 완성된 도구)
gido reverse scan
gido reverse extract
gido reverse create

# 5. 워크플로우
gido workflow start
gido workflow plan <spec>
gido workflow execute <spec>
gido workflow status
gido workflow phase <n>

# 6. 프로젝트
gido project init <name>
gido project status
gido project domain ...
gido project change ...

# 7. 초보자용 PDCA (Chobo)
gido chobo new <name>        # 새 프로젝트
gido chobo next <name>       # 다음 단계 안내
gido chobo guide            # 워크플로우 가이드
gido chobo status <name>     # 상태 확인
gido chobo convert <name>   # 정식 스펙으로 승격

# 8. 도구
gido tools web
gido tools lsp
gido tools ci
gido tools hook
gido tools skill

# 9. 유틸리티
gido search <keyword>
gido list specs|all
gido export <format>
gido watch <path>
```

## 단축형 (Alias)

```bash
# 자주 사용하는 명령어 단축
gido s new         # gido spec new
gido s val          # gido spec validate
gido c gen          # gido code generate
gido c rev          # gido code review
gido chk all        # gido check all
gido wf exec        # gido workflow execute
```

## 질문

1. **`amen`을 `code generate`로 변경할까요?** 아니면 `amen`을 유지할까요?
2. **`check` 카테고리를 만들까요?** 아니면 `compliance`, `quality`를 독립적으로 유지할까요?
3. **`workflow` 카테고리를 만들까요?** 아니면 `plan`, `flow`, `progress`를 독립적으로 유지할까요?
4. **단축형(별칭)을 지원할까요?** (예: `gido s val` = `gido spec validate`)

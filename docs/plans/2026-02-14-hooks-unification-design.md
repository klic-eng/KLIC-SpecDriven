# Hooks 통합 디자인

**날짜**: 2026-02-14
**상태**: approved
**범위**: Git hooks, GIDO hooks, MUSE hooks를 `.gido/hooks/` 단일 위치로 통합

---

## 문제 정의

GIDO에서 hooks를 추가하면서 Git hook, GIDO hook, Claude hook이 혼재:

1. **디렉토리 산재** — hooks 관련 파일이 6곳 이상 분산
2. **CLI 혼동** — `gido hook` (라이프사이클)과 `gido hooks` (등록/관리)가 공존
3. **설정 중복** — `hooks.json`이 `.gido/hooks/`와 `.gido/plugins/gido/hooks/` 양쪽에 존재
4. **개념 혼재** — Git hook, GIDO event hook, Claude Code hook, React hook이 같은 이름

## 현재 상태 (혼돈 지도)

| # | 이름 | 위치 | 역할 |
|---|------|------|------|
| 1 | Git hooks | `.git/hooks/pre-commit`, `pre-push` | 커밋/푸시 전 품질 게이트 |
| 2 | GIDO .githook | `.gido/plugins/gido/.githook/pre-commit` | commands→skills 자동 동기화 |
| 3 | GIDO hooks CLI | `gido hooks list/register/run/remove` (hooks.rs) | Claude Code 호환 훅 관리 |
| 4 | GIDO hook CLI | `gido hook session-start/post-write/...` (hook.rs) | 세션 라이프사이클 훅 |
| 5 | GIDO hooks 엔진 | `GIDO/src/hooks/` (types, registry, runner) | Rust 훅 런타임 |
| 6 | Plugin hooks config | `.gido/plugins/gido/hooks/hooks.json` | 빈 Claude Code 훅 설정 |
| 7 | 프로젝트 hooks config | `.gido/hooks/hooks.json` | 빈 프로젝트 레벨 훅 설정 |
| 8 | MUSE hooks | `.gido/muse/hooks/` | 빈 디렉토리 (예약) |
| 9 | MUSE generated hooks | `GIDO/.gido/muse/generated/hooks/` | 자동 생성된 훅 |
| 10 | React hooks | `GIDO/web/src/hooks/` | React 커스텀 훅 (다른 개념) |

## 접근 방식

**완전 통합** — `.gido/hooks/`를 단일 관리 위치로 지정

## 상세 설계

### 1. 통합 디렉토리 구조

```
.gido/hooks/                         ← 단일 관리 위치
├── config.json                      ← 통합 설정 (기존 hooks.json 대체)
├── git/                             ← Git hook 스크립트 원본
│   ├── pre-commit.sh
│   └── pre-push.sh
├── events/                          ← GIDO 이벤트 훅 설정
│   ├── session-start.json
│   ├── post-write.json
│   ├── pre-tool.json
│   └── stop.json
├── muse/                            ← MUSE 자동 생성 훅
│   └── (auto-generated .json)
├── scripts/                         ← 공통 실행 스크립트
│   └── build-skills.sh              ← .githook/pre-commit에서 이동
└── logs/                            ← 실행 로그
```

Git hook 연결:
```
.git/hooks/pre-commit  → ../../.gido/hooks/git/pre-commit.sh  (symlink)
.git/hooks/pre-push    → ../../.gido/hooks/git/pre-push.sh    (symlink)
```

### 2. 삭제/이동 매핑

| 현재 위치 | 조치 | 이동 후 |
|-----------|------|---------|
| `.gido/plugins/gido/.githook/pre-commit` | 이동 | `.gido/hooks/scripts/build-skills.sh` |
| `.gido/plugins/gido/.githook/` | 삭제 | 디렉토리 제거 |
| `.gido/plugins/gido/hooks/hooks.json` | 삭제 | `.gido/hooks/config.json`에 통합 |
| `.gido/plugins/gido/hooks/postinstall.sh` | 유지 | 플러그인 설치용 |
| `.gido/hooks/hooks.json` | 대체 | `.gido/hooks/config.json` |
| `.gido/muse/hooks/` | 삭제 | `.gido/hooks/muse/` |
| `GIDO/.gido/muse/generated/hooks/` | 이동 | `.gido/hooks/muse/` |
| `.git/hooks/pre-commit` | symlink 교체 | → `.gido/hooks/git/pre-commit.sh` |
| `.git/hooks/pre-push` | symlink 교체 | → `.gido/hooks/git/pre-push.sh` |
| `.git/hooks/pre-commit-gido-sync` | 삭제 | build-skills.sh가 pre-commit에서 직접 호출 |

### 3. CLI 통합

`gido hook` (단수, hook.rs) → `gido hooks` (복수, hooks.rs)로 병합

| 현재 | 통합 후 |
|------|---------|
| `gido hooks list` | `gido hooks list` (유지) |
| `gido hooks register` | `gido hooks register` (유지) |
| `gido hooks run <id>` | `gido hooks run <id>` (유지) |
| `gido hooks remove <id>` | `gido hooks remove <id>` (유지) |
| `gido hook session-start` | `gido hooks trigger session-start` |
| `gido hook post-write` | `gido hooks trigger post-write` |
| `gido hook pre-tool` | `gido hooks trigger pre-tool` |
| `gido hook stop` | `gido hooks trigger stop` |

**새 서브커맨드**: `gido hooks trigger <event>` — 이벤트 발생 → 매칭 훅 자동 실행

### 4. Rust 코드 변경

| 파일 | 변경 |
|------|------|
| `GIDO/src/commands/hook.rs` | 삭제 (hooks.rs에 병합) |
| `GIDO/src/commands/hooks.rs` | `HooksAction::Trigger` 추가, hook.rs 로직 흡수 |
| `GIDO/src/cli.rs` | `Hook` 서브커맨드 제거, `Hooks`에 `Trigger` 추가 |
| `GIDO/src/gido_paths.rs` | 유지 (이미 `.gido/hooks/` 기준) |
| `GIDO/src/hooks/` | 유지 (런타임 엔진 변경 없음) |

### 5. 비변경 사항

- `GIDO/src/hooks/` (Rust 훅 엔진) — 그대로 유지
- `GIDO/web/src/hooks/` (React 훅) — 완전히 다른 개념, 변경 없음
- `gido_paths.rs`의 `hooks_dir()` 등 — 이미 `.gido/hooks/` 기준
- `.gido/plugins/gido/hooks/postinstall.sh` — 플러그인 설치용 유지
- Marketplace 스킬 (`hooks:list.md` 등) — CLI 호환이므로 유지

### 6. config.json 스키마

```json
{
  "$schema": "https://gido.dev/schemas/hooks-config.json",
  "version": "1.0.0",
  "hooks": {
    "git": {
      "pre-commit": { "script": "git/pre-commit.sh", "enabled": true },
      "pre-push": { "script": "git/pre-push.sh", "enabled": true }
    },
    "events": [
      {
        "id": "session-start-default",
        "event": "SessionStart",
        "script": "events/session-start.json",
        "enabled": true
      }
    ],
    "muse": {
      "auto_generate": true,
      "directory": "muse/"
    }
  }
}
```

## 성공 기준

1. `.gido/hooks/` 하나만 보면 모든 훅 파악 가능
2. `gido hooks list`로 git/event/muse 훅 전체 조회
3. `gido hook` (단수) CLI 제거, `gido hooks trigger` 로 대체
4. `.githook/` 디렉토리 제거
5. 중복 `hooks.json` 제거 (config.json 하나로 통합)

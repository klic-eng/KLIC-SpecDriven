# `copula` namespace (CLI 전용)

**역할**: 지식 그래프 검색·분석

**커맨드 수**: 9

> ⚠️ 수동 관리 — copula는 Claude Code 슬래시 커맨드가 없는 **CLI 전용** namespace입니다. (`gido copula <action>` 형식)
> 소스: `GIDO/src/commands/copula/`

지식 축적 엔진 — specs · decisions · rules · code · patterns · experiments · bugs · metrics · concepts를 통합 그래프로 관리합니다.

| 커맨드 | 설명 |
|--------|------|
| `gido copula search <query>` | 지식 검색 (`--type` 필터, `-n` 한도) |
| `gido copula health` | 그래프 건강 점수 (orphan, missing connections) |
| `gido copula stats` | 노드/엣지 통계 |
| `gido copula index` | 인덱싱 실행 (소스에서 그래프 재구축) |
| `gido copula gaps` | 갭 분석 (orphan 노드, 누락 연결) |
| `gido copula analysis` | 그래프 분석 (god 노드, 의외 연결, lint) |
| `gido copula export` | 그래프 내보내기 (Obsidian/JSON/HTML) |
| `gido copula diff` | 스냅샷 간 변경 사항 |
| `gido copula explain <node>` | 노드 및 관련 지식 설명 |

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

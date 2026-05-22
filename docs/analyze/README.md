# `/gido:analyze` namespace

**역할**: 갭·영향·매핑·리뷰 분석

**커맨드 수**: 8

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/analyze/*.md` frontmatter.
> 편집은 소스 파일에서 하고 `./GIDO/scripts/gen-namespace-docs.sh`를 다시 실행하세요.

| 커맨드 | CLI 형식 | 설명 |
|--------|----------|------|
| `/gido:analyze:diff` | `gido analyze diff <spec>` | 스펙 변경사항 Git diff 비교 |
| `/gido:analyze:gap` | `gido analyze gap [spec]` | 스펙 대비 구현 누락 갭 분석 |
| `/gido:analyze:impact` | `gido analyze impact <target>` | 스펙 변경 시 코드 영향 범위 분석 |
| `/gido:analyze:learn` | `gido analyze learn <path\|url>` | 코드베이스를 인터랙티브 HTML 강좌로 변환 |
| `/gido:analyze:mapping` | `gido analyze mapping [options]` | 스펙↔코드 매핑 현황 조회 |
| `/gido:analyze:reverse` | `gido analyze reverse <action> [target]` | 기존 코드에서 스펙 역추출 |
| `/gido:analyze:review` | `gido analyze review [period] [options]` | 주간 회고(retrospective) — 커밋 히스토리, 스펙 진행률, Sponte 실험 결과 종합 분석. 코드 리뷰가 아님 (코드 리뷰는 gido:code:review) |
| `/gido:analyze:sync` | `gido analyze sync [spec]` | 스펙과 코드 간 동기화 상태 확인 |

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

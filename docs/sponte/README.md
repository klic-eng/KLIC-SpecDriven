# `/gido:sponte` namespace

**역할**: 가설→실험→판정 자율 루프

**커맨드 수**: 7

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/sponte/*.md` frontmatter.
> 편집은 소스 파일에서 하고 `./GIDO/scripts/gen-namespace-docs.sh`를 다시 실행하세요.

| 커맨드 | CLI 형식 | 설명 |
|--------|----------|------|
| `/gido:sponte:query` | `gido sponte query --track <spec\|code> <--failures\|--confirmed\|--hypotheses>` | memory.md 세분화 쿼리 — failures, confirmed facts, hypotheses 상태별 조회 |
| `/gido:sponte:report` | `gido sponte report [--track <spec\|code>]` | Sponte 실험 히스토리 보고서 생성 |
| `/gido:sponte:resume` | `gido sponte resume --track <spec\|code>` | Sponte 세션 이어받기 - session.md + memory.md에서 상태를 복원하여 실험 사이클 재개 |
| `/gido:sponte:run` | `gido sponte run --track <spec\|code> [--rounds N] [--strategy] [--parallel N]` | Sponte 실험 사이클 시작 - Ratio->Corpus->Veritas 루프를 자율 실행 |
| `/gido:sponte:setup` | `gido sponte setup --track <spec\|code> [--preset <name>]` | Sponte 자율 실험 루프 셋업 - 인터뷰 기반으로 .gido/sponte/ 디렉토리 구조를 생성 |
| `/gido:sponte:status` | `gido sponte status` | Sponte 양 트랙 현재 상태 요약 |
| `/gido:sponte:strategy` | `gido sponte strategy --track <spec\|code>` | Sponte 전략 사이클 수동 실행 - Contra(의심) -> Radix(재설계) 1회 |

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

# `/gido:code` namespace

**역할**: TDD·디버깅·리뷰·출하

**커맨드 수**: 8

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/code/*.md` frontmatter.
> 편집은 소스 파일에서 하고 `./GIDO/scripts/gen-namespace-docs.sh`를 다시 실행하세요.

| 커맨드 | CLI 형식 | 설명 |
|--------|----------|------|
| `/gido:code:analyze` | `gido code analyze <path> [options]` | 코드 구조·의존성·복잡도 분석 |
| `/gido:code:create` | `gido code create <spec>` | 스펙 기반 TDD 코드 생성 |
| `/gido:code:debug` | `gido code debug [file] [options]` | 체계적 디버깅 |
| `/gido:code:fix` | `gido code fix [path] [options]` | 품질 이슈 LLM 자동 수정 |
| `/gido:code:review` | `gido code review [path]` | 스펙 준수 기반 코드 리뷰 |
| `/gido:code:ship` | `gido code ship [options]` | 코드 출하 파이프라인 (검증→게이트→테스트→버전→PR) |
| `/gido:code:tdd` | `gido code tdd [feature]` | TDD enforcer — RED→GREEN→REFACTOR 단계별 게이트 강제 실행 |
| `/gido:code:trailer` | `gido code trailer [options]` | 커밋 메타데이터 Git 트레일러 생성 (K-EVIDENCE) |

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

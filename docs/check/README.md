# `/gido:check` namespace

**역할**: 품질·보안·규제·합리화 검사

**커맨드 수**: 6

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/check/*.md` frontmatter.
> 편집은 소스 파일에서 하고 `./GIDO/scripts/gen-namespace-docs.sh`를 다시 실행하세요.

| 커맨드 | CLI 형식 | 설명 |
|--------|----------|------|
| `/gido:check:compliance` | `gido check compliance <action> [path]` | AI 기본법(K-LAW) 준수 검사 |
| `/gido:check:gate` | `gido check gate [options]` | CI/CD 품질 게이트 통과 여부 검사 |
| `/gido:check:quality` | `gido check quality [path]` | 코드 품질 분석 — 복잡도, 중복, 린트 |
| `/gido:check:red-flags` | `gido check red-flags` | 합리화 패턴 감지 및 차단 |
| `/gido:check:security` | `gido check security <path>` | OWASP Top 10 기반 보안 취약점 검사 |
| `/gido:check:spec` | `gido check spec [name]` | EARS + RFC 2119 스펙 문법 검증 |

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

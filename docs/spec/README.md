# `/gido:spec` namespace

**역할**: 스펙 CRUD·검증·인터뷰

**커맨드 수**: 9

> ⚠️ Auto-generated from `GIDO/marketplace/plugins/gido/commands/spec/*.md` frontmatter.
> 편집은 소스 파일에서 하고 `./GIDO/scripts/gen-namespace-docs.sh`를 다시 실행하세요.

| 커맨드 | CLI 형식 | 설명 |
|--------|----------|------|
| `/gido:spec:edit` | `gido spec edit <name>` | 스펙 편집 (문서 수정) |
| `/gido:spec:export` | `gido spec export [name]` | 스펙 내보내기 |
| `/gido:spec:interview` | `gido spec interview [options]` | YC 스타일 제품 질문 → EARS 요구사항 스펙 생성 인터뷰 |
| `/gido:spec:list` | `gido spec list` | 스펙 목록 조회 |
| `/gido:spec:new` | `gido spec new <name>` | 새 스펙 생성 (EARS + RFC 2119) |
| `/gido:spec:parse` | `gido spec parse [name]` | 스펙 파싱 (마크다운 → JSON) |
| `/gido:spec:status` | `gido spec status <name>` | 스펙 상태 확인 |
| `/gido:spec:sync` | `gido spec sync [options]` | 출하 후 스펙/문서 동기화 — 코드 변경을 스펙에 반영하고 문서 업데이트 |
| `/gido:spec:validate` | `gido spec validate [name]` | 스펙 검증 (EARS + RFC 2119) |

---

**상위 인덱스**: [docs/COMMANDS.md](../COMMANDS.md) · **워크플로우**: [README.md](../../README.md)

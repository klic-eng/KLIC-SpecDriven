## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Directory already exists" | `git worktree prune` 후 재시도 |
| "Branch already exists" | `--branch` 옵션으로 다른 이름 지정 |
| "Tests failing" | 기준 테스트 실패 - 수정 필요 |
| ".gido not found" | 심볼릭 링크 재생성 |
| "Cannot remove worktree" | 브랜치 확인 후 `git worktree remove --force` |


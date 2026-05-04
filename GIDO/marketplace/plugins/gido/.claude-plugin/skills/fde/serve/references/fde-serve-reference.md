## 고정 포트 배정

| 대상 | 포트 |
|------|------|
| 단일 세트 / Variant A | **9010** |
| Variant B | **9020** |
| Variant C | **9030** |

포트는 고정이며 `--port` 옵션 없음.

---

## 사전 조건

- 대상 경로에 `index.html`이 존재해야 함
- python3, npx, 또는 php 중 하나가 설치되어 있어야 함

## 종료

```bash
# 단일 서버 종료
kill $(lsof -ti:9010)

# 전체 종료 (--all)
kill $(lsof -ti:9010) $(lsof -ti:9020) $(lsof -ti:9030) 2>/dev/null
```

## 서버 없이 직접 열기 (fallback)

```bash
# WSL
cmd.exe /c start "" "$(wslpath -w $PROTO_DIR/index.html)"

# macOS
open $PROTO_DIR/index.html

# Linux
xdg-open $PROTO_DIR/index.html
```


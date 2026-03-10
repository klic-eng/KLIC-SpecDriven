---
name: gido:fde:serve
description: FDE 프로토타입 로컬 프리뷰 서버 - 브라우저에서 바로 확인
category: fde
arguments:
  - name: name
    description: 프로토타입 이름 (예: hospital-reservation)
    required: false
    type: string
options:
  - name: --variant
    description: "특정 Variant 프리뷰 (A, B, C). Multi-Set 프로토타입용"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 동시에 서빙 (각각 고정 포트)"
    required: false
    type: boolean
examples:
  - command: /gido:fde:serve hospital-reservation
    description: Serve single-set prototype on port 9010
  - command: /gido:fde:serve hospital-reservation --variant A
    description: Serve Variant A on port 9010
  - command: /gido:fde:serve hospital-reservation --all
    description: Serve all variants simultaneously (A=9010, B=9020, C=9030)
related:
  - gido:fde:list
  - gido:fde:generate
  - gido:fde:export
workflows:
  - name: "FDE Preview Workflow"
    steps:
      - gido:fde:list
      - gido:fde:serve
      - Review in browser
---

# /gido:fde:serve - FDE 프로토타입 프리뷰

생성된 프로토타입을 로컬 서버로 띄워 브라우저에서 즉시 확인합니다.

---

## 고정 포트 배정

| 대상 | 포트 |
|------|------|
| 단일 세트 / Variant A | **9010** |
| Variant B | **9020** |
| Variant C | **9030** |

포트는 고정이며 `--port` 옵션 없음.

---

## 실행 흐름

```
사용자: /gido:fde:serve [name] [--variant A|B|C] [--all]

1. 프로토타입 경로 + 포트 결정

   | 옵션 | 경로 | 포트 |
   |------|------|------|
   | (없음) | .gido/prototypes/<name>/ | 9010 |
   | --variant A | .gido/prototypes/<name>/variant-a/ | 9010 |
   | --variant B | .gido/prototypes/<name>/variant-b/ | 9020 |
   | --variant C | .gido/prototypes/<name>/variant-c/ | 9030 |
   | --all | variant-a/, variant-b/, variant-c/ | 9010, 9020, 9030 동시 |

2. index.html 존재 확인

3. name 미지정 시 → 프로토타입 목록 표시 후 선택 요청

4. 서버 실행 (우선순위)
   ├─ 1순위: python3 -m http.server <port>
   ├─ 2순위: npx serve -p <port>
   └─ 3순위: php -S localhost:<port>

5. 브라우저 자동 오픈
   ├─ WSL: cmd.exe /c start http://localhost:<port>
   ├─ macOS: open http://localhost:<port>
   └─ Linux: xdg-open http://localhost:<port>
```

## 사전 조건

- 대상 경로에 `index.html`이 존재해야 함
- python3, npx, 또는 php 중 하나가 설치되어 있어야 함

## 실행 방법

### 경로 + 포트 결정

```bash
NAME="<name>"
VARIANT="<variant>"  # A, B, C 또는 빈 문자열

case "$VARIANT" in
  A|a) PROTO_DIR=".gido/prototypes/${NAME}/variant-a"; PORT=9010 ;;
  B|b) PROTO_DIR=".gido/prototypes/${NAME}/variant-b"; PORT=9020 ;;
  C|c) PROTO_DIR=".gido/prototypes/${NAME}/variant-c"; PORT=9030 ;;
  *)   PROTO_DIR=".gido/prototypes/${NAME}";            PORT=9010 ;;
esac
```

### 단일 서버 실행

```bash
if command -v python3 &>/dev/null; then
  cd "$PROTO_DIR" && python3 -m http.server "$PORT" &
elif command -v npx &>/dev/null; then
  npx serve "$PROTO_DIR" -p "$PORT" &
elif command -v php &>/dev/null; then
  cd "$PROTO_DIR" && php -S "localhost:$PORT" &
else
  echo "서버를 찾을 수 없습니다. python3, npx, 또는 php를 설치하세요."
fi
```

### --all 모드 (3개 동시 서빙)

```bash
NAME="<name>"
BASE=".gido/prototypes/${NAME}"

for entry in "variant-a 9010" "variant-b 9020" "variant-c 9030"; do
  DIR=$(echo $entry | cut -d' ' -f1)
  PORT=$(echo $entry | cut -d' ' -f2)
  if [ -d "${BASE}/${DIR}" ]; then
    cd "${BASE}/${DIR}" && python3 -m http.server "$PORT" &
    cd - > /dev/null
  fi
done

echo "Variant A: http://localhost:9010"
echo "Variant B: http://localhost:9020"
echo "Variant C: http://localhost:9030"
```

### 브라우저 오픈

```bash
URL="http://localhost:$PORT"

if grep -qi microsoft /proc/version 2>/dev/null; then
  cmd.exe /c start "$URL" 2>/dev/null
elif [ "$(uname)" = "Darwin" ]; then
  open "$URL"
else
  xdg-open "$URL" 2>/dev/null || echo "브라우저를 열 수 없습니다: $URL"
fi
```

## 종료

```bash
# 단일 서버 종료
kill $(lsof -ti:9010)

# 전체 종료 (--all)
kill $(lsof -ti:9010) $(lsof -ti:9020) $(lsof -ti:9030) 2>/dev/null
```

## 사용 예시

```
사용자: /gido:fde:serve hospital-reservation
  → localhost:9010 에서 프리뷰 시작 (단일 세트)

사용자: /gido:fde:serve hospital-reservation --variant B
  → localhost:9020 에서 Variant B 프리뷰

사용자: /gido:fde:serve hospital-reservation --all
  → Variant A: localhost:9010
  → Variant B: localhost:9020
  → Variant C: localhost:9030
  → 브라우저 3개 탭 자동 오픈

사용자: /gido:fde:serve
  → 프로토타입 목록 표시 → 선택 → 서버 시작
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

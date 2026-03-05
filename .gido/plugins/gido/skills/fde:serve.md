---
name: gido:fde:serve
description: FDE 프로토타입 로컬 프리뷰 서버 - 브라우저에서 바로 확인
arguments:
  - name: name
    description: 프로토타입 이름 (예: hospital-reservation)
    required: false
  - name: --port
    description: "포트 번호 (기본: 3333)"
    required: false
---

# /gido:fde:serve - FDE 프로토타입 프리뷰

생성된 프로토타입을 로컬 서버로 띄워 브라우저에서 즉시 확인합니다.

---

## 실행 흐름

```
사용자: /gido:fde:serve [name]

1. 프로토타입 존재 확인
   └─ .gido/prototypes/<name>/ 디렉토리 확인
   └─ index.html 파일 존재 확인

2. name 미지정 시 → 프로토타입 목록 표시 후 선택 요청

3. 서버 실행 (우선순위)
   ├─ 1순위: python3 -m http.server <port>
   ├─ 2순위: npx serve -p <port>
   └─ 3순위: php -S localhost:<port>

4. 브라우저 자동 오픈
   ├─ WSL: cmd.exe /c start http://localhost:<port>
   ├─ macOS: open http://localhost:<port>
   └─ Linux: xdg-open http://localhost:<port>
```

## 사전 조건

- `.gido/prototypes/<name>/index.html`이 존재해야 함
- python3, npx, 또는 php 중 하나가 설치되어 있어야 함

## 실행 방법

### name 지정

```bash
# Bash 도구로 실행
cd .gido/prototypes/<name> && python3 -m http.server 3333 &
```

### name 미지정 시

프로토타입 목록을 보여주고 선택을 요청합니다:

```
사용 가능한 프로토타입:
  1. hospital-reservation (3일 전)
  2. wms-logistics (오늘)

어떤 프로토타입을 열까요?
```

## 서버 감지 로직

```bash
# 사용 가능한 서버 자동 감지
if command -v python3 &>/dev/null; then
  cd "$PROTO_DIR" && python3 -m http.server "$PORT" &
elif command -v npx &>/dev/null; then
  npx serve "$PROTO_DIR" -p "$PORT" &
elif command -v php &>/dev/null; then
  cd "$PROTO_DIR" && php -S "localhost:$PORT" &
else
  echo "서버를 찾을 수 없습니다. python3, npx, 또는 php를 설치하세요."
  echo "대안: 파일을 직접 열기"
  echo "  open .gido/prototypes/<name>/index.html"
fi
```

## 브라우저 오픈 로직

```bash
URL="http://localhost:$PORT"

# WSL 환경 감지
if grep -qi microsoft /proc/version 2>/dev/null; then
  cmd.exe /c start "$URL" 2>/dev/null
elif [ "$(uname)" = "Darwin" ]; then
  open "$URL"
else
  xdg-open "$URL" 2>/dev/null || echo "브라우저를 열 수 없습니다: $URL"
fi
```

## 종료

```
서버 종료: Ctrl+C 또는
  kill $(lsof -ti:3333)
```

## 사용 예시

```
사용자: /gido:fde:serve hospital-reservation
  → localhost:3333 에서 프리뷰 시작
  → 브라우저 자동 오픈

사용자: /gido:fde:serve hospital-reservation --port 8080
  → localhost:8080 에서 프리뷰 시작

사용자: /gido:fde:serve
  → 프로토타입 목록 표시 → 선택 → 서버 시작
```

## 서버 없이 직접 열기 (fallback)

서버 설치가 불가능한 환경에서는 파일을 직접 엽니다:

```bash
# WSL
cmd.exe /c start "" "$(wslpath -w .gido/prototypes/<name>/index.html)"

# macOS
open .gido/prototypes/<name>/index.html

# Linux
xdg-open .gido/prototypes/<name>/index.html
```

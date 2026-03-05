---
name: gido:fde:list
description: FDE 프로토타입 목록 조회
arguments: []
---

# /gido:fde:list - FDE 프로토타입 목록

생성된 프로토타입 목록을 보여줍니다.

---

## 실행 흐름

```
사용자: /gido:fde:list

1. .gido/prototypes/ 디렉토리 탐색
2. 각 프로토타입별 정보 수집
   - 이름, 생성일, 파일 수, 크기
3. 테이블 형태로 출력
```

## 실행 방법

```bash
# 프로토타입 디렉토리 목록
ls -d .gido/prototypes/*/  2>/dev/null

# 각 디렉토리별 상세 (파일 수, 크기)
for dir in .gido/prototypes/*/; do
  name=$(basename "$dir")
  files=$(find "$dir" -type f | wc -l)
  size=$(du -sh "$dir" | cut -f1)
  date=$(stat -c %y "$dir" 2>/dev/null | cut -d' ' -f1)
  echo "$name | $date | ${files}개 | $size"
done
```

## 출력 형식

```markdown
FDE 프로토타입 목록

| 이름 | 생성일 | 파일 수 | 크기 |
|------|--------|---------|------|
| hospital-reservation | 2026-03-05 | 15개 | 3.2 MB |
| wms-logistics | 2026-03-05 | 22개 | 4.1 MB |

총 2개 프로토타입

사용 가능한 명령:
  /gido:fde:serve <이름>    프리뷰 서버 실행
  /gido:fde:export <이름>   ZIP 내보내기
```

## 프로토타입이 없을 때

```markdown
생성된 프로토타입이 없습니다.

시작하기:
  /gido:fde:brainstorm "시스템 설명"   Design Brief 생성
  /gido:fde:generate --name 이름       프로토타입 생성
```

## 사용 예시

```
사용자: /gido:fde:list
  → 프로토타입 목록 테이블 출력
```

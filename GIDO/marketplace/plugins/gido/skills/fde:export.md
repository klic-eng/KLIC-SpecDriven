---
name: gido:fde:export
description: FDE 프로토타입 ZIP 내보내기 - 고객 전달용 압축 파일 생성
arguments:
  - name: name
    description: 프로토타입 이름 (예: hospital-reservation)
    required: false
---

# /gido:fde:export - FDE 프로토타입 내보내기

프로토타입을 ZIP 파일로 압축하여 고객에게 전달할 수 있게 합니다.

---

## 실행 흐름

```
사용자: /gido:fde:export [name]

1. 프로토타입 존재 확인
   └─ .gido/prototypes/<name>/ 디렉토리 확인

2. name 미지정 시 → 프로토타입 목록 표시 후 선택 요청

3. ZIP 생성
   └─ .gido/prototypes/<name>-YYYY-MM-DD.zip

4. 결과 안내
   └─ 파일 크기, 포함 파일 수, 경로
```

## 사전 조건

- `.gido/prototypes/<name>/` 디렉토리가 존재해야 함
- `zip` 명령어가 설치되어 있어야 함 (대부분 기본 설치)

## 실행 방법

```bash
# ZIP 생성
NAME="<name>"
DATE=$(date +%Y-%m-%d)
cd .gido/prototypes && zip -r "${NAME}-${DATE}.zip" "${NAME}/"

# 결과 확인
ls -lh ".gido/prototypes/${NAME}-${DATE}.zip"
```

## zip 미설치 시 fallback

```bash
# tar.gz 대안
cd .gido/prototypes && tar -czf "${NAME}-${DATE}.tar.gz" "${NAME}/"
```

## 출력 예시

```markdown
내보내기 완료!

  파일: .gido/prototypes/hospital-reservation-2026-03-05.zip
  크기: 2.8 MB
  포함: index.html 외 14개 파일

고객 전달:
  - USB로 복사
  - 이메일 첨부
  - 클라우드 공유 (Google Drive, OneDrive 등)

고객 안내:
  "ZIP 파일을 풀고 index.html을 브라우저로 열면 됩니다."
```

## 사용 예시

```
사용자: /gido:fde:export hospital-reservation
  → hospital-reservation-2026-03-05.zip 생성

사용자: /gido:fde:export
  → 프로토타입 목록 표시 → 선택 → ZIP 생성
```

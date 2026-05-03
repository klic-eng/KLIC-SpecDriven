## 사전 조건

- `.gido/prototypes/<name>/` 디렉토리가 존재해야 함
- `zip` 명령어가 설치되어 있어야 함

## zip 미설치 시 fallback

```bash
cd .gido/prototypes && tar -czf "${NAME}-${DATE}.tar.gz" "${NAME}/" "_vendor/"
```

## 출력 예시

**단일 세트:**
```markdown
내보내기 완료!

  파일: .gido/prototypes/hospital-reservation-2026-03-05.zip
  크기: 4.2 MB (prototype 2.8 MB + vendor 1.4 MB)
  포함: index.html 외 14개 파일 + _vendor/ 82개 파일

고객 안내:
  "ZIP 파일을 풀고 index.html을 브라우저로 열면 됩니다."
```

**Multi-Set (--all):**
```markdown
내보내기 완료! (3개 Variant)

  Variant A: hospital-reservation-variant-a-2026-03-05.zip (3.8 MB)
  Variant B: hospital-reservation-variant-b-2026-03-05.zip (4.1 MB)
  Variant C: hospital-reservation-variant-c-2026-03-05.zip (3.9 MB)

각 ZIP에 _vendor/ 라이브러리가 포함되어 오프라인 실행 가능합니다.

고객 안내:
  "각 ZIP 파일을 풀고 index.html을 브라우저로 열어 비교해보세요."
```

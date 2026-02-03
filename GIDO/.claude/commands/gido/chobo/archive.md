---
name: chobo:archive
description: 완료된 Chobo 스펙 아카이브
arguments:
  - name: spec-name
    description: 스펙 이름
    required: true
  - name: --force
    description: 미완료 상태에서도 강제 아카이브
    required: false
---

# /chobo:archive - 스펙 아카이브

완료된 Chobo 스펙을 아카이브로 이동합니다.

## 아카이브 조건

- 모든 PDCA 단계 완료 (5개 파일)
- report.md 작성 완료
- 수용 기준 충족

## 아카이브 위치

```
.gido/specs/chobo/archive/{spec-name}/
├── requirements.md
├── design.md
├── tasks.md
├── acceptance.md
├── report.md
└── metadata.json (아카이브 정보)
```

## 사용 예시

```bash
# 조건 충족 시 아카이브
/chobo:archive user-login

# 강제 아카이브 (미완료 허용)
/chobo:archive user-login --force
```

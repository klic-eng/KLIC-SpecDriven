# Chobo 템플릿

이 디렉토리는 Chobo PDCA 워크플로우용 템플릿입니다.

템플릿은 `gido chobo new` 명령어 실행 시 동적으로 생성됩니다.

## 파일 구조

```
.gido/specs/chobo/{name}/
├── requirements.md    # Plan (기획)
├── design.md          # Design (설계)
├── tasks.md           # Tasks (작업)
├── acceptance.md      # Check (검증)
└── report.md          # Report (완료)
```

## 사용법

```bash
gido chobo new my-project
gido chobo next my-project
gido chobo guide
```

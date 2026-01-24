# Integrations

외부 서비스 연동 모듈을 위한 디렉토리입니다.

## 예정 모듈

| 모듈 | 설명 | 상태 |
|-----|------|------|
| github/ | GitHub Actions, PR 자동화 | 예정 |
| notion/ | Notion 문서 연동 | 예정 |
| linear/ | Linear 이슈 트래킹 | 예정 |
| jira/ | Jira 연동 | 예정 |

## 추가 방법

```bash
# Git submodule로 추가
git submodule add <repo-url> .gido/sub-modules/integrations/<name>

# 또는 직접 복사
cp -r <source> .gido/sub-modules/integrations/<name>
```

## 모듈 요구사항

- README.md 필수
- 설정 파일 템플릿 제공
- GIDO 명령어 연동 가이드

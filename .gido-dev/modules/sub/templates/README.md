# Templates

프로젝트 스타터 템플릿을 위한 디렉토리입니다.

## 예정 템플릿

| 템플릿 | 설명 | 상태 |
|-------|------|------|
| typescript-api/ | TypeScript REST API 보일러플레이트 | 예정 |
| sveltekit/ | SvelteKit 풀스택 프로젝트 | 예정 |
| rust-cli/ | Rust CLI 프로젝트 | 예정 |
| next-app/ | Next.js 앱 라우터 프로젝트 | 예정 |

## 추가 방법

```bash
# 새 템플릿 추가
mkdir -p .gido/sub-modules/templates/<name>

# 필수 파일
# - README.md
# - .gido-template.toml (템플릿 설정)
```

## 템플릿 사용

```bash
/gido:bootstrap --template typescript-api my-project
```

---
name: dev-skeleton
description: 스캐폴딩/뼈대 코드 생성
trigger: 새 모듈, 컴포넌트, 파일, 스캐폴딩, 뼈대, skeleton 생성 요청 시
---

# dev-skeleton

새 모듈, 컴포넌트, 파일의 뼈대(skeleton) 코드를 생성합니다.

> **Note**: 이 스킬은 Claude가 컨텍스트에 따라 자동으로 선택합니다.

## 트리거 조건

### 직접 요청
- "새 컴포넌트 만들어줘"
- "모듈 생성해줘"
- "스캐폴딩 해줘"
- "skeleton 코드 생성"

### 자연어 표현
- "새 파일 하나 만들어"
- "기본 구조 잡아줘"
- "뼈대 만들어줘"
- "틀 잡아줘"

### 질문 형태
- "어떤 구조로 만들어?"
- "파일 어디에 생성해?"
- "스캐폴딩 어떻게 해?"

### 컨텍스트 기반
- "ContentEditor 컴포넌트"
- "media 모듈"
- "API 라우트 추가"
- "새 서비스 클래스"

## 생성 유형

### 컴포넌트 (component)
```
src/components/<name>/
├── index.ts           # 진입점
├── <Name>.tsx         # 컴포넌트
├── <Name>.test.tsx    # 테스트
└── <Name>.css         # 스타일 (선택)
```

### 모듈 (module)
```
src/<name>/
├── index.ts           # 모듈 진입점
├── types.ts           # 타입 정의
└── __tests__/
    └── index.test.ts  # 테스트
```

### API 라우트 (route)
```
src/routes/<name>/
├── index.ts           # 라우트 핸들러
├── schema.ts          # 입출력 스키마
└── __tests__/
    └── index.test.ts  # 테스트
```

## 예시

```
# 트리거 예시 (Claude 자동 선택)
"ContentEditor 컴포넌트 만들어줘"
"media 모듈 스캐폴딩해줘"
"갤러리 API 라우트 뼈대 만들어줘"
```

## 참고사항

- 기존 파일이 있으면 덮어쓰지 않습니다
- 프로젝트 컨벤션을 자동 감지합니다
- 테스트 파일을 함께 생성합니다
- 생성 후 빌드 확인을 권장합니다

## 관련 명령어

- `/gido:spec` - 스펙 작성 후 스캐폴딩
- `/gido:amen` - 뼈대 생성 후 구현

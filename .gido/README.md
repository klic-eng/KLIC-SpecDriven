# .gido 폴더 구조

```
.gido/
├── preferences.toml           # 사용자 설정
├── constitution.toml          # 헌법 (절대 규칙)
│
├── guidelines/                # 코드 가이드라인
│   ├── _base.md               # 공통 규칙
│   ├── typescript.md          # TypeScript 규칙
│   ├── react.md               # React 규칙
│   └── python.md              # Python 규칙
│
├── token-optimization/        # 토큰 최적화
│   ├── toon.js                # 압축 라이브러리
│   ├── compressor.js          # JSON → toon 변환기
│   └── parser.js              # toon → JSON 파서
│
├── config/                    # 설정 파일
│   └── token-config.toml      # 토큰 최적화 설정
│
└── reverse/                   # 역공학 데이터
    ├── meta.json              # 스캔 메타데이터
    ├── drafts/                # 스펙 초안
    └── domains/               # 도메인 정의
```

## 설치

```bash
gido init
```

`gido init` 실행 시 `.gido/` 폴더가 자동 생성됩니다.

## 설정 파일

| 파일 | 용도 |
|------|------|
| `preferences.toml` | 사용자별 코드 스타일, 언어, 테스트 설정 |
| `constitution.toml` | 프로젝트 절대 규칙 (테스트 우선, 사고 언어 등) |
| `guidelines/*.md` | 언어/프레임워크별 코딩 규칙 |
| `token-optimization/*.js` | 토큰 절감을 위한 toon 압축 라이브러리 |

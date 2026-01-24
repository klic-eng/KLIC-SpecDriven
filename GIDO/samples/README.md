# GIDO Samples

GIDO Style 요구사항 명세서 샘플입니다.

## 디렉토리 구조

```
samples/
├── README.md                 # 이 파일
├── GIDO-STYLE-GUIDE.md      # GIDO Style 작성 가이드
├── user-auth/               # 사용자 인증 샘플 (전체 구조)
│   ├── requirements.md      # 요구사항 명세
│   ├── design.md            # 설계 문서
│   ├── tasks.md             # TDD 태스크 목록
│   └── status.toml          # 상태 추적
├── payment/                 # 결제 시스템 샘플 (간략)
│   └── requirements.md      # 요구사항 명세
└── data-export/             # 데이터 내보내기 샘플 (예정)
```

## GIDO Style 요구사항 ID

| ID 접두사 | 의미 | 예시 |
|-----------|------|------|
| **G-FUN-** | 기능 요구사항 | G-FUN-AUTH-001 |
| **G-OPS-** | 운영/품질 요구사항 | G-OPS-PERF-001 |
| **G-BIZ-** | 비즈니스 로직 | G-BIZ-PRICE-001 |
| **G-DAT-** | 데이터 스키마 | G-DAT-USER-001 |

## EARS + RFC 2119

```markdown
**G-FUN-AUTH-001**: WHEN 사용자가 로그인하면
    THE SYSTEM SHALL JWT 토큰을 발급해야 한다 (MUST)
```

- **EARS**: WHEN [조건] THE SYSTEM SHALL [행동]
- **RFC 2119**: MUST (필수) / SHOULD (권장) / MAY (선택)

## 사용법

```bash
# 샘플을 .specs/에 복사
cp -r samples/user-auth .specs/

# 검증
gido validate spec user-auth

# 동기화 검사
gido sync check user-auth
```

## 참고

- [GIDO Style Guide](./GIDO-STYLE-GUIDE.md)
- [user-auth 샘플](./user-auth/)
- [payment 샘플](./payment/)

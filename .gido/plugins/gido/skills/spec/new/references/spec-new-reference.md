## 생성 파일 구조

```
.gido/specs/{name}/
├── requirements.md    # 요구사항 (EARS + RFC 2119 + TRUST+5 최적화)
├── design.md         # 아키텍처 설계 (TRUST+5 Unified 체크 대상)
├── tasks.md          # 작업 분해 (티어별 분류)
├── acceptance.md     # 인수 조건 (Gherkin + TDD) ← TRUST+5 Tested 체크 대상
├── progress.md       # 진행 상황
└── api.md            # API 명세 (선택)
```

> **TRUST+5 품질 점수 최적화**: `design.md`와 `acceptance.md`는
> TRUST+5 분석기의 Unified, Tested, Test-driven 차원에서 필수 파일입니다.
> 누락 시 품질 점수가 크게 하락하므로 반드시 생성합니다.

## Generated Insights 규칙 (privacy/terms 계열 필수)

스펙이 privacy/terms/consent/cookie/policy 생성과 관련되면 `requirements.md`에 반드시 아래 섹션을 포함한다:

```md
## Generated Insights
- Source Taxonomy: https://github.com/kimlawtech/korean-privacy-terms
- Jurisdiction: Korea | EU | Global
- Service Type: SaaS | E-commerce | Community | Blog | Fintech | AI Service
- Consent Categories: Required | Functional | Analytics | Advertising
- Conditional Sections: Children Under 14 | Automated Decision-Making | Sensitive Data | Cross-Border Processing | Personalized Advertising
- Derived Insights:
  - GI-001 ...
  - GI-002 ...
```

추가 규칙:
- 공개 taxonomy만 사용한다.
- private legal text, 내부 계약서, 고객 데이터, 비공개 약관 초안은 입력 소스로 사용하지 않는다.
- `Generated Insights`가 없으면 `gido spec validate`와 `gido check spec --strict`에서 실패할 수 있다.

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|--------|------|
| **K-SPEC-002** | HIGH | EARS + RFC 2119 표기법 사용 |
| **K-SPEC-004** | CRITICAL | G-COR-CONST 카테고리 포함 |
| **K-SPEC-005** | CRITICAL | privacy/terms 생성 스펙은 Generated Insights 포함 |


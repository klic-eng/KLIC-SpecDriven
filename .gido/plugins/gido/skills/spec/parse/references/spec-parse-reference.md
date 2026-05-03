## 개요

마크다운 스펙을 JSON으로 파싱합니다.

## 인자

| 인자 | 타입 | 필수 | 설명 |
|------|------|------|------|
| `name` | string | No | 스펙명 (없으면 전체) |

## 출력 형식

```json
{
  "spec_id": "user-auth",
  "requirements": [
    {
      "id": "G-SFR-AUTH-001",
      "pattern": "event-driven",
      "keyword": "MUST",
      "when": "사용자가 유효한 자격증명을 제출하면",
      "shall": "JWT 토큰을 발급한다"
    }
  ]
}
```


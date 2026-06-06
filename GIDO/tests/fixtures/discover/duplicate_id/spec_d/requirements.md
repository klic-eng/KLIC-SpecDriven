---
spec_id: "fixture-dup-d"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

# Fixture Spec D — 중복 ID (두 번째 정의, 충돌)

## Context
요구사항 ID 중복 탐지 픽스처. G-SFR-AUTH-001을 이 스펙에서도 정의하여 ID 중복을 의도적으로 생성한다.

## 2. 기능 요구사항

🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 소셜 로그인을 시도하면
시스템은 OAuth 토큰을 **MUST** 발급해야 한다

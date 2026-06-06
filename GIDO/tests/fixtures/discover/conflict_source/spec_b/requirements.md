---
spec_id: "fixture-conflict-b"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

# Fixture Spec B — K-INV-001 충돌 (정규소스 B, 충돌)

## Context
정규소스 충돌 탐지 픽스처. DATABASE_URL을 이 스펙에서도 정의하여 K-INV-001을 의도적으로 위반한다.

## 2. 기능 요구사항

🟢 **[G-DAR-DB-001]** MVP
WHEN 시스템이 초기화되면
시스템은 `DATABASE_URL=mysql://staging-b.db:3306/app`을 **MUST** 사용해야 한다

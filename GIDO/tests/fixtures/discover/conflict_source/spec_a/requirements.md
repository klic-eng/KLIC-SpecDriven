---
spec_id: "fixture-conflict-a"
version: "1.0.0"
tier: "mvp"
status: "draft"
---

# Fixture Spec A — K-INV-001 충돌 (정규소스 A)

## Context
정규소스 충돌 탐지 픽스처. DATABASE_URL의 정규소스를 이 스펙으로 선언한다.

## 2. 기능 요구사항

🟢 **[G-DAR-DB-001]** MVP
WHEN 시스템이 초기화되면
시스템은 `DATABASE_URL=postgres://prod-a.db:5432/app`을 **MUST** 사용해야 한다

# 사이트맵 (SPSitemap)

---
module_id: "co-sitemap"
module_name: "사이트맵"
module_name_en: "Sitemap"
source_controller: "SPSitemapController.java"
status: refined
confidence: 90%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 사이트맵을 표시한다.

### 1.2 주요 기능
- 전체 메뉴 구조 표시
- 메뉴별 링크 제공

---

## 2. 기능 요구사항 (G-SFR-SP-*)

🟢 **[G-SFR-SP-001]** MVP _(confidence: 95%)_
WHEN 사용자가 사이트맵에 접근하면 (`sitemap`)
THE SYSTEM **MUST** 전체 메뉴 구조를 계층적으로 표시해야 한다
- 1depth, 2depth, 3depth 메뉴 표시
- 각 메뉴 링크 제공
- 권한에 따른 메뉴 필터링

---

## 3. 인터페이스 요구사항 (G-INR-SP-*)

🟢 **[G-INR-SP-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/sitemap.do` | 사이트맵 표시 |

---

## 4. 원본 코드 참조

```
Source: egovframework/nfu/co/sp/web/SPSitemapController.java
Methods: 1
Confidence: 90% (AI refined from 62%)
```

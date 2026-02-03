---
name: chobo:guide
description: PDCA 방법론 가이드
arguments:
  - name: phase
    description: 특정 단계 (plan|design|check|act|report)
    required: false
---

# /chobo:guide - PDCA 가이드

비개발자를 위한 PDCA(Plan-Do-Check-Act) 방법론 가이드입니다.

## PDCA란?

```
┌─────────────────────────────────────────┐
│           PDCA Cycle                     │
│                                          │
│    Plan ────────► Design                 │
│      ▲              │                    │
│      │              ▼                    │
│   Report ◄──── Act ◄──── Check          │
│                                          │
└─────────────────────────────────────────┘
```

## 각 단계 설명

### 1. Plan (requirements.md)
**무엇을 할 것인가?**
- 목표 정의
- 요구사항 정리
- 범위 설정

### 2. Design (design.md)
**어떻게 할 것인가?**
- 화면 설계
- 프로세스 정의
- 데이터 구조

### 3. Check (tasks.md)
**작업 목록**
- 구체적 태스크
- 담당자 배정
- 일정 관리

### 4. Act (acceptance.md)
**수용 기준**
- 완료 조건
- 테스트 케이스
- 검증 방법

### 5. Report (report.md)
**최종 보고서**
- 결과 정리
- 회고
- 개선점

## 사용 예시

```bash
# 전체 가이드
/chobo:guide

# 특정 단계 가이드
/chobo:guide plan
/chobo:guide design
```

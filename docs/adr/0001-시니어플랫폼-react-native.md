---
id: ADR-0001
title: 시니어 일자리 플랫폼 모바일 — React Native 채택
status: accepted
date: 2026-05-08
spec: 시니어-일자리-플랫폼
---

# ADR-0001: 시니어 일자리 플랫폼 모바일 — React Native 채택

## 결정

시니어 모바일 앱을 **React Native** (iOS/Android 네이티브 앱)으로 구현한다.

## 맥락

PWA와 React Native 두 옵션이 동등하게 고려됐다. 시니어 타겟 서비스 특성상 음성 STT, 푸시 알림, 접근성(폰트 크기 단계 설정) 등 네이티브 기능 의존도가 높다.

## 대안 비교

| 기준 | React Native | PWA |
|------|-------------|-----|
| 음성 STT 성능 | 네이티브 API 직접 접근 ✓ | Web Speech API (iOS Safari 제약) ✗ |
| 푸시 알림 | APNs/FCM 완전 지원 ✓ | iOS Safari 제한적 지원 ✗ |
| 폰트 크기 시스템 설정 연동 | 네이티브 접근성 API 활용 가능 ✓ | CSS만 가능 △ |
| 설치 진입 장벽 | 앱스토어 설치 필요 ✗ | 브라우저에서 바로 사용 ✓ |
| 저사양 기기 성능 | 네이티브 렌더링 ✓ | JS 엔진 의존 △ |

## 결정 근거

시니어 사용자의 핵심 경험인 **음성 입력(G-SFR-AI-001)** 과 **접근성(G-ACC-*)** 이 네이티브 API 품질에 직접 의존한다. 설치 장벽은 공공 서비스 홍보 채널(주민센터 등)로 보완 가능하다.

## 결과

- iOS App Store + Google Play 스토어 심사 프로세스 필요
- 앱 업데이트 시 스토어 배포 리드타임 고려 필요 (iOS ~1-2일)
- 웹 가족 View(React + Vite)와 코드 공유 가능 (shared logic 레이어)

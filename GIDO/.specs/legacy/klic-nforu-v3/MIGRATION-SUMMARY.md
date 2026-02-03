# KLIC nForU v3.3 마이그레이션 요약

---
version: "1.0"
created: "2026-01-26"
status: "ready-for-migration"
total_specs: 68
total_controllers: 85
avg_confidence: 91.9%
---

## 1. 시스템 개요

### 1.1 원본 시스템
- **이름**: KLIC nForU v3.3
- **프레임워크**: eGovFrame (Spring MVC)
- **언어**: Java 8
- **DB**: Oracle
- **빌드**: Maven

### 1.2 정제 결과
| 항목 | 값 |
|------|-----|
| 총 컨트롤러 | 85개 |
| 스펙 파일 | 68개 |
| 그룹화 모듈 | 10개 (27개 컨트롤러 통합) |
| 평균 신뢰도 | 64% → 92% |

---

## 2. 도메인 분류

### 2.1 핵심 도메인 (Core Domain)
우선 마이그레이션 대상 - 비즈니스 핵심 가치

| 모듈 | 기능 | 우선순위 | 복잡도 |
|------|------|----------|--------|
| ap-member | 회원관리 | P1 | High |
| ap-authority | 권한관리 | P1 | High |
| co-login | 로그인/인증 | P1 | High |
| ap-board | 게시판관리 | P1 | Medium |
| co-article | 게시글 | P1 | Medium |
| ap-menu | 메뉴관리 | P1 | Medium |

### 2.2 지원 도메인 (Supporting Domain)
핵심 기능 지원 - 2차 마이그레이션

| 모듈 | 기능 | 우선순위 | 복잡도 |
|------|------|----------|--------|
| ap-contents | 콘텐츠관리 | P2 | Medium |
| ap-popup | 팝업관리 | P2 | Low |
| ap-banner | 배너관리 | P2 | Low |
| ap-widget | 위젯관리 | P2 | Medium |
| ap-commoncode | 공통코드 | P2 | Low |
| ap-template | 템플릿관리 | P2 | Medium |

### 2.3 일반 도메인 (Generic Domain)
범용 기능 - 3차 마이그레이션

| 모듈 | 기능 | 우선순위 | 복잡도 |
|------|------|----------|--------|
| ap-statistics | 통계관리 | P3 | Medium |
| ap-backup | 백업관리 | P3 | High |
| ap-system | 시스템관리 | P3 | Medium |
| co-file | 파일관리 | P3 | Low |
| dm-stdcode | 표준코드 | P3 | Low |

### 2.4 특화 도메인 (Specialized Domain)
학교/교육 특화 기능 - 선택적 마이그레이션

| 모듈 | 기능 | 우선순위 | 복잡도 |
|------|------|----------|--------|
| ap-class | 학급관리 | P4 | Medium |
| ap-diet | 급식관리 | P4 | Low |
| ss-school-song | 교가관리 | P4 | Low |
| ap-school-symbol | 학교상징 | P4 | Low |
| ap-schedule | 일정관리 | P4 | Medium |

---

## 3. 마이그레이션 전략

### 3.1 Phase 1: 인증/권한 (2주)
```
ap-member → ap-authority → co-login
```
- 회원 데이터 모델 설계
- JWT 기반 인증 구현
- RBAC 권한 체계 구축

### 3.2 Phase 2: 콘텐츠 관리 (3주)
```
ap-menu → ap-board → co-article → ap-contents
```
- 메뉴 트리 구조 설계
- 게시판 추상화 계층
- 콘텐츠 에디터 통합

### 3.3 Phase 3: 부가 기능 (2주)
```
ap-popup → ap-banner → ap-widget → co-file
```
- 컴포넌트 기반 UI
- 파일 업로드 최적화
- 위젯 시스템 모듈화

### 3.4 Phase 4: 관리/운영 (2주)
```
ap-statistics → ap-backup → ap-system
```
- 대시보드 구현
- 자동 백업 시스템
- 시스템 모니터링

---

## 4. 데이터 마이그레이션

### 4.1 핵심 테이블

| 테이블 | 레코드(예상) | 마이그레이션 방식 |
|--------|-------------|-------------------|
| MEMBER | ~10,000 | 일괄 ETL |
| AUTHORITY | ~100 | 매핑 테이블 |
| MENU | ~500 | 트리 변환 |
| BOARD | ~100 | 스키마 변환 |
| ARTICLE | ~50,000 | 증분 마이그레이션 |
| FILE | ~100,000 | 스토리지 마이그레이션 |

### 4.2 데이터 변환 규칙
```yaml
Member:
  - mber_seq → id (UUID)
  - mber_id → username
  - mber_nm → name
  - password → password (bcrypt 재해싱)
  - mbtlnum → phone

Article:
  - ntt_sn → id
  - ntt_sj → title
  - ntt_cn → content (HTML sanitize)
  - wrter_id → author_id (FK)
```

---

## 5. API 설계 가이드

### 5.1 RESTful 변환

| 레거시 | 신규 | 메서드 |
|--------|------|--------|
| `/apple/mm/mber/selectMberList.do` | `/api/v1/members` | GET |
| `/apple/mm/mber/insertMber.do` | `/api/v1/members` | POST |
| `/apple/mm/mber/updateMber.do` | `/api/v1/members/{id}` | PUT |
| `/apple/mm/mber/deleteMber.do` | `/api/v1/members/{id}` | DELETE |
| `/apple/bm/bbs/selectBbsList.do` | `/api/v1/boards` | GET |
| `/{ctx}/na/ntt/selectNttList.do` | `/api/v1/articles` | GET |

### 5.2 응답 형식
```json
{
  "success": true,
  "data": { ... },
  "meta": {
    "page": 1,
    "limit": 20,
    "total": 100
  }
}
```

---

## 6. 기술 스택 권장

### 6.1 백엔드
| 구분 | 레거시 | 권장 |
|------|--------|------|
| 언어 | Java 8 | TypeScript / Kotlin |
| 프레임워크 | eGovFrame | NestJS / Spring Boot 3 |
| ORM | iBatis | Prisma / JPA |
| 인증 | Session | JWT + OAuth2 |

### 6.2 프론트엔드
| 구분 | 레거시 | 권장 |
|------|--------|------|
| 템플릿 | JSP | React / Next.js |
| 스타일 | CSS | Tailwind CSS |
| 상태관리 | - | Zustand / React Query |

### 6.3 인프라
| 구분 | 레거시 | 권장 |
|------|--------|------|
| DB | Oracle | PostgreSQL |
| 서버 | WAS (Tomcat) | Docker + K8s |
| 스토리지 | 파일시스템 | S3 / MinIO |

---

## 7. 리스크 및 대응

### 7.1 고위험
| 리스크 | 영향 | 대응 |
|--------|------|------|
| 데이터 손실 | Critical | 단계별 백업, 검증 스크립트 |
| 인증 호환성 | High | 병행 운영, 점진적 전환 |
| 성능 저하 | High | 부하 테스트, 인덱스 최적화 |

### 7.2 중위험
| 리스크 | 영향 | 대응 |
|--------|------|------|
| API 변경 | Medium | 버전 관리, 문서화 |
| UI 차이 | Medium | 사용자 교육, UAT |

---

## 8. 체크리스트

### 8.1 마이그레이션 전
- [ ] 현행 시스템 전체 백업
- [ ] 데이터 검증 스크립트 작성
- [ ] 신규 환경 구축 완료
- [ ] 테스트 데이터 준비

### 8.2 마이그레이션 중
- [ ] Phase 1 완료 및 검증
- [ ] Phase 2 완료 및 검증
- [ ] Phase 3 완료 및 검증
- [ ] Phase 4 완료 및 검증
- [ ] 통합 테스트 완료

### 8.3 마이그레이션 후
- [ ] 운영 데이터 최종 마이그레이션
- [ ] DNS 전환
- [ ] 모니터링 설정
- [ ] 롤백 계획 확인

---

## 9. 참조 문서

### 9.1 정제 스펙 위치
```
/GIDO/.specs/legacy/klic-nforu-v3/refined/
├── README.md (전체 현황)
├── ap-*.md (관리자 모듈 48개)
├── co-*.md (공통 모듈 15개)
├── dm-*.md (데이터 관리 2개)
├── ad-*.md (배포 1개)
├── ss-*.md (학교 1개)
└── egov-*.md (프레임워크 1개)
```

### 9.2 원본 소스 위치
```
/backup/.klic.nForU_v3.3/src/main/java/egovframework/nfu/
├── ap/ (관리자)
├── co/ (공통)
├── ad/ (배포)
└── com/ (프레임워크)
```

---

> **다음 단계**: 신규 시스템 아키텍처 설계 및 Phase 1 구현 시작

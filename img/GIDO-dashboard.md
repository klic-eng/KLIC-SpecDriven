# GIDO 대시보드 구현 설명서

> 본 문서는 `img/0.dashboard.png` ~ `img/5.pms.png` 6종 화면 시안을 기준으로 작성한 구현 기준서입니다.  
> 목적은 스크린샷에 보이는 GIDO v2.0.0 운영 콘솔을 실제 프론트엔드/백엔드 구현 요구사항으로 정리하는 것입니다. (2026-05-24 갱신)

---

## 1. 전체 제품 방향

GIDO 대시보드는 AI-Native Development Platform의 운영 콘솔이다. 일반 BI 대시보드가 아니라 스펙, 워크플로우, 코드/리뷰, 품질/보안/규제, AI 엔진, 프로젝트를 하나의 개발 거버넌스 화면에서 관리해야 한다.

구현 시 모든 화면은 다음 공통 구조를 유지한다.

- 좌측 고정 사이드바: GIDO 로고, 메뉴 그룹, 배지 카운트, 현재 프로젝트 카드, 새 프로젝트 생성 버튼
- 상단 글로벌 헤더: 프로젝트 선택, 통합 검색, LLM 엔진 상태 칩, 알림, 테마/설정 아이콘, 관리자 프로필
- 본문: 화면별 KPI 카드, 차트/테이블/타임라인/그래프 패널
- 하단 상태바: 환경, 리전, DB, Redis, 마지막 백업, 업타임, 저작권, 전체 시스템 정상 표시
- 시각 스타일: 다크 네이비 배경, 얇은 보더, 블루 액센트, 상태별 초록/노랑/빨강, 8px 이하 카드 라운드

---

## 2. 공통 애플리케이션 셸

### 2.1 Sidebar

사이드바는 모든 화면에서 동일하게 유지한다.

| 영역 | 항목 |
|------|------|
| 브랜드 | GIDO 로고, `v2.0.0`, `AI-Native Development Platform` |
| Core Workflow | 대시보드, 스펙(Spec), 워크플로우, 코드(Code), 리뷰(Review) |
| Analysis & Check | 웹 분석(Web), 품질 검사(Quality), 보안 검사(Security), 규제 준수(Compliance), 품질 게이트(Gate) |
| AI Engines | Sponte, MUSE, Copula, FDE(UI/UX) |
| Management | 프로젝트, 설정(Settings), 시스템 상태, 문서(Docs) |
| Project Card | 현재 프로젝트명, Production 배지, 스파크라인, 프로젝트 ID, 생성일, 최근 업데이트 |

구현 요구사항:

- 각 메뉴는 아이콘, 한글/영문 혼합 라벨, 카운트 배지를 가진다.
- 현재 메뉴는 블루 그라데이션 배경과 좌측 강조선으로 표시한다.
- 위험/주의 카운트는 빨강/노랑 배지로 표시한다.
- Sponte는 `LIVE` 상태 배지를 표시한다.
- 모바일에서는 오버레이 드로어로 전환한다.

### 2.2 Header

| 요소 | 구현 내용 |
|------|-----------|
| 프로젝트 선택 | 캘린더/브리프케이스 아이콘 + `GIDO Platform` 드롭다운 |
| 글로벌 검색 | `스펙, 요구사항, 키워드, 파일 검색... (⌘K)` placeholder |
| 엔진 상태 | Claude 3.5, GPT-4o, Gemini 1.5 상태 칩, `Active` 텍스트 |
| 유틸리티 | 알림 벨, 테마/밝기 아이콘, 설정류 아이콘 |
| 프로필 | 원형 `A` 아바타, `Admin`, `Platform Owner` |

검색은 전역 커맨드 팔레트로 확장 가능해야 하며 스펙, 요구사항, 코드 파일, 지식 자산을 대상으로 한다.

### 2.3 공통 카드/패널 규칙

- 패널 배경: 짙은 네이비 반투명 계열
- 보더: 낮은 대비의 블루그레이
- 카드 제목은 좌상단, 상세 보기/전체 보기 액션은 우상단
- 수치 변화는 상승 초록, 하락 빨강, 경고 노랑으로 표시
- 패널 내부는 정보 밀도가 높아야 하며 마케팅형 여백이나 장식 이미지를 사용하지 않는다.

---

## 3. 화면별 구현 설명

## 3.1 Dashboard (`0.dashboard.png`)

### 화면 목적

프로젝트 전체 상태를 한 화면에서 감시하는 종합 운영 대시보드다. 스펙 커버리지, 테스트, 컴플라이언스, 품질 게이트, 실행 수, 보안 이슈, 빌드 안정성, 요구사항 드리프트를 요약하고 표준 9단계 워크플로우 상태를 중심에 둔다.

### 주요 구성

| 영역 | 구현 요구사항 |
|------|---------------|
| KPI 카드 8개 | 스펙 커버리지, TDD 테스트율, 컴플라이언스 점수, 품질 게이트, 진행 중인 실행, 보안 이슈, 빌드 안정성, 요구사항 드리프트 |
| 표준 9단계 워크플로우 | Brainstorm → Spec New → Validate → Code Create → Analyze Gap → Code Review → Quality Check → Gate Check → Code Ship |
| 실시간 알림 | K-LAW 위반, 품질 게이트 실패, Sponte 최적화 완료, 스펙 검증 통과, 빌드 성공 |
| 규제 준수 현황 | 전체 준수율 도넛, K-LAW 항목별 점수 바, 위반/경고/준수/해당없음 카운트 |
| AI 엔진 상태 | Sponte 자율 실행 루프, MUSE 패턴 학습 엔진, Copula 지식 그래프 요약 |
| 도메인별 프로젝트 현황 | 총 프로젝트 도넛 + 도메인별 건수/비율 |
| 코드 품질 분석 | 복잡도, 중복률, 테스트 커버리지, 코드 스멜, 복잡도 Top 파일 트리맵 |
| 보안 및 규제 리스크 | OWASP Top 10 막대, 탐지 이슈 등급, 컴플라이언스 권고 |
| 활동 스트림 | 시간순 이벤트 로그, 상태별 컬러 태그 |
| 시스템 상태 | CPU, 메모리, 디스크, 네트워크 |
| 에이전트 상태 | Claude, GPT, Gemini, Sponte, MUSE, Harness 상태 카드 |

### 데이터 매핑

| UI 항목 | API 후보 |
|---------|----------|
| KPI 카드 | `GET /api/kpi` |
| 워크플로우 단계 | `GET /api/workflow/pipeline` |
| 규제 준수 | `GET /api/compliance`, `GET /api/constitution` |
| 품질 게이트/코드 품질 | `GET /api/quality/gate`, `GET /api/quality/code` |
| AI 엔진 | `GET /api/engines/status`, `GET /api/muse/status`, `GET /api/copula/health` |
| 시스템 자원 | `GET /api/system/resources` |
| 활동/알림 | `GET /api/activity/events`, `GET /api/alerts` |

---

## 3.2 Spec 관리 (`1.spec.png`)

### 화면 목적

스펙과 요구사항을 검색, 필터링, 검증, 상세 확인하는 관리 화면이다. 우측 상세 패널을 통해 선택된 스펙의 메타데이터, 요구사항 요약, 검증 상태, 관련 정보를 즉시 확인한다.

### 주요 구성

| 영역 | 구현 요구사항 |
|------|---------------|
| 상단 액션 | 내보내기, 가져오기, 스펙 맵 보기, 새 스펙 생성 |
| KPI 카드 8개 | 전체 스펙, 총 요구사항, 구현 완료, 검증 통과, 미구현 요구사항, 변경 요청, 스펙 복잡도, 마지막 업데이트 |
| 필터 바 | 텍스트 검색, 도메인, 티어, 상태, 작성자, 태그, 초기화, 필터 적용 |
| 스펙 목록 테이블 | ID, 스펙 이름, 도메인, 티어, 요구사항, 구현률, 검증 상태, 최종 업데이트, 작성자, 태그, 액션 |
| 상세 정보 패널 | 선택 스펙 ID, 제목, 설명, 도메인/티어/상태/작성자/버전/태그 |
| 요구사항 요약 | 전체, 구현 완료, 구현 중, 미구현 카운트 |
| 검증 상태 | EARS 검증, RFC 2119 문법, K-LAW 준수, 구조적 무결성 통과 여부 |
| 관련 정보 | 연관 스펙, 연관 코드 모듈, 연관 테스트 |
| 최근 업데이트 스펙 | 우측 하단 변경 목록 |
| 하단 분석 | 도메인/티어 도넛, 30일 활동 추이 라인 차트, 구현률 분포 도넛 |

### 테이블 동작

- 행 클릭 시 우측 상세 패널 갱신
- ID는 블루 링크 스타일
- 상태는 `PASSED`, `WARNING`, `FAILED`, `ACTIVE` 등 배지로 표현
- 구현률은 수치와 진행 바로 함께 표시
- 액션은 보기, 편집, 더보기 아이콘 버튼으로 제공
- 페이지네이션은 현재 페이지, 생략, 페이지 크기 선택을 제공

### 데이터 매핑

| UI 항목 | API 후보 |
|---------|----------|
| KPI | `GET /api/specs/metrics` |
| 목록/필터 | `GET /api/specs`, `GET /api/search` |
| 상세 패널 | `GET /api/specs/{id}` |
| 검증 상태 | `GET /api/quality/gate`, `GET /api/compliance` |
| 분포/추이 | `GET /api/specs/analytics`, `GET /api/quality/trends` |

---

## 3.3 Workflow Center (`2.workflow.png`)

### 화면 목적

아이디어부터 출하까지 개발 라이프사이클을 단계별로 운영하는 화면이다. 현재 실행 중인 워크플로우를 중심에 두고 단계 진행률, 병목, 이벤트 스트림, AI 추천을 보여준다.

### 주요 구성

| 영역 | 구현 요구사항 |
|------|---------------|
| 상단 액션 | 워크플로우 템플릿, 워크플로우 리포트, 자동화 설정, 새 워크플로우 |
| KPI 카드 7개 | 전체 진행 중, 전체 완료, 평균 리드타임, 성공률, 차단된 항목, 대기 중, 재작업 비율 |
| 9단계 워크플로우 | 단계 카드, 진행/대기/완료 상태, 단계별 퍼센트, 로그 보기/시작하기 액션 |
| 현재 실행 정보 | `AUTH-로그인 기능 개발`, 진행 중 배지, 일시정지/중지/상세 보기 버튼 |
| 전체 진행률 | 하단 긴 진행 바, 시작/예상 완료 시간 |
| 활성 워크플로우 테이블 | ID, 이름, 현재 단계, 진행률, 상태, 시작 시간, 예상 완료 |
| 단계별 사이클 타임 | 단계별 평균 시간 막대 차트 |
| 병목 분석 | 병목 발생률 도넛 + 단계별 비율 |
| 실시간 이벤트 스트림 | 우측 타임라인, 시간, 이벤트 내용, 상태 태그 |
| 워크플로우 히스토리 | 최근 실행 로그 테이블 |
| 다음 단계 추천(AI) | 추천 순서, 설명, 시작하기/자세히 보기 액션 |
| 워크플로우 템플릿 | 표준 9단계, MVP, 보안 강화, 레거시 마이그레이션 템플릿 |

### 상태 표현

| 상태 | 색상/표현 |
|------|-----------|
| 완료 | 초록 체크, `완료`, 100% |
| 진행 중 | 블루 강조, `진행 중`, 진행률 표시 |
| 대기 | 회색 카드, `대기`, 0% |
| 위험 | 빨강 태그, 이벤트 스트림에서 강조 |
| 성공 | 초록 태그 |
| 코드/시작 | 블루 태그 |

### 데이터 매핑

| UI 항목 | API 후보 |
|---------|----------|
| KPI | `GET /api/workflow/metrics` |
| 단계/진행률 | `GET /api/workflow/pipeline` |
| 활성 워크플로우 | `GET /api/workflow/items` |
| 이벤트 스트림 | `GET /api/workflow/events` |
| AI 추천 | `GET /api/workflow/recommendations` |
| 템플릿 | `GET /api/workflow/templates` |

---

## 3.4 웹 분석 (`3.anayze.png`)

### 화면 목적

스펙을 기준으로 웹/모바일 사용자 경험, 접근성, 디자인 시스템, 정보 구조를 종합 분석하는 화면이다. 현재 명칭은 이미지 기준 `웹 분석(Web Analysis)`이며 기존 문서의 `Quality Analytics` 설명을 이 화면으로 교체한다.

### 주요 구성

| 영역 | 구현 요구사항 |
|------|---------------|
| 상단 액션 | 분석 히스토리, 분석 템플릿, 자동 분석 설정, 새 웹 분석 |
| 분석 단계 스테퍼 | 스펙 선택 완료 → 요구사항 매핑 완료 → 화면 구조 분석 진행 중 → WCAG 검사 대기 → 디자인 평가 대기 → 리포트 생성 대기 |
| 선택 정보 바 | 선택된 스펙, 버전, 마지막 업데이트, 매핑된 요구사항, 예상 화면 수 |
| 탭 | 개요, 정보 구조(IA), 화면 목록, WCAG 2.2, 디자인 시스템, 사용성 평가, 접근성 이슈, 컴포넌트 분석, 프로토타입, 리포트 |
| 분석 요약 | 종합 점수 도넛, WCAG/사용성/디자인/정보구조/성능 접근성 점수 바, 심각 이슈/경고/개선 제안/통과 항목 |
| WCAG 준수 현황 | 전체 항목 도넛, 준수/부분 준수/미준수/해당 없음 범례 |
| 준수 수준 분포 | A/AA/AAA 스택 막대 |
| Top Issues | 대비 텍스트 누락, 색상 대비 부족, 키보드 포커스, 레이블 연결 오류, ARIA 속성 누락 |
| 정보 구조 | 메뉴/페이지 트리, IA 상세 분석 버튼 |
| 화면 목록 | 화면 ID, 화면명, 유형, 우선순위, WCAG 점수, 상태 |
| 디자인 시스템 일관성 | 일관성 점수 도넛, 컬러/타이포/간격/컴포넌트/아이콘 시스템 점수 |
| 분석 힛 | 분석 시각, 완료 시간, 템플릿, 검사 페이지 수, 검사 컴포넌트 수, 분석 항목 수 |
| 색상 대비 분석 | 전체 이슈 도넛, 대비 이슈 예시 |
| 사용성 평가 | 가시성, 일관성, 사용자 제어, 오류 방지, 인지 부하, 유연성, 심미성, 도움말 점수 |
| 반응형 디자인 검토 | Desktop/Tablet/Mobile별 레이아웃, 타이포그래피, 터치 영역, 네비게이션 상태 |

### 데이터 매핑

| UI 항목 | API 후보 |
|---------|----------|
| 분석 실행/상태 | `GET /api/web-analysis/status`, `POST /api/web-analysis/run` |
| WCAG 결과 | `GET /api/web-analysis/wcag` |
| IA/화면 목록 | `GET /api/web-analysis/screens`, `GET /api/web-analysis/ia` |
| 디자인 시스템 | `GET /api/web-analysis/design-system` |
| 사용성/반응형 | `GET /api/web-analysis/usability`, `GET /api/web-analysis/responsive` |
| 이슈 목록 | `GET /api/web-analysis/issues` |

---

## 3.5 Copula 지식 그래프 (`4.aiagent.png`)

### 화면 목적

AI Agent 화면은 이미지 기준으로 `Copula 지식 그래프(Knowledge Graph)`가 핵심이다. 기존 문서의 엔진 설정 폼 중심 설명이 아니라 지식 자산, 관계, 클러스터, 그래프 탐색을 구현해야 한다.

### 주요 구성

| 영역 | 구현 요구사항 |
|------|---------------|
| 상단 액션 | 그래프 저장, 그래프 공유, 임베딩 내보내기, 자동 레이아웃, 지식 자산 추가 |
| KPI 카드 6개 | 총 노드, 관계, 지식 자산, 연결 밀도, 클러스터 수, 최신 지식 업데이트 |
| 그래프 도구 | 레이아웃 선택(Force Directed), 필터, 노드/엣지 레이블 토글, 클러스터 표시, 애니메이션 토글 |
| 중앙 그래프 | GIDO Platform 중심 노드 + 스펙/요구사항/코드/테스트/컴포넌트/문서/이슈/사용자/외부지식 클러스터 |
| 그래프 인터랙션 | 팬, 줌, 영역 맞춤, 선택, 미니맵, 범례 |
| 노드 상세 정보 | 선택 노드 타입, ID, 이름, 상태, 생성일/업데이트, 작성자, 연결 노드/엣지 수, 설명, 태그 |
| 연결 관계 | 구현됨, 참조, 검증, 설명, 포함, 생성됨 등 관계 타입별 카운트 |
| 클러스터 정보 | 클러스터명, 노드 수, 엣지 수, 밀도, 대표 노드, 주요 토픽 |
| 하단 차트 | 클러스터 분포, 지식 자산 유형 분포, 관계 유형 분포 도넛 |

### 그래프 구현 요구

- ReactFlow 또는 동등한 캔버스/SVG 그래프 라이브러리를 사용한다.
- 노드 수가 많아도 줌/팬 성능이 유지되어야 한다.
- 클러스터 색상과 범례 색상은 일치해야 한다.
- 노드 선택 시 우측 패널이 즉시 갱신되어야 한다.
- 자동 레이아웃은 현재 필터 결과만 대상으로 실행한다.

### 데이터 매핑

| UI 항목 | API 후보 |
|---------|----------|
| 그래프 노드/엣지 | `GET /api/copula/graph` |
| 그래프 저장/공유 | `POST /api/copula/graph/save`, `POST /api/copula/graph/share` |
| 지식 자산 추가 | `POST /api/copula/assets` |
| 클러스터 통계 | `GET /api/copula/clusters` |
| 관계 통계 | `GET /api/copula/relationships` |
| 임베딩 내보내기 | `GET /api/copula/embeddings/export` |

---

## 3.6 프로젝트 관리 (`5.pms.png`)

### 화면 목적

프로젝트의 전체 라이프사이클, 진행률, 품질 게이트, 요구사항, 리소스 사용량을 관리하는 PMS 화면이다.

### 주요 구성

| 영역 | 구현 요구사항 |
|------|---------------|
| 상단 액션 | 프로젝트 템플릿, 가져오기, 내보내기, 새 프로젝트 |
| 탭 | 프로젝트 목록, 포트폴리오, 프로젝트 템플릿, 보관된 프로젝트, 프로젝트 아카이브 |
| KPI 카드 8개 | 현재 프로젝트, 진행 중, 완료됨, 보류 중, 총 요구사항, 구현 완료율, 평균 리드타임, 품질 게이트 통과율 |
| 프로젝트 목록 | 프로젝트명/설명, 상태, 유형, 도메인, 진행률, 구현 완료율, 품질 게이트, 마지막 업데이트, 액션 |
| 목록 필터 | 전체/진행 중/완료됨/보류 중/중단됨 상태 필터, 검색 |
| 프로젝트 포트폴리오 | 도메인별 도넛 + 총 프로젝트 수 |
| 프로젝트 상태 분포 | 진행 중/완료됨/보류 중/중단됨 도넛 |
| 진행률 분포 | 0~20, 21~40, 41~60, 61~80, 81~100 막대 |
| 월별 생성 추이 | 12월~5월 라인 차트 |
| 최근 활동 | 타임라인, 활동 타입 태그, 관련 스펙/요구사항 링크 |
| 프로젝트 건강도 | 프로젝트별 요구사항 점수, 코드 품질, 보안, 일정 준수 |
| 리소스 및 팀 현황 | 팀 멤버 도넛, 역할별 인원, CPU/메모리/스토리지/네트워크/AI API 사용률 |

### 프로젝트 상태/품질 규칙

| 항목 | 표현 |
|------|------|
| 진행 중 | 초록/청록 배지 |
| 완료됨 | 파랑 배지 |
| 보류 중 | 노랑 배지 |
| 중단됨 | 빨강 배지 |
| 품질 게이트 통과 | 초록 `통과` |
| 품질 게이트 경고 | 노랑 `경고` |
| 품질 게이트 실패 | 빨강 `실패` |
| 코드/보안 등급 | A/B/C/D 문자 등급 |

### 데이터 매핑

| UI 항목 | API 후보 |
|---------|----------|
| KPI | `GET /api/projects/metrics` |
| 프로젝트 목록 | `GET /api/projects` |
| 프로젝트 CRUD | `POST /api/projects`, `PATCH /api/projects/{id}`, `DELETE /api/projects/{id}` |
| 포트폴리오/상태 분포 | `GET /api/projects/portfolio` |
| 타임라인/활동 | `GET /api/projects/timeline`, `GET /api/projects/activity` |
| 건강도 | `GET /api/projects/health` |
| 리소스 | `GET /api/projects/resources` |

---

## 4. 컴포넌트 인벤토리

| 컴포넌트 | 사용 화면 | 구현 포인트 |
|----------|-----------|-------------|
| `AppShell` | 전체 | Sidebar, Header, FooterStatusBar 포함 |
| `SidebarNav` | 전체 | 그룹, 카운트, active 상태 |
| `GlobalHeader` | 전체 | 프로젝트 선택, 검색, 엔진 상태, 프로필 |
| `MetricCard` | 전체 | 아이콘, 값, 단위, 변화율, 스파크라인 |
| `StatusBadge` | 전체 | 성공/경고/위험/진행/대기/Active/Live |
| `ProgressStepper` | Dashboard, Workflow, Web Analysis | 9단계/분석 단계 진행 표시 |
| `DonutChart` | Dashboard, Spec, Web Analysis, Copula, Projects | 중앙 수치 + 범례 |
| `BarChart` | Workflow, Web Analysis, Projects | 막대/스택 막대 |
| `LineChart` | Spec, Projects | 추이 표시 |
| `DataTable` | Spec, Workflow, Web Analysis, Projects | 정렬, 페이지네이션, 행 액션 |
| `ActivityTimeline` | Dashboard, Workflow, Projects | 시간순 이벤트 |
| `RiskPanel` | Dashboard, Web Analysis | Top issue, 위험도, 권고 |
| `KnowledgeGraph` | Copula | 줌/팬/미니맵/선택/필터 |
| `RightInspector` | Spec, Copula, Web Analysis | 선택 항목 상세 정보 |
| `ResourceGauge` | Dashboard, Projects | 시스템/리소스 사용률 |

---

## 5. API 구현 계획

### 5.1 기존 API 재사용

| 기존 API | 활용 화면 | 용도 |
|----------|-----------|------|
| `GET /api/dashboard` | Dashboard, Projects | 기존 프로젝트/컴플라이언스 요약 |
| `GET /api/specs` | Spec, Workflow, Web Analysis | 스펙 목록과 기본 필터 |
| `GET /api/specs/{id}` | Spec, Web Analysis | 스펙 상세 |
| `GET /api/quality/analyze` | Dashboard, Web Analysis | 품질/분석 결과 일부 |
| `GET /api/quality/trends` | Spec, Dashboard | 추이 차트 |
| `GET /api/quality/gate` | Dashboard, Workflow, Projects | 게이트 통과/실패 |
| `GET /api/quality/code` | Dashboard | 코드 품질 분석 |
| `GET /api/gap` | Dashboard, Workflow | 갭/리스크 분석 |
| `GET /api/sync` | Dashboard | 동기화 상태 |
| `GET /api/copula/graph` | Copula | 지식 그래프 |
| `GET /api/copula/health` | Dashboard, Copula | Copula 상태 |
| `GET /api/muse/status` | Dashboard | MUSE 상태 |
| `GET /api/search` | 전체 | 글로벌 검색 |

### 5.2 신규 API

| 우선순위 | 엔드포인트 | 화면 | 목적 |
|----------|------------|------|------|
| P0 | `GET /api/kpi` | Dashboard | 8개 상단 KPI |
| P0 | `GET /api/system/resources` | Dashboard, Projects | CPU/메모리/디스크/네트워크/AI API 사용률 |
| P0 | `GET /api/alerts` | Dashboard | 실시간 알림 |
| P0 | `GET /api/activity/events` | Dashboard | 활동 스트림 |
| P1 | `GET /api/specs/metrics` | Spec | 스펙 KPI |
| P1 | `GET /api/specs/analytics` | Spec | 도메인/티어/구현률/활동 추이 |
| P1 | `GET /api/workflow/metrics` | Workflow | 워크플로우 KPI |
| P1 | `GET /api/workflow/pipeline` | Dashboard, Workflow | 9단계 진행 상태 |
| P1 | `GET /api/workflow/items` | Workflow | 활성 워크플로우 목록 |
| P1 | `GET /api/workflow/events` | Workflow | 실시간 이벤트 스트림 |
| P1 | `GET /api/workflow/recommendations` | Workflow | AI 다음 단계 추천 |
| P1 | `GET /api/workflow/templates` | Workflow | 템플릿 목록 |
| P2 | `GET /api/web-analysis/status` | Web Analysis | 분석 단계 상태 |
| P2 | `POST /api/web-analysis/run` | Web Analysis | 새 분석 실행 |
| P2 | `GET /api/web-analysis/screens` | Web Analysis | 화면 목록 |
| P2 | `GET /api/web-analysis/wcag` | Web Analysis | WCAG 2.2 결과 |
| P2 | `GET /api/web-analysis/design-system` | Web Analysis | 디자인 시스템 일관성 |
| P2 | `GET /api/web-analysis/usability` | Web Analysis | 휴리스틱 평가 |
| P2 | `GET /api/web-analysis/issues` | Web Analysis | 접근성/디자인 이슈 |
| P2 | `GET /api/copula/clusters` | Copula | 클러스터 통계 |
| P2 | `GET /api/copula/relationships` | Copula | 관계 유형 통계 |
| P2 | `POST /api/copula/assets` | Copula | 지식 자산 추가 |
| P2 | `GET /api/copula/embeddings/export` | Copula | 임베딩 내보내기 |
| P3 | `GET /api/projects/metrics` | Projects | 프로젝트 KPI |
| P3 | `GET /api/projects` | Projects | 프로젝트 목록 |
| P3 | `GET /api/projects/portfolio` | Projects | 포트폴리오/상태 분포 |
| P3 | `GET /api/projects/activity` | Projects | 최근 활동 |
| P3 | `GET /api/projects/health` | Projects | 프로젝트 건강도 |
| P3 | `GET /api/projects/resources` | Projects | 리소스/팀 현황 |

---

## 6. 프론트엔드 구현 계획

### 6.1 페이지 매핑

| 이미지 | 라우트 후보 | 페이지 컴포넌트 |
|--------|-------------|----------------|
| `0.dashboard.png` | `/dashboard` | `Overview.tsx` |
| `1.spec.png` | `/specs` | `Specs.tsx` 또는 기존 Spec 페이지 |
| `2.workflow.png` | `/workflow` | `Workflow.tsx` |
| `3.anayze.png` | `/analyze` 또는 `/web-analysis` | `WebAnalysis.tsx` |
| `4.aiagent.png` | `/copula` 또는 `/ai/copula` | `CopulaGraph.tsx` |
| `5.pms.png` | `/projects` | `Projects.tsx` |

### 6.2 신규/확장 훅

| 훅 | 연결 API |
|----|----------|
| `useKpiDashboard` | `GET /api/kpi` |
| `useSystemResources` | `GET /api/system/resources` |
| `useAlerts` | `GET /api/alerts` |
| `useActivityEvents` | `GET /api/activity/events` |
| `useSpecMetrics` | `GET /api/specs/metrics` |
| `useSpecAnalytics` | `GET /api/specs/analytics` |
| `useWorkflowMetrics` | `GET /api/workflow/metrics` |
| `useWorkflowPipeline` | `GET /api/workflow/pipeline` |
| `useWorkflowEvents` | `GET /api/workflow/events` |
| `useWorkflowRecommendations` | `GET /api/workflow/recommendations` |
| `useWebAnalysisStatus` | `GET /api/web-analysis/status` |
| `useWebAnalysisScreens` | `GET /api/web-analysis/screens` |
| `useWebAnalysisWcag` | `GET /api/web-analysis/wcag` |
| `useCopulaGraph` | `GET /api/copula/graph` |
| `useCopulaClusters` | `GET /api/copula/clusters` |
| `useProjectMetrics` | `GET /api/projects/metrics` |
| `useProjects` | `GET /api/projects` |
| `useProjectHealth` | `GET /api/projects/health` |
| `useProjectResources` | `GET /api/projects/resources` |

TanStack Query를 사용하고, 운영성 데이터는 15~30초 polling을 기본값으로 둔다. 그래프와 대형 테이블은 필터 변경 시에만 갱신한다.

---

## 7. 디자인 토큰

| 토큰 | 용도 | 값 가이드 |
|------|------|-----------|
| `--bg-app` | 전체 배경 | `#020811` 계열 |
| `--bg-sidebar` | 사이드바 | `#06111d` 계열 |
| `--bg-panel` | 카드/패널 | `#071523` 계열 |
| `--bg-panel-elevated` | 강조 패널 | `#0b1d2f` 계열 |
| `--border-subtle` | 기본 보더 | `rgba(80, 120, 160, 0.22)` |
| `--brand-primary` | 주요 액션/active | `#147CFF` |
| `--brand-cyan` | 보조 액센트 | `#12D7FF` |
| `--status-success` | 성공/정상 | `#00D084` |
| `--status-warning` | 경고 | `#F5A400` |
| `--status-danger` | 위험/실패 | `#FF3B30` |
| `--status-info` | 정보/진행 | `#1E8BFF` |
| `--text-primary` | 주 텍스트 | `#F4F8FF` |
| `--text-secondary` | 보조 텍스트 | `#A9B8C9` |
| `--text-muted` | 캡션 | `#6F8297` |

타이포그래피:

- 페이지 제목: 20~22px, 700
- 섹션 제목: 14~16px, 600
- KPI 값: 24~32px, 700
- 카드 라벨/메타: 11~13px, 500
- 테이블 본문: 12~13px, 400
- 숫자는 tabular-nums를 적용한다.

---

## 8. 구현 우선순위

1. AppShell, Sidebar, Header, FooterStatusBar를 먼저 고정 구현한다.
2. Dashboard와 Spec 관리 화면을 P0로 구현한다. 두 화면이 공통 데이터/컴포넌트의 기준이 된다.
3. Workflow Center의 9단계 진행 모델과 이벤트 스트림을 구현한다.
4. Web Analysis 화면은 기존 Quality Analytics가 아니라 WCAG/IA/UX 분석 화면으로 신규 구현한다.
5. Copula 화면은 AI Agent 설정 폼이 아니라 지식 그래프 탐색 화면으로 구현한다.
6. Project Management는 KPI, 목록, 포트폴리오, 건강도, 리소스 현황까지 포함해 구현한다.

---

## 9. 완료 기준

각 화면은 다음 조건을 만족해야 구현 완료로 본다.

- 스크린샷에 보이는 주요 섹션이 누락 없이 존재한다.
- 모든 KPI/차트/테이블/상세 패널은 API 데이터 또는 명시적 fallback 데이터로 렌더링된다.
- active 메뉴, 상태 배지, 위험/경고/성공 색상이 스크린샷 의미와 일치한다.
- 검색, 필터, 페이지네이션, 행 선택, 상세 패널 갱신 같은 기본 상호작용이 동작한다.
- 1280px 이상에서는 스크린샷과 유사한 고밀도 데스크톱 레이아웃을 유지한다.
- 모바일/태블릿에서는 사이드바 접힘, 카드 재배치, 테이블 가로 스크롤을 제공한다.
- 빈 상태, 로딩 상태, API 실패 fallback이 정의되어 있다.

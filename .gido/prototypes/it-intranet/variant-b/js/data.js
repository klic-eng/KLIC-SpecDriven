/**
 * IT 인트라넷 통합 플랫폼 - Variant B
 * 목업 데이터 (현실적인 한국어)
 */

'use strict';

const AppData = {

  // =========================================================
  // 현재 사용자
  // =========================================================
  currentUser: {
    id: 'U001',
    name: '이수진',
    nameInitial: '이',
    role: '플랫폼개발팀 · 시니어개발자',
    dept: '플랫폼개발팀',
    email: 'sujin.lee@klic.co.kr',
    phone: '010-****-2847',
    position: '수석',
    avatar: null
  },

  // =========================================================
  // KPI 수치
  // =========================================================
  kpi: {
    pendingApprovals: 7,
    todayTodos: 12,
    unreadMessages: 23,
    activeProjects: 8,
    teamMembers: 47,
    thisMonthContracts: 14,
    weeklyProgress: 74
  },

  // =========================================================
  // 할일 데이터
  // =========================================================
  todos: [
    { id: 'T001', title: 'API 게이트웨이 성능 최적화 작업', status: 'in_progress', priority: 'high', due: '2026-03-08', assignee: '이수진', project: 'KLIC 플랫폼 v3', tag: '개발' },
    { id: 'T002', title: '코드 리뷰: 인증 모듈 PR #284', status: 'todo', priority: 'high', due: '2026-03-07', assignee: '이수진', project: 'KLIC 플랫폼 v3', tag: '리뷰' },
    { id: 'T003', title: '주간 스프린트 보고서 작성', status: 'todo', priority: 'medium', due: '2026-03-07', assignee: '이수진', project: '팀 운영', tag: '문서' },
    { id: 'T004', title: 'DB 인덱스 개선 스크립트 검토', status: 'done', priority: 'medium', due: '2026-03-06', assignee: '이수진', project: 'KLIC 플랫폼 v3', tag: '개발' },
    { id: 'T005', title: '신규 입사자 온보딩 가이드 업데이트', status: 'todo', priority: 'low', due: '2026-03-12', assignee: '이수진', project: '팀 운영', tag: '문서' },
    { id: 'T006', title: 'CI/CD 파이프라인 배포 검증', status: 'in_progress', priority: 'high', due: '2026-03-08', assignee: '이수진', project: '인프라', tag: '인프라' },
    { id: 'T007', title: '보안 취약점 패치 적용 (CVE-2026-1234)', status: 'review', priority: 'high', due: '2026-03-09', assignee: '이수진', project: '보안', tag: '보안' },
    { id: 'T008', title: '고객사 요구사항 검토 회의 준비', status: 'todo', priority: 'medium', due: '2026-03-10', assignee: '이수진', project: '현대물류', tag: '미팅' },
    { id: 'T009', title: 'Elasticsearch 인덱스 매핑 개선', status: 'done', priority: 'low', due: '2026-03-05', assignee: '이수진', project: 'KLIC 플랫폼 v3', tag: '개발' },
    { id: 'T010', title: '분기 기술 로드맵 문서 초안 작성', status: 'review', priority: 'medium', due: '2026-03-14', assignee: '이수진', project: '팀 운영', tag: '문서' }
  ],

  // =========================================================
  // 업무일지
  // =========================================================
  workLogs: [
    {
      id: 'WL001',
      date: '2026-03-06',
      author: '이수진',
      dept: '플랫폼개발팀',
      title: '[2026-03-06] API 게이트웨이 성능 개선 작업 진행',
      summary: 'Redis 캐시 레이어 추가로 응답 시간 38% 단축. 부하테스트 결과 TPS 1,200 달성.',
      content: '## 오늘 한 일\n\n### 1. API 게이트웨이 성능 최적화\n- Redis 캐시 레이어 적용 (TTL: 5분)\n- 응답 시간: 평균 320ms → 198ms (38% 개선)\n- 부하테스트: 1,200 TPS 안정 처리 확인\n\n### 2. 코드 리뷰\n- 인증 모듈 PR #284 검토 (미완료, 내일 계속)\n\n## 내일 할 일\n- PR #284 코드 리뷰 완료\n- 스프린트 보고서 작성\n\n## 이슈/공유\n- DB 쿼리 N+1 문제 발견 → 김민준에게 공유',
      status: 'submitted',
      tags: ['API', '성능', 'Redis']
    },
    {
      id: 'WL002',
      date: '2026-03-05',
      author: '이수진',
      dept: '플랫폼개발팀',
      title: '[2026-03-05] Elasticsearch 인덱스 매핑 개선 완료',
      summary: '검색 응답 시간 55% 개선. 인덱스 용량 30% 감소.',
      content: '## 오늘 한 일\n\n### 1. Elasticsearch 인덱스 최적화\n- keyword/text 타입 분리 적용\n- 인덱스 용량: 12.3GB → 8.6GB\n- 검색 응답: 평균 450ms → 200ms\n\n### 2. 보안 취약점 분석\n- CVE-2026-1234 영향도 분석 완료\n- 패치 계획 수립\n\n## 내일 할 일\n- Redis 캐시 레이어 적용\n- CI/CD 파이프라인 검증',
      status: 'submitted',
      tags: ['Elasticsearch', '검색', '최적화']
    },
    {
      id: 'WL003',
      date: '2026-03-04',
      author: '이수진',
      dept: '플랫폼개발팀',
      title: '[2026-03-04] 분기 기술 로드맵 초안 작성',
      summary: '2026년 2분기 기술 로드맵 초안 작성. 팀원 피드백 수집 예정.',
      content: '## 오늘 한 일\n\n### 1. 기술 로드맵 초안\n- MSA 전환 계획 (3분기)\n- GraphQL API 도입 검토\n- 모니터링 시스템 강화\n\n### 2. 팀 회의\n- 주간 스탠드업 (09:30)\n- 아키텍처 리뷰 (14:00)',
      status: 'draft',
      tags: ['로드맵', '기획']
    },
    {
      id: 'WL004',
      date: '2026-03-03',
      author: '이수진',
      dept: '플랫폼개발팀',
      title: '[2026-03-03] CI/CD 파이프라인 구조 개선 착수',
      summary: 'GitHub Actions → Jenkins 마이그레이션 계획 수립. POC 환경 구성 완료.',
      content: '## 오늘 한 일\n- Jenkins 파이프라인 POC 완료\n- 배포 자동화 스크립트 작성 착수',
      status: 'submitted',
      tags: ['CI/CD', 'DevOps']
    }
  ],

  // =========================================================
  // 전자결재
  // =========================================================
  approvals: [
    {
      id: 'AP2026-0847',
      type: '지출결의서',
      title: '3월 클라우드 인프라 비용 정산 요청',
      drafter: '박지훈',
      draftDate: '2026-03-06',
      amount: '12,450,000원',
      status: 'pending',
      urgent: true,
      currentApprover: '이수진',
      approvalLine: [
        { name: '박지훈', role: '기안자', status: 'done' },
        { name: '이수진', role: '팀장', status: 'current' },
        { name: '최예린', role: '실장', status: 'waiting' },
        { name: '강태민', role: '대표', status: 'waiting' }
      ]
    },
    {
      id: 'AP2026-0843',
      type: '휴가신청서',
      title: '연차 휴가 신청 (3/10~3/11, 2일)',
      drafter: '김도현',
      draftDate: '2026-03-05',
      amount: null,
      status: 'pending',
      urgent: false,
      currentApprover: '이수진',
      approvalLine: [
        { name: '김도현', role: '기안자', status: 'done' },
        { name: '이수진', role: '팀장', status: 'current' },
        { name: '최예린', role: '실장', status: 'waiting' }
      ]
    },
    {
      id: 'AP2026-0840',
      type: '구매요청서',
      title: 'MacBook Pro 14" M3 Pro 2대 구매 요청',
      drafter: '정소연',
      draftDate: '2026-03-05',
      amount: '7,160,000원',
      status: 'pending',
      urgent: false,
      currentApprover: '이수진',
      approvalLine: [
        { name: '정소연', role: '기안자', status: 'done' },
        { name: '이수진', role: '팀장', status: 'current' },
        { name: '최예린', role: '실장', status: 'waiting' },
        { name: '강태민', role: '대표', status: 'waiting' }
      ]
    },
    {
      id: 'AP2026-0835',
      type: '출장신청서',
      title: '부산 고객사 방문 출장 (3/12~3/13)',
      drafter: '이수진',
      draftDate: '2026-03-04',
      amount: '580,000원',
      status: 'approved',
      urgent: false,
      currentApprover: null,
      approvalLine: [
        { name: '이수진', role: '기안자', status: 'done' },
        { name: '최예린', role: '실장', status: 'approved' },
        { name: '강태민', role: '대표', status: 'approved' }
      ]
    },
    {
      id: 'AP2026-0828',
      type: '지출결의서',
      title: '팀 워크숍 비용 정산 (2/28)',
      drafter: '이수진',
      draftDate: '2026-03-01',
      amount: '1,320,000원',
      status: 'approved',
      urgent: false,
      currentApprover: null,
      approvalLine: [
        { name: '이수진', role: '기안자', status: 'done' },
        { name: '최예린', role: '실장', status: 'approved' },
        { name: '강태민', role: '대표', status: 'approved' }
      ]
    },
    {
      id: 'AP2026-0820',
      type: '구매요청서',
      title: '개발 서버 메모리 증설 (128GB × 4)',
      drafter: '윤재원',
      draftDate: '2026-02-28',
      amount: '3,240,000원',
      status: 'rejected',
      urgent: false,
      currentApprover: null,
      rejectReason: '예산 초과. 다음 분기 재검토 요망.',
      approvalLine: [
        { name: '윤재원', role: '기안자', status: 'done' },
        { name: '이수진', role: '팀장', status: 'approved' },
        { name: '최예린', role: '실장', status: 'rejected' }
      ]
    }
  ],

  // =========================================================
  // 프로젝트
  // =========================================================
  projects: [
    { id: 'PJ001', name: 'KLIC 플랫폼 v3.0', client: '자체', pm: '이수진', status: 'active', progress: 67, members: 8, startDate: '2026-01-02', endDate: '2026-06-30', color: '#2563EB', budget: '480,000,000원' },
    { id: 'PJ002', name: '현대물류 ERP 연동', client: '현대물류(주)', pm: '김준혁', status: 'active', progress: 45, members: 5, startDate: '2026-02-01', endDate: '2026-05-31', color: '#059669', budget: '120,000,000원' },
    { id: 'PJ003', name: '부산시 스마트시티 포털', client: '부산광역시', pm: '오지영', status: 'active', progress: 82, members: 6, startDate: '2025-10-01', endDate: '2026-03-31', color: '#7C3AED', budget: '350,000,000원' },
    { id: 'PJ004', name: 'AI 챗봇 고도화', client: '자체', pm: '한예슬', status: 'planning', progress: 15, members: 3, startDate: '2026-03-15', endDate: '2026-09-30', color: '#EA580C', budget: '90,000,000원' },
    { id: 'PJ005', name: '그린에너지 모니터링', client: '한국그린에너지', pm: '임성호', status: 'active', progress: 58, members: 4, startDate: '2025-12-01', endDate: '2026-05-31', color: '#0D9488', budget: '180,000,000원' },
    { id: 'PJ006', name: '인트라넷 고도화', client: '자체', pm: '이수진', status: 'active', progress: 34, members: 3, startDate: '2026-02-15', endDate: '2026-07-31', color: '#DC2626', budget: '60,000,000원' },
    { id: 'PJ007', name: 'KB캐피탈 데이터 파이프라인', client: 'KB캐피탈', pm: '박민서', status: 'done', progress: 100, members: 5, startDate: '2025-09-01', endDate: '2026-02-28', color: '#1E3A5F', budget: '240,000,000원' },
    { id: 'PJ008', name: '법인카드 관리 시스템', client: '자체', pm: '조다은', status: 'hold', progress: 28, members: 2, startDate: '2026-01-15', endDate: '2026-06-30', color: '#6B7280', budget: '45,000,000원' }
  ],

  // =========================================================
  // 구성원 (조직도)
  // =========================================================
  orgMembers: [
    { id: 'M001', name: '강태민', dept: '경영진', position: '대표이사', email: 'ceo@klic.co.kr', phone: '010-****-0001', status: 'online', reports: ['최예린', '정현준'] },
    { id: 'M002', name: '최예린', dept: '개발본부', position: '본부장', email: 'choi.yr@klic.co.kr', phone: '010-****-0102', status: 'busy', reports: ['이수진', '박준호', '한예슬'] },
    { id: 'M003', name: '이수진', dept: '플랫폼개발팀', position: '팀장', email: 'sujin.lee@klic.co.kr', phone: '010-****-2847', status: 'online', reports: ['김도현', '박지훈', '정소연', '윤재원'] },
    { id: 'M004', name: '김도현', dept: '플랫폼개발팀', position: '수석개발자', email: 'dh.kim@klic.co.kr', phone: '010-****-3321', status: 'online' },
    { id: 'M005', name: '박지훈', dept: '플랫폼개발팀', position: '선임개발자', email: 'jh.park@klic.co.kr', phone: '010-****-4412', status: 'away' },
    { id: 'M006', name: '정소연', dept: '플랫폼개발팀', position: '개발자', email: 'sy.jung@klic.co.kr', phone: '010-****-5589', status: 'online' },
    { id: 'M007', name: '윤재원', dept: '플랫폼개발팀', position: '개발자', email: 'jw.yoon@klic.co.kr', phone: '010-****-6673', status: 'offline' },
    { id: 'M008', name: '박준호', dept: '인프라팀', position: '팀장', email: 'jh.park2@klic.co.kr', phone: '010-****-7754', status: 'online', reports: ['임성호', '김민준'] },
    { id: 'M009', name: '임성호', dept: '인프라팀', position: '선임엔지니어', email: 'sh.lim@klic.co.kr', phone: '010-****-8845', status: 'busy' },
    { id: 'M010', name: '김민준', dept: '인프라팀', position: '엔지니어', email: 'mj.kim@klic.co.kr', phone: '010-****-9936', status: 'online' },
    { id: 'M011', name: '한예슬', dept: 'AI개발팀', position: '팀장', email: 'ys.han@klic.co.kr', phone: '010-****-1120', status: 'online', reports: ['조다은'] },
    { id: 'M012', name: '조다은', dept: 'AI개발팀', position: '선임개발자', email: 'de.jo@klic.co.kr', phone: '010-****-2231', status: 'away' },
    { id: 'M013', name: '정현준', dept: '경영지원본부', position: '본부장', email: 'hj.jung@klic.co.kr', phone: '010-****-3342', status: 'online', reports: ['오지영', '김준혁'] },
    { id: 'M014', name: '오지영', dept: '사업개발팀', position: '팀장', email: 'jy.oh@klic.co.kr', phone: '010-****-4453', status: 'busy' },
    { id: 'M015', name: '김준혁', dept: '프로젝트관리팀', position: '팀장', email: 'jh.kim2@klic.co.kr', phone: '010-****-5564', status: 'online' }
  ],

  // =========================================================
  // 채팅 목록
  // =========================================================
  chatRooms: [
    { id: 'CH001', name: '플랫폼개발팀', type: 'group', lastMsg: '이수진: 오늘 스탠드업 11시로 변경합니다', time: '방금', unread: 3, members: 8 },
    { id: 'CH002', name: '전사 공지', type: 'group', lastMsg: '[공지] 3월 전사 회의 일정 안내', time: '1시간 전', unread: 1, members: 47 },
    { id: 'CH003', name: '김도현', type: 'dm', lastMsg: '네, PR 오늘 중으로 올리겠습니다', time: '2시간 전', unread: 0, members: 2 },
    { id: 'CH004', name: 'KLIC v3 개발', type: 'group', lastMsg: '박지훈: API 스펙 문서 공유드립니다', time: '어제', unread: 5, members: 12 },
    { id: 'CH005', name: '최예린', type: 'dm', lastMsg: '로드맵 문서 검토 부탁드립니다', time: '어제', unread: 0, members: 2 },
    { id: 'CH006', name: '인프라팀', type: 'group', lastMsg: '박준호: 서버 점검 완료됐습니다', time: '어제', unread: 2, members: 5 },
    { id: 'CH007', name: '현대물류 프로젝트', type: 'group', lastMsg: '김준혁: 고객사 미팅 일정 확인', time: '2일 전', unread: 0, members: 7 },
    { id: 'CH008', name: '정소연', type: 'dm', lastMsg: '보내드린 코드 확인해주세요', time: '3일 전', unread: 0, members: 2 }
  ],

  chatMessages: {
    'CH001': [
      { id: 1, sender: '박지훈', mine: false, text: 'API 스펙 문서 공유드립니다. 확인 부탁드려요.', time: '오전 9:12', initials: '박' },
      { id: 2, sender: '김도현', mine: false, text: '확인했습니다. 3번 엔드포인트 스펙이 기존과 다른데 의도한 변경인가요?', time: '오전 9:15', initials: '김' },
      { id: 3, sender: '이수진', mine: true, text: '네, 인증 방식을 OAuth2로 변경하면서 수정됐어요. 3번 섹션 주석 참고해주세요.', time: '오전 9:18' },
      { id: 4, sender: '정소연', mine: false, text: '알겠습니다! 그리고 오늘 스탠드업 11시로 변경해도 될까요?', time: '오전 9:30', initials: '정' },
      { id: 5, sender: '이수진', mine: true, text: '오늘 스탠드업 11시로 변경합니다 👍', time: '오전 9:32' }
    ]
  },

  // =========================================================
  // 캘린더 이벤트
  // =========================================================
  calendarEvents: [
    { id: 'EV001', title: '전사 월례 회의', date: '2026-03-10', type: 'orange', startTime: '10:00', endTime: '12:00' },
    { id: 'EV002', title: 'KLIC v3 스프린트 리뷰', date: '2026-03-07', type: 'blue', startTime: '14:00', endTime: '15:30' },
    { id: 'EV003', title: '현대물류 고객사 미팅', date: '2026-03-12', type: 'green', startTime: '10:00', endTime: '12:00' },
    { id: 'EV004', title: '부산 출장', date: '2026-03-12', type: 'red', startTime: '09:00', endTime: null },
    { id: 'EV005', title: '부산 출장 2일차', date: '2026-03-13', type: 'red', startTime: null, endTime: null },
    { id: 'EV006', title: '코드 리뷰 미팅', date: '2026-03-08', type: 'purple', startTime: '11:00', endTime: '12:00' },
    { id: 'EV007', title: '보안 점검', date: '2026-03-14', type: 'orange', startTime: '14:00', endTime: '16:00' },
    { id: 'EV008', title: '1:1 미팅 (최예린 본부장)', date: '2026-03-17', type: 'blue', startTime: '15:00', endTime: '16:00' },
    { id: 'EV009', title: '분기 기술 발표', date: '2026-03-28', type: 'green', startTime: '14:00', endTime: '17:00' },
    { id: 'EV010', title: '신규 인턴 OT', date: '2026-03-04', type: 'purple', startTime: '09:00', endTime: '18:00' }
  ],

  // =========================================================
  // 드라이브 파일
  // =========================================================
  driveFiles: [
    { id: 'F001', name: 'KLIC_플랫폼_v3_아키텍처.pdf', type: 'pdf', size: '4.2MB', modified: '2026-03-05', icon: '📄', folder: '기술문서' },
    { id: 'F002', name: '2026년_1분기_성과보고.xlsx', type: 'excel', size: '1.8MB', modified: '2026-03-06', icon: '📊', folder: '보고서' },
    { id: 'F003', name: '현대물류_ERP연동_설계서.docx', type: 'word', size: '2.1MB', modified: '2026-03-04', icon: '📝', folder: '프로젝트' },
    { id: 'F004', name: '팀_워크숍_사진_2026.zip', type: 'zip', size: '124MB', modified: '2026-03-01', icon: '🗜️', folder: '이미지' },
    { id: 'F005', name: 'API_스펙_v2.4.json', type: 'json', size: '340KB', modified: '2026-03-06', icon: '⚙️', folder: '기술문서' },
    { id: 'F006', name: '채용공고_시니어개발자.pdf', type: 'pdf', size: '520KB', modified: '2026-02-28', icon: '📄', folder: '인사' },
    { id: 'F007', name: '서버_인프라_현황도.pptx', type: 'pptx', size: '8.7MB', modified: '2026-03-03', icon: '📑', folder: '기술문서' },
    { id: 'F008', name: '2026_기술_로드맵_초안.docx', type: 'word', size: '890KB', modified: '2026-03-04', icon: '📝', folder: '기획' },
    { id: 'F009', name: '보안_취약점_보고서_2026Q1.pdf', type: 'pdf', size: '2.4MB', modified: '2026-03-05', icon: '🔒', folder: '보안' },
    { id: 'F010', name: '팀별_OKR_추적표.xlsx', type: 'excel', size: '760KB', modified: '2026-03-01', icon: '📊', folder: '보고서' }
  ],

  // =========================================================
  // 계약 내역
  // =========================================================
  contracts: [
    { id: 'CT2026-001', title: '부산시 스마트시티 포털 개발 계약', client: '부산광역시', amount: '350,000,000원', startDate: '2025-10-01', endDate: '2026-03-31', status: 'ending', pm: '오지영' },
    { id: 'CT2026-002', title: 'KLIC 플랫폼 v3 유지보수 계약', client: '자체', amount: '120,000,000원', startDate: '2026-01-01', endDate: '2026-12-31', status: 'active', pm: '이수진' },
    { id: 'CT2026-003', title: '현대물류 ERP 연동 개발', client: '현대물류(주)', amount: '120,000,000원', startDate: '2026-02-01', endDate: '2026-05-31', status: 'active', pm: '김준혁' },
    { id: 'CT2026-004', title: 'KB캐피탈 데이터 파이프라인 구축', client: 'KB캐피탈', amount: '240,000,000원', startDate: '2025-09-01', endDate: '2026-02-28', status: 'completed', pm: '박민서' },
    { id: 'CT2026-005', title: '그린에너지 모니터링 시스템', client: '한국그린에너지(주)', amount: '180,000,000원', startDate: '2025-12-01', endDate: '2026-05-31', status: 'active', pm: '임성호' },
    { id: 'CT2026-006', title: 'AI 챗봇 고도화 개발 계약', client: '자체', amount: '90,000,000원', startDate: '2026-03-15', endDate: '2026-09-30', status: 'draft', pm: '한예슬' },
    { id: 'CT2025-018', title: '서울시 공공데이터 플랫폼', client: '서울특별시', amount: '520,000,000원', startDate: '2025-05-01', endDate: '2025-12-31', status: 'completed', pm: '정현준' },
    { id: 'CT2025-022', title: '신한생명 보험 시스템 연동', client: '신한생명', amount: '85,000,000원', startDate: '2025-07-01', endDate: '2025-12-31', status: 'completed', pm: '박준호' }
  ],

  // =========================================================
  // 이슈 트래커
  // =========================================================
  issues: [
    { id: 'KLIC-1842', title: 'Redis 캐시 만료 시 Race Condition 발생', status: 'in_progress', priority: 'critical', assignee: '이수진', label: 'bug', created: '2026-03-06', project: 'KLIC v3' },
    { id: 'KLIC-1839', title: '검색 API 한글 초성 검색 지원', status: 'todo', priority: 'high', assignee: '김도현', label: 'feature', created: '2026-03-05', project: 'KLIC v3' },
    { id: 'KLIC-1836', title: '대용량 파일(>100MB) 업로드 타임아웃', status: 'in_progress', priority: 'high', assignee: '박지훈', label: 'bug', created: '2026-03-05', project: 'KLIC v3' },
    { id: 'KLIC-1830', title: '다크모드 테이블 헤더 대비 개선', status: 'done', priority: 'medium', assignee: '정소연', label: 'design', created: '2026-03-04', project: 'KLIC v3' },
    { id: 'KLIC-1828', title: 'SSO 토큰 갱신 실패 시 재로그인 루프', status: 'done', priority: 'critical', assignee: '이수진', label: 'bug', created: '2026-03-03', project: 'KLIC v3' },
    { id: 'INF-0247', title: 'Kubernetes 노드 메모리 압박 임계값 조정', status: 'in_progress', priority: 'high', assignee: '임성호', label: 'infra', created: '2026-03-04', project: '인프라' },
    { id: 'INF-0244', title: 'Grafana 대시보드 쿼리 최적화', status: 'todo', priority: 'medium', assignee: '김민준', label: 'improvement', created: '2026-03-03', project: '인프라' },
    { id: 'AI-0089', title: 'GPT-4o 응답 포맷 파싱 오류', status: 'in_progress', priority: 'high', assignee: '조다은', label: 'bug', created: '2026-03-05', project: 'AI 챗봇' },
    { id: 'AI-0086', title: '프롬프트 템플릿 버전 관리 기능 추가', status: 'todo', priority: 'medium', assignee: '한예슬', label: 'feature', created: '2026-03-02', project: 'AI 챗봇' },
    { id: 'KLIC-1825', title: 'WebSocket 연결 10분 후 자동 종료 문제', status: 'done', priority: 'high', assignee: '윤재원', label: 'bug', created: '2026-03-01', project: 'KLIC v3' }
  ],

  // =========================================================
  // 화상회의
  // =========================================================
  meetings: [
    { id: 'MT001', title: 'KLIC v3 스프린트 리뷰 #24', date: '2026-03-07', time: '14:00', duration: 90, host: '이수진', participants: ['이수진', '김도현', '박지훈', '정소연', '윤재원'], status: 'today' },
    { id: 'MT002', title: '전사 월례 회의', date: '2026-03-10', time: '10:00', duration: 120, host: '강태민', participants: ['전직원'], status: 'upcoming' },
    { id: 'MT003', title: '현대물류 고객사 요구사항 리뷰', date: '2026-03-12', time: '10:00', duration: 90, host: '김준혁', participants: ['김준혁', '오지영', '이수진'], status: 'upcoming' },
    { id: 'MT004', title: '1:1 미팅 (최예린 본부장)', date: '2026-03-17', time: '15:00', duration: 60, host: '최예린', participants: ['최예린', '이수진'], status: 'upcoming' },
    { id: 'MT005', title: '보안 점검 협의', date: '2026-03-14', time: '14:00', duration: 120, host: '박준호', participants: ['박준호', '임성호', '이수진'], status: 'upcoming' },
    { id: 'MT006', title: '아키텍처 리뷰 (2/27)', date: '2026-02-27', time: '14:00', duration: 90, host: '이수진', participants: ['이수진', '박준호', '김도현'], status: 'past' },
    { id: 'MT007', title: '2분기 로드맵 킥오프', date: '2026-03-28', time: '14:00', duration: 180, host: '최예린', participants: ['팀장 이상'], status: 'upcoming' }
  ],

  // =========================================================
  // 게시판
  // =========================================================
  boards: [
    { id: 'BD001', name: '공지사항', icon: '📢', color: '#DBEAFE', iconColor: '#1D4ED8', desc: '전사 공지 및 중요 안내', postCount: 127, newCount: 3 },
    { id: 'BD002', name: '기술 블로그', icon: '💻', color: '#F3E8FF', iconColor: '#7E22CE', desc: '기술 공유 및 학습 자료', postCount: 284, newCount: 7 },
    { id: 'BD003', name: '자유게시판', icon: '☕', color: '#FEF3C7', iconColor: '#D97706', desc: '팀 문화 및 일상 공유', postCount: 412, newCount: 12 },
    { id: 'BD004', name: '칭찬게시판', icon: '🌟', color: '#DCFCE7', iconColor: '#15803D', desc: '동료 칭찬 및 감사 인사', postCount: 96, newCount: 5 },
    { id: 'BD005', name: 'Q&A', icon: '❓', color: '#FEE2E2', iconColor: '#DC2626', desc: '업무 질문 및 답변', postCount: 178, newCount: 8 },
    { id: 'BD006', name: '채용공고', icon: '👥', color: '#E0F2FE', iconColor: '#0369A1', desc: '신규 채용 및 추천 현황', postCount: 23, newCount: 2 }
  ],

  // =========================================================
  // 알림
  // =========================================================
  notifications: [
    { id: 'N001', type: 'approval', title: '결재 요청', body: '박지훈님이 지출결의서 결재를 요청했습니다', time: '5분 전', unread: true },
    { id: 'N002', type: 'message', title: '새 메시지', body: '김도현: PR 리뷰 완료했습니다. 확인 부탁드려요', time: '23분 전', unread: true },
    { id: 'N003', type: 'approval', title: '결재 요청', body: '정소연님이 구매요청서 결재를 요청했습니다', time: '1시간 전', unread: true },
    { id: 'N004', type: 'project', title: '프로젝트 마일스톤', body: '부산시 스마트시티 포털 - Phase 3 완료 확인 필요', time: '2시간 전', unread: false },
    { id: 'N005', type: 'message', title: '채팅 멘션', body: 'KLIC v3 개발 채널에서 이수진님이 멘션되었습니다', time: '3시간 전', unread: false },
    { id: 'N006', type: 'system', title: '시스템 점검', body: '3/9 (일) 02:00~04:00 서버 정기 점검 예정', time: '어제', unread: false },
    { id: 'N007', type: 'approval', title: '결재 완료', body: '출장신청서 (부산 고객사 방문) 최종 승인되었습니다', time: '어제', unread: false },
    { id: 'N008', type: 'alert', title: '보안 경보', body: '비정상 로그인 시도가 감지되었습니다 (IP: 218.x.x.x)', time: '2일 전', unread: false },
    { id: 'N009', type: 'project', title: '일정 알림', body: 'KLIC v3 스프린트 리뷰 미팅이 오늘 14:00에 예정되어 있습니다', time: '2일 전', unread: false },
    { id: 'N010', type: 'message', title: '새 메시지', body: '최예린: 로드맵 문서 검토 완료했습니다', time: '3일 전', unread: false }
  ],

  // =========================================================
  // 감사 로그
  // =========================================================
  auditLogs: [
    { time: '2026-03-07 09:42:15', actor: '이수진', action: '결재 문서 AP2026-0847 조회', ip: '10.10.1.45', result: 'success' },
    { time: '2026-03-07 09:38:02', actor: '박지훈', action: '결재 문서 AP2026-0847 기안 제출', ip: '10.10.1.62', result: 'success' },
    { time: '2026-03-07 09:15:33', actor: '이수진', action: '업무일지 WL001 제출', ip: '10.10.1.45', result: 'success' },
    { time: '2026-03-06 18:22:48', actor: '윤재원', action: '파일 서버 접근 (기밀 문서 조회 시도)', ip: '10.10.1.77', result: 'denied' },
    { time: '2026-03-06 17:55:12', actor: '김도현', action: '결재 문서 AP2026-0843 조회', ip: '10.10.1.55', result: 'success' },
    { time: '2026-03-06 16:30:00', actor: '강태민', action: '경영 대시보드 접근', ip: '10.10.1.10', result: 'success' },
    { time: '2026-03-06 15:12:39', actor: 'SYSTEM', action: '정기 백업 완료 (전체 DB, 128GB)', ip: '10.10.0.5', result: 'success' },
    { time: '2026-03-06 14:48:05', actor: '최예린', action: '결재 AP2026-0835 최종 승인', ip: '10.10.1.20', result: 'success' },
    { time: '2026-03-06 11:22:17', actor: '218.101.x.x', action: '비정상 로그인 시도 (관리자 계정)', ip: '218.101.x.x', result: 'blocked' },
    { time: '2026-03-06 10:05:44', actor: '임성호', action: 'Kubernetes 노드 재기동', ip: '10.10.0.12', result: 'success' }
  ],

  // =========================================================
  // 경영 대시보드 데이터
  // =========================================================
  management: {
    monthlyRevenue: [
      { month: '10월', revenue: 182000000, target: 200000000 },
      { month: '11월', revenue: 215000000, target: 200000000 },
      { month: '12월', revenue: 198000000, target: 210000000 },
      { month: '1월', revenue: 167000000, target: 200000000 },
      { month: '2월', revenue: 241000000, target: 220000000 },
      { month: '3월', revenue: 89000000, target: 230000000 }
    ],
    headcount: { total: 47, dev: 28, mgmt: 8, design: 5, other: 6 },
    utilization: [
      { team: '플랫폼개발팀', rate: 94 },
      { team: '인프라팀', rate: 88 },
      { team: 'AI개발팀', rate: 72 },
      { team: '사업개발팀', rate: 85 }
    ]
  },

  // =========================================================
  // 업무현황 (팀 현황판)
  // =========================================================
  teamStatus: [
    {
      team: '플랫폼개발팀',
      members: [
        { name: '이수진', status: 'online', task: 'API 게이트웨이 최적화' },
        { name: '김도현', status: 'online', task: 'PR #284 리뷰 진행' },
        { name: '박지훈', status: 'away', task: '파일 업로드 버그 수정' },
        { name: '정소연', status: 'online', task: '다크모드 UI 개선' },
        { name: '윤재원', status: 'offline', task: 'ES 인덱스 최적화 완료' }
      ]
    },
    {
      team: '인프라팀',
      members: [
        { name: '박준호', status: 'online', task: '서버 모니터링' },
        { name: '임성호', status: 'busy', task: 'K8s 노드 임계값 조정' },
        { name: '김민준', status: 'online', task: 'Grafana 대시보드 최적화' }
      ]
    },
    {
      team: 'AI개발팀',
      members: [
        { name: '한예슬', status: 'online', task: 'GPT-4o 연동 기획' },
        { name: '조다은', status: 'away', task: '응답 파싱 버그 수정' }
      ]
    }
  ]
};

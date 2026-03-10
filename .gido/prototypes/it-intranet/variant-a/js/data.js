/**
 * IT 인트라넷 통합 플랫폼 - 목업 데이터
 * 현실적인 한국어 데이터 사용 (Lorem ipsum / Test001 금지)
 */

window.APP_DATA = {

  // =========================================================
  // 현재 사용자
  // =========================================================
  currentUser: {
    id: 'USR-0042',
    name: '이준혁',
    email: 'jh.lee@techcorp.co.kr',
    dept: '개발팀',
    team: '플랫폼개발팀',
    position: '시니어 개발자',
    grade: '책임',
    avatar: '이준',
    phone: '010-****-2847',
    joinDate: '2021-03-15',
    pendingApprovals: 3,
    unreadNotifications: 7,
    unreadMessages: 12
  },

  // =========================================================
  // KPI 데이터
  // =========================================================
  kpi: {
    pendingApproval: 3,
    todaySchedules: 4,
    projectProgress: 78,
    expiringContracts: 2,
    teamMembers: 18,
    completedTasks: 12,
    totalTasks: 19,
    weeklyCommits: 47
  },

  // =========================================================
  // 결재 대기 목록
  // =========================================================
  pendingApprovals: [
    {
      id: 'AP-2026-0891',
      title: '2026년 상반기 교육훈련비 지출 품의',
      type: '지출품의서',
      author: '김수진',
      dept: '인사팀',
      amount: '3,200,000원',
      createdAt: '2026-03-06 14:23',
      urgent: true
    },
    {
      id: 'AP-2026-0887',
      title: 'AWS 인프라 증설 요청서 (프로덕션 환경)',
      type: '업무요청서',
      author: '박민수',
      dept: '인프라팀',
      amount: null,
      createdAt: '2026-03-06 10:15',
      urgent: false
    },
    {
      id: 'AP-2026-0885',
      title: '클라우드 솔루션 도입 검토 보고서',
      type: '검토보고서',
      author: '정다은',
      dept: '전략기획팀',
      amount: null,
      createdAt: '2026-03-05 16:42',
      urgent: false
    }
  ],

  // =========================================================
  // 전자결재 목록 (수신함)
  // =========================================================
  approvals: [
    { id: 'AP-2026-0891', title: '2026년 상반기 교육훈련비 지출 품의', type: '지출품의서', status: 'pending', author: '김수진', dept: '인사팀', amount: '3,200,000원', createdAt: '2026-03-06', dueDate: '2026-03-07', urgent: true },
    { id: 'AP-2026-0887', title: 'AWS 인프라 증설 요청서 (프로덕션)', type: '업무요청서', status: 'pending', author: '박민수', dept: '인프라팀', amount: null, createdAt: '2026-03-06', dueDate: '2026-03-08', urgent: false },
    { id: 'AP-2026-0885', title: '클라우드 솔루션 도입 검토 보고서', type: '검토보고서', status: 'pending', author: '정다은', dept: '전략기획팀', amount: null, createdAt: '2026-03-05', dueDate: '2026-03-09', urgent: false },
    { id: 'AP-2026-0872', title: '2026년 3월 법인카드 사용 내역 보고', type: '정기보고서', status: 'approved', author: '오세훈', dept: '경영지원팀', amount: '8,470,000원', createdAt: '2026-03-04', dueDate: '2026-03-05', urgent: false },
    { id: 'AP-2026-0861', title: '신규 외주 개발사 계약 체결 품의', type: '계약품의서', status: 'approved', author: '이지원', dept: '개발팀', amount: '24,000,000원', createdAt: '2026-03-02', dueDate: '2026-03-04', urgent: false },
    { id: 'AP-2026-0853', title: '사무용품 구매 요청 (3월분)', type: '구매요청서', status: 'rejected', author: '최현아', dept: '총무팀', amount: '450,000원', createdAt: '2026-02-28', dueDate: '2026-03-01', urgent: false },
    { id: 'AP-2026-0845', title: 'KLIC 프로젝트 2차 마일스톤 결과 보고', type: '결과보고서', status: 'approved', author: '이준혁', dept: '개발팀', amount: null, createdAt: '2026-02-27', dueDate: '2026-02-28', urgent: false },
    { id: 'AP-2026-0838', title: '직원 역량교육 외부강사 섭외 품의', type: '지출품의서', status: 'approved', author: '김나연', dept: '인사팀', amount: '1,800,000원', createdAt: '2026-02-25', dueDate: '2026-02-26', urgent: false }
  ],

  // =========================================================
  // 결재 문서 상세 (AP-2026-0891)
  // =========================================================
  approvalDetail: {
    id: 'AP-2026-0891',
    title: '2026년 상반기 교육훈련비 지출 품의',
    type: '지출품의서',
    status: 'pending',
    author: { name: '김수진', dept: '인사팀', position: '팀장', avatar: '김수' },
    createdAt: '2026-03-06 14:23',
    amount: '3,200,000원',
    purpose: '2026년 상반기 직원 역량 강화를 위한 외부 교육 프로그램(AI/머신러닝, 클라우드 아키텍처, 프로젝트 관리) 수강비 지원 목적',
    content: '다음과 같이 교육훈련비 지출을 품의하오니 결재하여 주시기 바랍니다.\n\n1. 교육명: 2026년 상반기 역량강화 교육\n2. 대상: 개발팀, 인프라팀 각 3명 (총 6명)\n3. 교육비: 1인당 530,000원 × 6명 = 3,180,000원\n4. 부대비용: 교재비 20,000원\n5. 합계: 3,200,000원',
    attachments: [
      { name: '교육훈련비_품의서_v1.docx', size: '45KB' },
      { name: '교육프로그램_안내서.pdf', size: '2.1MB' }
    ],
    approvalLine: [
      { name: '김수진', role: '기안', dept: '인사팀', status: 'completed', date: '2026-03-06 14:23', avatar: '김수' },
      { name: '이준혁', role: '검토', dept: '개발팀', status: 'current', date: null, avatar: '이준' },
      { name: '박태준', role: '승인', dept: '본부장', status: 'pending', date: null, avatar: '박태' },
      { name: '최병철', role: '최종승인', dept: 'CEO', status: 'pending', date: null, avatar: '최병' }
    ],
    history: [
      { actor: '김수진', action: '기안', date: '2026-03-06 14:23', comment: '상반기 역량교육 예산 품의 요청드립니다.' },
      { actor: '시스템', action: '자동결재요청', date: '2026-03-06 14:24', comment: '이준혁 검토자에게 결재 요청됨' }
    ]
  },

  // =========================================================
  // 내할일 (칸반)
  // =========================================================
  todos: {
    todo: [
      { id: 'T-0041', title: 'KLIC 플랫폼 API 명세서 리뷰', priority: 'high', due: '2026-03-10', tags: ['개발', 'API'], assignee: '이준혁' },
      { id: 'T-0039', title: '3월 2주차 스프린트 계획 수립', priority: 'medium', due: '2026-03-09', tags: ['기획'], assignee: '이준혁' },
      { id: 'T-0038', title: '신규 팀원 온보딩 가이드 작성', priority: 'low', due: '2026-03-14', tags: ['문서'], assignee: '이준혁' }
    ],
    inprogress: [
      { id: 'T-0037', title: '인트라넷 대시보드 프로토타입 개발', priority: 'high', due: '2026-03-07', tags: ['개발', '디자인'], assignee: '이준혁' },
      { id: 'T-0035', title: '서버 성능 모니터링 대시보드 설계', priority: 'high', due: '2026-03-08', tags: ['인프라'], assignee: '이준혁' },
      { id: 'T-0033', title: 'Figma 디자인 시스템 컴포넌트 정리', priority: 'medium', due: '2026-03-11', tags: ['디자인'], assignee: '이준혁' }
    ],
    review: [
      { id: 'T-0031', title: '전자결재 시스템 배포 계획서 작성', priority: 'high', due: '2026-03-07', tags: ['문서'], assignee: '이준혁' },
      { id: 'T-0029', title: 'Q1 기술 부채 현황 분석 보고서', priority: 'medium', due: '2026-03-12', tags: ['분석'], assignee: '이준혁' }
    ],
    done: [
      { id: 'T-0028', title: '코드 리뷰 가이드라인 업데이트', priority: 'low', due: '2026-03-05', tags: ['문서'], assignee: '이준혁' },
      { id: 'T-0027', title: '2월 기술 스택 점검 완료', priority: 'medium', due: '2026-03-04', tags: ['관리'], assignee: '이준혁' },
      { id: 'T-0026', title: 'Jenkins CI/CD 파이프라인 개선', priority: 'high', due: '2026-03-03', tags: ['인프라', '개발'], assignee: '이준혁' }
    ]
  },

  // =========================================================
  // 업무일지 목록
  // =========================================================
  workLogs: [
    { id: 'WL-2026-0312', date: '2026-03-06', title: '인트라넷 프로토타입 개발 1일차', author: '이준혁', dept: '개발팀', status: 'submitted', workHours: 8, summary: '레이아웃 구조 설계 및 컴포넌트 정의 완료' },
    { id: 'WL-2026-0301', date: '2026-03-05', title: '스프린트 플래닝 및 API 설계 회의', author: '이준혁', dept: '개발팀', status: 'submitted', workHours: 7.5, summary: '3월 2주차 스프린트 목표 설정, 총 12개 태스크 배분' },
    { id: 'WL-2026-0289', date: '2026-03-04', title: '전자결재 모듈 QA 테스트', author: '이준혁', dept: '개발팀', status: 'approved', workHours: 8, summary: '결재 플로우 38개 케이스 테스트 완료, 버그 3건 발견' },
    { id: 'WL-2026-0278', date: '2026-03-03', title: 'DB 성능 최적화 작업', author: '이준혁', dept: '개발팀', status: 'approved', workHours: 9, summary: '쿼리 최적화 완료, 응답시간 340ms → 89ms 개선' },
    { id: 'WL-2026-0265', date: '2026-02-28', title: '2월 업무 성과 정리 및 보고서 작성', author: '이준혁', dept: '개발팀', status: 'approved', workHours: 7, summary: '2월 완료 태스크 23건, KR 달성율 91%' },
    { id: 'WL-2026-0253', date: '2026-02-27', title: '신규 인프라 마이그레이션 계획 검토', author: '이준혁', dept: '개발팀', status: 'approved', workHours: 8, summary: 'AWS ECS 전환 계획 검토 및 비용 산출' },
    { id: 'WL-2026-0241', date: '2026-02-26', title: '팀 코드 리뷰 세션 진행', author: '이준혁', dept: '개발팀', status: 'draft', workHours: 6.5, summary: 'PR 12건 리뷰, 개선 의견 38개 제시' }
  ],

  // =========================================================
  // 업무현황 (팀/전사)
  // =========================================================
  teamStatus: [
    { name: '이준혁', position: '책임', dept: '플랫폼개발팀', status: 'working', completedTasks: 12, totalTasks: 19, logSubmitted: true, onLeave: false },
    { name: '김나연', position: '선임', dept: '플랫폼개발팀', status: 'meeting', completedTasks: 9, totalTasks: 14, logSubmitted: true, onLeave: false },
    { name: '박성훈', position: '선임', dept: '플랫폼개발팀', status: 'working', completedTasks: 11, totalTasks: 16, logSubmitted: false, onLeave: false },
    { name: '서지연', position: '주임', dept: '플랫폼개발팀', status: 'working', completedTasks: 7, totalTasks: 12, logSubmitted: true, onLeave: false },
    { name: '윤민호', position: '사원', dept: '플랫폼개발팀', status: 'remote', completedTasks: 5, totalTasks: 9, logSubmitted: false, onLeave: false },
    { name: '최지현', position: '선임', dept: '인프라팀', status: 'working', completedTasks: 8, totalTasks: 11, logSubmitted: true, onLeave: false },
    { name: '정우진', position: '주임', dept: '인프라팀', status: 'vacation', completedTasks: 0, totalTasks: 0, logSubmitted: false, onLeave: true },
    { name: '한지수', position: '선임', dept: 'QA팀', status: 'working', completedTasks: 15, totalTasks: 20, logSubmitted: true, onLeave: false }
  ],

  // =========================================================
  // 프로젝트 포트폴리오
  // =========================================================
  projects: [
    { id: 'PJ-2026-001', name: 'KLIC 플랫폼 고도화 2단계', client: '한국인터넷진흥원', status: 'active', progress: 72, startDate: '2026-01-06', endDate: '2026-06-30', budget: '280,000,000원', pm: '이준혁', members: ['이준', '김나', '박성', '서지', '윤민'], risk: 'medium', color: '#4F46E5' },
    { id: 'PJ-2026-002', name: '공공기관 SSO 연동 시스템', client: '행정안전부', status: 'active', progress: 45, startDate: '2026-02-03', endDate: '2026-08-29', budget: '150,000,000원', pm: '박민수', members: ['박민', '최지', '한지'], risk: 'high', color: '#EA580C' },
    { id: 'PJ-2026-003', name: '스마트시티 데이터 플랫폼', client: '세종시청', status: 'active', progress: 91, startDate: '2025-09-01', endDate: '2026-03-31', budget: '320,000,000원', pm: '정다은', members: ['정다', '오세', '이지'], risk: 'low', color: '#059669' },
    { id: 'PJ-2026-004', name: '차세대 인사정보 시스템', client: '내부 프로젝트', status: 'planning', progress: 12, startDate: '2026-04-01', endDate: '2026-12-31', budget: '480,000,000원', pm: '김수진', members: ['김수', '서지', '윤민'], risk: 'medium', color: '#0EA5E9' },
    { id: 'PJ-2025-087', name: '전자결재 모바일 앱 개발', client: '내부 프로젝트', status: 'completed', progress: 100, startDate: '2025-07-01', endDate: '2026-01-31', budget: '95,000,000원', pm: '이준혁', members: ['이준', '김나'], risk: 'low', color: '#6B7280' },
    { id: 'PJ-2026-005', name: '보안 취약점 진단 시스템', client: '금융보안원', status: 'active', progress: 33, startDate: '2026-02-17', endDate: '2026-07-31', budget: '75,000,000원', pm: '최지현', members: ['최지', '박성'], risk: 'high', color: '#DC2626' }
  ],

  // =========================================================
  // 조직도 구성원
  // =========================================================
  orgMembers: [
    { id: 'M-001', name: '최병철', position: 'CEO', dept: '경영', team: '경영진', email: 'bc.choi@techcorp.co.kr', phone: '010-****-0001', avatar: '최병', joinDate: '2018-03-01', skills: ['경영', '전략'], projects: 3, taskRate: 95 },
    { id: 'M-010', name: '박태준', position: '본부장', dept: '기술본부', team: '경영진', email: 'tj.park@techcorp.co.kr', phone: '010-****-1010', avatar: '박태', joinDate: '2019-06-01', skills: ['아키텍처', '기술전략'], projects: 5, taskRate: 88 },
    { id: 'M-042', name: '이준혁', position: '책임', dept: '개발팀', team: '플랫폼개발팀', email: 'jh.lee@techcorp.co.kr', phone: '010-****-2847', avatar: '이준', joinDate: '2021-03-15', skills: ['React', 'Node.js', 'AWS'], projects: 2, taskRate: 78 },
    { id: 'M-043', name: '김나연', position: '선임', dept: '개발팀', team: '플랫폼개발팀', email: 'ny.kim@techcorp.co.kr', phone: '010-****-3341', avatar: '김나', joinDate: '2022-07-04', skills: ['Vue.js', 'Python'], projects: 2, taskRate: 82 },
    { id: 'M-044', name: '박성훈', position: '선임', dept: '개발팀', team: '플랫폼개발팀', email: 'sh.park@techcorp.co.kr', phone: '010-****-4412', avatar: '박성', joinDate: '2022-01-10', skills: ['Java', 'Spring'], projects: 1, taskRate: 75 },
    { id: 'M-055', name: '최지현', position: '선임', dept: '인프라팀', team: '클라우드인프라팀', email: 'jh.choi@techcorp.co.kr', phone: '010-****-5521', avatar: '최지', joinDate: '2020-09-01', skills: ['AWS', 'Terraform', 'K8s'], projects: 2, taskRate: 91 }
  ],

  // =========================================================
  // 메신저 채팅
  // =========================================================
  chatRooms: [
    { id: 'CR-001', name: '플랫폼개발팀', type: 'group', lastMsg: '이준혁: 금일 배포 예정입니다', lastTime: '09:47', unread: 3, members: 6 },
    { id: 'CR-002', name: '박민수', type: 'direct', lastMsg: '결재 부탁드립니다!', lastTime: '09:32', unread: 1, members: 2 },
    { id: 'CR-003', name: 'KLIC 프로젝트', type: 'project', lastMsg: '김나연: QA 결과 공유드렸습니다', lastTime: '어제', unread: 0, members: 8 },
    { id: 'CR-004', name: '김수진', type: 'direct', lastMsg: '교육비 품의 검토 부탁드려요', lastTime: '어제', unread: 1, members: 2 },
    { id: 'CR-005', name: '전사공지', type: 'announce', lastMsg: '3월 전사 워크샵 일정 안내', lastTime: '2일 전', unread: 0, members: 87 },
    { id: 'CR-006', name: '인프라팀', type: 'group', lastMsg: '최지현: 서버 점검 완료', lastTime: '3일 전', unread: 0, members: 5 }
  ],

  chatMessages: [
    { id: 'MSG-001', sender: '박민수', avatar: '박민', time: '09:28', content: '이준혁 책임님, AWS 인프라 증설 건 결재 올렸습니다. 확인 부탁드립니다!', mine: false },
    { id: 'MSG-002', sender: '이준혁', avatar: '이준', time: '09:32', content: '네, 확인했습니다. 오후에 검토 후 결재 처리할게요.', mine: true },
    { id: 'MSG-003', sender: '박민수', avatar: '박민', time: '09:33', content: '감사합니다! 이번 주 안으로 처리되면 다음 주 월요일부터 증설 작업 시작할 수 있을 것 같습니다.', mine: false },
    { id: 'MSG-004', sender: '박민수', avatar: '박민', time: '09:34', content: '혹시 추가 자료 필요하시면 말씀해주세요 🙏', mine: false },
    { id: 'MSG-005', sender: '이준혁', avatar: '이준', time: '09:47', content: '알겠습니다. 비용 산출 근거 자료도 첨부해 주시겠어요?', mine: true }
  ],

  // =========================================================
  // 캘린더 이벤트 (2026년 3월)
  // =========================================================
  calendarEvents: [
    { id: 'EV-001', title: '스프린트 플래닝', date: '2026-03-09', time: '10:00', type: 'primary', location: '2층 세미나실' },
    { id: 'EV-002', title: '전사 타운홀 미팅', date: '2026-03-11', time: '14:00', type: 'warning', location: '본관 대강당' },
    { id: 'EV-003', title: 'KLIC 프로젝트 중간보고', date: '2026-03-13', time: '11:00', type: 'secondary', location: '화상회의' },
    { id: 'EV-004', title: '스프린트 리뷰', date: '2026-03-20', time: '15:00', type: 'primary', location: '3층 회의실' },
    { id: 'EV-005', title: '1:1 미팅 (박태준 본부장)', date: '2026-03-07', time: '09:00', type: 'primary', location: '임원실' },
    { id: 'EV-006', title: '기술 세미나 (AI/LLM)', date: '2026-03-14', time: '16:00', type: 'secondary', location: '2층 세미나실' },
    { id: 'EV-007', title: '계약 만료 예정 (J사)', date: '2026-03-31', time: null, type: 'warning', location: null }
  ],

  // =========================================================
  // 드라이브 파일/폴더
  // =========================================================
  driveFiles: [
    { id: 'F-001', name: '프로젝트 문서', type: 'folder', size: null, modified: '2026-03-06', icon: 'ri-folder-line', color: '#4F46E5' },
    { id: 'F-002', name: '회의록', type: 'folder', size: null, modified: '2026-03-05', icon: 'ri-folder-line', color: '#0EA5E9' },
    { id: 'F-003', name: '계약서 보관함', type: 'folder', size: null, modified: '2026-03-01', icon: 'ri-folder-line', color: '#EA580C' },
    { id: 'F-004', name: '2026 전사전략.pptx', type: 'pptx', size: '8.4MB', modified: '2026-03-04', icon: 'ri-slideshow-line', color: '#EA580C' },
    { id: 'F-005', name: '개발팀_역할분담표.xlsx', type: 'xlsx', size: '245KB', modified: '2026-03-06', icon: 'ri-table-2', color: '#059669' },
    { id: 'F-006', name: 'KLIC_API_명세서_v3.2.pdf', type: 'pdf', size: '1.8MB', modified: '2026-03-05', icon: 'ri-file-pdf-line', color: '#DC2626' },
    { id: 'F-007', name: '인트라넷_UI_가이드.figma', type: 'figma', size: '12.1MB', modified: '2026-03-06', icon: 'ri-pencil-ruler-2-line', color: '#7C3AED' },
    { id: 'F-008', name: '기술검토_보고서_2026Q1.docx', type: 'docx', size: '892KB', modified: '2026-03-03', icon: 'ri-file-word-line', color: '#2563EB' },
    { id: 'F-009', name: '팀_온보딩_가이드_v2.pdf', type: 'pdf', size: '3.2MB', modified: '2026-02-28', icon: 'ri-file-pdf-line', color: '#DC2626' }
  ],

  // =========================================================
  // 계약내역
  // =========================================================
  contracts: [
    { id: 'CT-2026-001', title: 'KLIC 플랫폼 고도화 2단계 용역', client: '한국인터넷진흥원', amount: '280,000,000원', startDate: '2026-01-06', endDate: '2026-06-30', status: 'active', manager: '이준혁', daysLeft: 115 },
    { id: 'CT-2026-002', title: '공공기관 SSO 연동 개발 용역', client: '행정안전부', amount: '150,000,000원', startDate: '2026-02-03', endDate: '2026-08-29', status: 'active', manager: '박민수', daysLeft: 175 },
    { id: 'CT-2026-003', title: '스마트시티 데이터 플랫폼 구축', client: '세종시청', amount: '320,000,000원', startDate: '2025-09-01', endDate: '2026-03-31', status: 'expiring', manager: '정다은', daysLeft: 24 },
    { id: 'CT-2025-087', title: 'AWS 클라우드 운영 유지보수', client: 'Amazon Web Services', amount: '36,000,000원', startDate: '2025-04-01', endDate: '2026-03-31', status: 'expiring', manager: '최지현', daysLeft: 24 },
    { id: 'CT-2026-004', title: '보안 취약점 진단 서비스', client: '금융보안원', amount: '75,000,000원', startDate: '2026-02-17', endDate: '2026-07-31', status: 'active', manager: '최지현', daysLeft: 146 },
    { id: 'CT-2025-071', title: '사무용 SW 라이선스 갱신', client: '마이크로소프트코리아', amount: '12,400,000원', startDate: '2025-04-01', endDate: '2026-03-31', status: 'expiring', manager: '오세훈', daysLeft: 24 }
  ],

  // =========================================================
  // 경영 대시보드 KPI
  // =========================================================
  managementKpi: {
    revenue: { value: '1,847,000,000원', trend: '+12.3%', direction: 'up' },
    newContracts: { value: '6건', trend: '+2건', direction: 'up' },
    employeeCount: { value: '87명', trend: '+3명', direction: 'up' },
    projectProfitRate: { value: '23.4%', trend: '-1.2%p', direction: 'down' },
    avgProjectProgress: { value: '58.8%', trend: null, direction: 'neutral' },
    pendingPayments: { value: '340,000,000원', trend: null, direction: 'neutral' }
  },

  // =========================================================
  // 이슈트래커
  // =========================================================
  issues: [
    { id: 'IS-2026-0234', title: '결재 문서 PDF 변환 시 한글 폰트 깨짐', project: 'KLIC 플랫폼', type: 'bug', priority: 'high', status: 'in_progress', assignee: '이준혁', createdAt: '2026-03-05', dueDate: '2026-03-08' },
    { id: 'IS-2026-0231', title: '모바일 앱 푸시 알림 미수신 (iOS 17.3+)', project: '전자결재 앱', type: 'bug', priority: 'critical', status: 'open', assignee: '박성훈', createdAt: '2026-03-04', dueDate: '2026-03-07' },
    { id: 'IS-2026-0228', title: '다크모드 전환 시 일부 컴포넌트 색상 미반영', project: 'KLIC 플랫폼', type: 'bug', priority: 'medium', status: 'in_progress', assignee: '김나연', createdAt: '2026-03-03', dueDate: '2026-03-10' },
    { id: 'IS-2026-0225', title: '대용량 파일(100MB+) 업로드 타임아웃', project: 'KLIC 플랫폼', type: 'bug', priority: 'high', status: 'open', assignee: '최지현', createdAt: '2026-03-02', dueDate: '2026-03-09' },
    { id: 'IS-2026-0221', title: '로그인 세션 만료 후 리다이렉트 무한루프', project: 'SSO 연동', type: 'bug', priority: 'critical', status: 'resolved', assignee: '이준혁', createdAt: '2026-02-28', dueDate: '2026-03-01' },
    { id: 'IS-2026-0218', title: '데이터 테이블 엑셀 내보내기 기능 요청', project: 'KLIC 플랫폼', type: 'feature', priority: 'medium', status: 'open', assignee: '서지연', createdAt: '2026-02-27', dueDate: '2026-03-20' },
    { id: 'IS-2026-0215', title: '조직도 구성원 검색 속도 개선 요청', project: 'KLIC 플랫폼', type: 'improvement', priority: 'low', status: 'open', assignee: '윤민호', createdAt: '2026-02-25', dueDate: '2026-03-25' }
  ],

  // =========================================================
  // 화상회의
  // =========================================================
  videoMeetings: [
    { id: 'VC-2026-0124', title: 'KLIC 프로젝트 중간보고', organizer: '정다은', time: '2026-03-13 11:00', duration: 60, participants: 8, status: 'scheduled', link: '#' },
    { id: 'VC-2026-0123', title: '스프린트 플래닝 (3월 2주차)', organizer: '이준혁', time: '2026-03-09 10:00', duration: 90, participants: 6, status: 'scheduled', link: '#' },
    { id: 'VC-2026-0122', title: 'AWS 아키텍처 리뷰', organizer: '박민수', time: '2026-03-07 14:00', duration: 60, participants: 4, status: 'today', link: '#' },
    { id: 'VC-2026-0120', title: '전사 타운홀 미팅', organizer: '최병철', time: '2026-03-11 14:00', duration: 120, participants: 87, status: 'scheduled', link: '#' },
    { id: 'VC-2026-0118', title: '신규 계약 킥오프 미팅', organizer: '박태준', time: '2026-03-05 10:00', duration: 60, participants: 10, status: 'ended', link: null },
    { id: 'VC-2026-0115', title: '기술 세미나: AI/LLM 활용 방안', organizer: '김나연', time: '2026-03-14 16:00', duration: 90, participants: 25, status: 'scheduled', link: '#' }
  ],

  // =========================================================
  // 게시판
  // =========================================================
  boards: [
    { id: 'BB-notice', name: '공지사항', icon: 'ri-notification-3-line', posts: 24, unread: 3, description: '전사 공지 및 중요 안내사항' },
    { id: 'BB-tech', name: '기술공유', icon: 'ri-code-s-slash-line', posts: 187, unread: 0, description: '기술 아티클, 개발 팁 공유' },
    { id: 'BB-free', name: '자유게시판', icon: 'ri-chat-smile-3-line', posts: 312, unread: 5, description: '일상, 맛집, 소모임 등 자유로운 소통' },
    { id: 'BB-hr', name: '인사공지', icon: 'ri-user-settings-line', posts: 18, unread: 1, description: '인사발령, 채용공고, 복지 안내' },
    { id: 'BB-qna', name: 'Q&A', icon: 'ri-question-answer-line', posts: 94, unread: 0, description: '업무 관련 질문과 답변' },
    { id: 'BB-idea', name: '아이디어 제안', icon: 'ri-lightbulb-line', posts: 43, unread: 0, description: '서비스 및 업무 개선 제안' }
  ],

  // =========================================================
  // 감사 로그
  // =========================================================
  auditLogs: [
    { timestamp: '2026-03-06 14:23:41', user: '김수진', action: '결재문서 생성', target: 'AP-2026-0891', ip: '10.0.2.47', result: 'success' },
    { timestamp: '2026-03-06 14:15:22', user: '이준혁', action: '결재문서 조회', target: 'AP-2026-0887', ip: '10.0.2.42', result: 'success' },
    { timestamp: '2026-03-06 13:58:03', user: '박민수', action: '결재문서 생성', target: 'AP-2026-0887', ip: '10.0.3.11', result: 'success' },
    { timestamp: '2026-03-06 11:32:17', user: '시스템', action: '자동 알림 발송', target: 'AP-2026-0885', ip: '127.0.0.1', result: 'success' },
    { timestamp: '2026-03-06 10:44:55', user: '오세훈', action: '결재 승인', target: 'AP-2026-0872', ip: '10.0.1.23', result: 'success' },
    { timestamp: '2026-03-06 09:18:30', user: '최현아', action: '결재문서 반려', target: 'AP-2026-0853', ip: '10.0.2.31', result: 'success' },
    { timestamp: '2026-03-05 17:42:10', user: '이준혁', action: '로그인', target: 'SYSTEM', ip: '10.0.2.42', result: 'success' },
    { timestamp: '2026-03-05 17:41:55', user: '알수없음', action: '로그인 시도', target: 'SYSTEM', ip: '203.241.78.12', result: 'fail' }
  ],

  // =========================================================
  // 알림 목록
  // =========================================================
  notifications: [
    { id: 'NF-001', type: 'approval', title: '결재 요청이 도착했습니다', desc: '김수진 팀장 - 2026년 상반기 교육훈련비 지출 품의', time: '방금 전', read: false, icon: 'ri-file-check-line', iconColor: 'var(--color-primary)' },
    { id: 'NF-002', type: 'message', title: '새 메시지 12개', desc: '플랫폼개발팀 채팅방에서 새 메시지가 있습니다', time: '9분 전', read: false, icon: 'ri-chat-1-line', iconColor: 'var(--color-secondary)' },
    { id: 'NF-003', type: 'project', title: '프로젝트 마감 임박', desc: 'KLIC 플랫폼 고도화 2단계 - D-24', time: '1시간 전', read: false, icon: 'ri-alarm-warning-line', iconColor: 'var(--color-warning)' },
    { id: 'NF-004', type: 'contract', title: '계약 만료 예정 알림', desc: 'AWS 클라우드 운영 유지보수 계약 - 3월 31일 만료', time: '2시간 전', read: false, icon: 'ri-file-paper-2-line', iconColor: 'var(--color-error)' },
    { id: 'NF-005', type: 'approval', title: '결재 완료', desc: 'KLIC 2단계 마일스톤 결과 보고서가 승인되었습니다', time: '어제', read: true, icon: 'ri-check-double-line', iconColor: 'var(--color-success)' },
    { id: 'NF-006', type: 'system', title: '시스템 정기 점검 안내', desc: '3월 8일(일) 02:00~06:00 시스템 정기 점검', time: '2일 전', read: true, icon: 'ri-settings-4-line', iconColor: 'var(--color-text-muted)' },
    { id: 'NF-007', type: 'hr', title: '인사이동 공지', desc: '2026년 3월 인사이동 내역이 공지되었습니다', time: '3일 전', read: true, icon: 'ri-user-settings-line', iconColor: 'var(--color-info)' }
  ]
};

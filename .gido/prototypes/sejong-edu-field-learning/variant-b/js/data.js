/* data.js - Mock data (realistic Korean) */
'use strict';

const AppData = {

  /* ===== KPI Counts ===== */
  kpi: {
    pending:   23,
    active:    11,
    done:      187,
    rejected:  8
  },

  /* ===== Module summary for dashboard ===== */
  moduleSummary: [
    { id: 'aft',   label: '방과후 강사',    icon: 'ri-music-line',          color: 'emerald', count: 3,  unit: '심사대기',  sub: '전체 12명 등록' },
    { id: 'tr',    label: '수학여행',        icon: 'ri-bus-line',            color: 'amber',   count: 2,  unit: '처리중',    sub: '접수 5건' },
    { id: 'eq',    label: '교구·악기 대여',  icon: 'ri-music-2-line',        color: 'info',    count: 5,  unit: '승인대기',  sub: '재고 3건 부족' },
    { id: 'care',  label: '돌봄교실',        icon: 'ri-home-heart-line',     color: 'violet',  count: 12, unit: '금주 예약', sub: '만석 2일' },
    { id: 'ft',    label: '현장체험학습',    icon: 'ri-map-2-line',          color: 'emerald', count: 1,  unit: '배정 필요', sub: '3월 신청 4건' },
    { id: 'admin', label: '권한 요청',       icon: 'ri-shield-user-line',    color: 'danger',  count: 2,  unit: '승인대기',  sub: '신규 가입 2명' }
  ],

  /* ===== Deadline items ===== */
  deadlines: [
    { module: '방과후 강사', title: '이지은 강사 심사',      due: '2026-03-07', status: 'pending', daysLeft: 1 },
    { module: '수학여행',    title: '세종고등학교 컨설팅',   due: '2026-03-08', status: 'active',  daysLeft: 2 },
    { module: '교구 대여',   title: '칼림바 15대 대여 승인', due: '2026-03-10', status: 'pending', daysLeft: 4 },
    { module: '현장체험',    title: '한솔중학교 안전배정',   due: '2026-03-11', status: 'pending', daysLeft: 5 },
    { module: '돌봄교실',    title: '불가기간 3월 17일 설정',due: '2026-03-12', status: 'draft',   daysLeft: 6 },
    { module: '방과후 강사', title: '박준서 강사 보완요청',   due: '2026-03-13', status: 'active',  daysLeft: 7 },
    { module: '수학여행',    title: '대전중학교 배정 확정',   due: '2026-03-13', status: 'active',  daysLeft: 7 }
  ],

  /* ===== After-school Instructors ===== */
  instructors: [
    {
      id: 'INS-001', name: '이지은', field: '바이올린', phone: '010-****-3214',
      email: 'ji***@naver.com', status: 'pending', registeredAt: '2026-02-20',
      program: '클래식 바이올린 기초 - 초등 3~6학년 대상, 주 2회',
      career: '세종시립오케스트라 단원 8년, 세종예술고 강사 3년',
      education: '한국예술종합학교 음악원 기악과 졸업',
      files: [
        { name: '경력증명서.pdf', size: '142 KB', date: '2026-02-20' },
        { name: '자격증_바이올린.jpg', size: '320 KB', date: '2026-02-20' },
        { name: '강의계획서.hwp', size: '58 KB', date: '2026-02-21' }
      ],
      history: [
        { step: '신청 접수',  date: '2026-02-20 14:32', actor: '이지은 (본인)',     desc: '온라인 신청서 제출 완료', status: 'done' },
        { step: '서류 검토',  date: '2026-02-21 09:15', actor: '담당자 김현수',     desc: '서류 이상 없음, 심사 단계 진행', status: 'done' },
        { step: '심사 대기',  date: '2026-02-21 09:16', actor: '시스템',            desc: '심사위원 배정 대기 중', status: 'active' }
      ]
    },
    {
      id: 'INS-002', name: '박준서', field: '드럼·타악기', phone: '010-****-8823',
      email: 'ps***@gmail.com', status: 'active', registeredAt: '2026-02-18',
      program: '퍼커션 앙상블 - 중등 1~2학년, 주 1회 90분',
      career: '재즈클럽 전속 연주자 5년, 시민음악학교 강사 4년',
      education: '연세대학교 음악대학 타악과 졸업',
      files: [
        { name: '경력증명서.pdf', size: '98 KB', date: '2026-02-18' },
        { name: '추천서_시민음악학교.pdf', size: '210 KB', date: '2026-02-18' }
      ],
      history: [
        { step: '신청 접수', date: '2026-02-18 11:00', actor: '박준서 (본인)', desc: '신청서 제출', status: 'done' },
        { step: '보완 요청', date: '2026-02-19 15:30', actor: '담당자 이서연', desc: '자격증 사본 추가 제출 요청', status: 'active' }
      ]
    },
    {
      id: 'INS-003', name: '최수연', field: '피아노', phone: '010-****-5567',
      email: 'sy***@kakao.com', status: 'done', registeredAt: '2026-02-10',
      program: '피아노 앙상블 A~C 반 편성, 주 2회',
      career: '피아노 개인 레슨 10년, 방과후 강사 경력 6년',
      education: '서울대학교 음악대학 기악과 졸업',
      files: [
        { name: '경력증명서.pdf', size: '175 KB', date: '2026-02-10' },
        { name: '자격증.jpg', size: '290 KB', date: '2026-02-10' }
      ],
      history: [
        { step: '신청 접수', date: '2026-02-10 09:20', actor: '최수연 (본인)', desc: '신청서 제출', status: 'done' },
        { step: '심사 완료', date: '2026-02-12 14:00', actor: '담당자 김현수', desc: '심사 통과, 최종 승인', status: 'done' }
      ]
    },
    {
      id: 'INS-004', name: '강민호', field: '기타·우쿨렐레', phone: '010-****-2291',
      email: 'km***@naver.com', status: 'rejected', registeredAt: '2026-02-05',
      program: '통기타 기초반 - 초등 4~6학년',
      career: '개인 스튜디오 운영 3년',
      education: '홍익대학교 음악학부 실용음악과 졸업',
      files: [
        { name: '경력증명서.pdf', size: '62 KB', date: '2026-02-05' }
      ],
      history: [
        { step: '신청 접수', date: '2026-02-05 16:40', actor: '강민호 (본인)', desc: '신청서 제출', status: 'done' },
        { step: '서류 반려', date: '2026-02-07 10:30', actor: '담당자 이서연', desc: '지도사 자격증 미첨부, 반려 처리', status: 'rejected' }
      ]
    },
    {
      id: 'INS-005', name: '윤서희', field: '플루트', phone: '010-****-7743',
      email: 'sh***@naver.com', status: 'pending', registeredAt: '2026-02-25',
      program: '플루트 앙상블 - 초등 5~6학년',
      career: '세종필하모닉 플루트 수석 4년',
      education: '이화여자대학교 음악대학 관악과 졸업',
      files: [
        { name: '경력증명서.pdf', size: '130 KB', date: '2026-02-25' },
        { name: '자격증.pdf', size: '88 KB', date: '2026-02-25' }
      ],
      history: [
        { step: '신청 접수', date: '2026-02-25 13:55', actor: '윤서희 (본인)', desc: '신청서 제출', status: 'done' }
      ]
    },
    {
      id: 'INS-006', name: '정태양', field: '첼로', phone: '010-****-9980',
      email: 'ty***@gmail.com', status: 'pending', registeredAt: '2026-02-27',
      program: '첼로 기초~중급반 - 주 1회',
      career: '오케스트라 단원 6년, 방과후 강사 2년',
      education: '한양대학교 음악대학 기악과 졸업',
      files: [
        { name: '경력증명서.pdf', size: '110 KB', date: '2026-02-27' }
      ],
      history: [
        { step: '신청 접수', date: '2026-02-27 10:20', actor: '정태양 (본인)', desc: '신청서 제출', status: 'done' }
      ]
    }
  ],

  /* ===== Field Trip Applications ===== */
  fieldTrips: [
    {
      id: 'FT-001', school: '한솔중학교', grade: '2학년', students: 120,
      destination: '국립생태원 (서천)', date: '2026-03-25',
      status: 'pending', safetyCount: 0, submitted: '2026-02-28'
    },
    {
      id: 'FT-002', school: '세종고등학교', grade: '1학년', students: 88,
      destination: '경복궁·국립중앙박물관', date: '2026-03-28',
      status: 'active', safetyCount: 2, submitted: '2026-02-26'
    },
    {
      id: 'FT-003', school: '보람초등학교', grade: '6학년', students: 64,
      destination: '서울 과학관·국립어린이박물관', date: '2026-04-01',
      status: 'done', safetyCount: 2, submitted: '2026-02-20'
    },
    {
      id: 'FT-004', school: '대평초등학교', grade: '5학년', students: 72,
      destination: '공주 무령왕릉·국립공주박물관', date: '2026-04-05',
      status: 'pending', safetyCount: 0, submitted: '2026-03-01'
    }
  ],

  /* ===== Safety Staff ===== */
  safetyStaff: [
    { id: 'SS-001', name: '오진현', cert: '응급구조사 1급', career: '7년', availableDates: '월~금', status: 'assigned', assignedTo: 'FT-002' },
    { id: 'SS-002', name: '류미선', cert: '안전관리자 2급', career: '5년', availableDates: '전체', status: 'assigned', assignedTo: 'FT-002' },
    { id: 'SS-003', name: '채현우', cert: '응급구조사 2급', career: '3년', availableDates: '화~토', status: 'available', assignedTo: null },
    { id: 'SS-004', name: '신민준', cert: '안전관리자 1급', career: '9년', availableDates: '전체', status: 'available', assignedTo: null },
    { id: 'SS-005', name: '한서연', cert: '안전교육사', career: '4년', availableDates: '월·수·금', status: 'available', assignedTo: null }
  ],

  /* ===== School Trip Kanban ===== */
  schoolTrips: {
    접수: [
      { id: 'TR-005', school: '반곡중학교',   dest: '경주 불국사', dateRange: '2026-04-20~22', manager: '김현수' },
      { id: 'TR-006', school: '아름초등학교',  dest: '제주도',     dateRange: '2026-05-08~10', manager: '이서연' }
    ],
    배정: [
      { id: 'TR-003', school: '도담중학교',   dest: '전주 한옥마을', dateRange: '2026-04-07~08', manager: '박지민' },
      { id: 'TR-004', school: '새롬고등학교', dest: '부산 해양투어', dateRange: '2026-04-14~15', manager: '김현수' }
    ],
    컨설팅: [
      { id: 'TR-001', school: '세종고등학교', dest: '경주 수학여행', dateRange: '2026-04-01~03', manager: '이서연' },
      { id: 'TR-002', school: '대전중학교',   dest: '서울 역사탐방', dateRange: '2026-04-05~06', manager: '박지민' }
    ],
    완료: [
      { id: 'TR-007', school: '한솔고등학교', dest: '강원도 생태체험', dateRange: '2026-03-15~17', manager: '이서연' }
    ]
  },

  /* ===== Equipment Stock ===== */
  equipmentStock: [
    { id: 'EQ-001', name: '칼림바',     icon: 'ri-music-2-line', total: 30, available: 22, rented: 8,  unit: '대' },
    { id: 'EQ-002', name: '우쿨렐레',   icon: 'ri-guitar-line',  total: 20, available: 5,  rented: 15, unit: '대' },
    { id: 'EQ-003', name: '젬베드럼',   icon: 'ri-drum-line',    total: 15, available: 0,  rented: 15, unit: '대' },
    { id: 'EQ-004', name: '리코더',     icon: 'ri-music-line',   total: 50, available: 38, rented: 12, unit: '개' },
    { id: 'EQ-005', name: '탬버린',     icon: 'ri-music-line',   total: 25, available: 18, rented: 7,  unit: '개' },
    { id: 'EQ-006', name: '헬리콘',     icon: 'ri-music-line',   total: 8,  available: 6,  rented: 2,  unit: '대' },
    { id: 'EQ-007', name: '실로폰',     icon: 'ri-music-line',   total: 12, available: 9,  rented: 3,  unit: '대' },
    { id: 'EQ-008', name: '핸드벨세트', icon: 'ri-music-line',   total: 10, available: 3,  rented: 7,  unit: '세트' }
  ],

  /* ===== Equipment Rental Approvals ===== */
  equipmentRentals: [
    { id: 'RNT-001', school: '한솔중학교',  item: '칼림바',     qty: 15, startDate: '2026-03-10', endDate: '2026-03-24', status: 'pending' },
    { id: 'RNT-002', school: '도담초등학교', item: '우쿨렐레',  qty: 10, startDate: '2026-03-12', endDate: '2026-03-26', status: 'pending' },
    { id: 'RNT-003', school: '세종고등학교', item: '젬베드럼',  qty: 8,  startDate: '2026-03-15', endDate: '2026-03-20', status: 'pending' },
    { id: 'RNT-004', school: '반곡중학교',   item: '핸드벨세트',qty: 3,  startDate: '2026-03-18', endDate: '2026-03-30', status: 'pending' },
    { id: 'RNT-005', school: '보람초등학교', item: '리코더',    qty: 20, startDate: '2026-03-20', endDate: '2026-04-03', status: 'done' },
    { id: 'RNT-006', school: '아름초등학교', item: '탬버린',    qty: 12, startDate: '2026-03-08', endDate: '2026-03-15', status: 'done' }
  ],

  /* ===== Care Class Reservations (March 2026 heatmap) ===== */
  careCalendar: {
    year: 2026, month: 3,
    blocked: [1, 2, 17, 22, 23],
    reservations: {
      3: 4,  4: 7,  5: 9,  6: 12, 7: 6,
      9: 8,  10: 11, 11: 12, 12: 10, 13: 7,
      14: 5,
      16: 9, 18: 11, 19: 12, 20: 7, 21: 5,
      24: 8, 25: 10, 26: 12, 27: 9, 28: 6,
      30: 7, 31: 4
    },
    maxCapacity: 12
  },

  careReservations: {
    11: [
      { school: '새롬초등학교', count: 4, time: '15:30~17:30', teacher: '이현아' },
      { school: '도담초등학교', count: 3, time: '16:00~18:00', teacher: '박서진' },
      { school: '한솔초등학교', count: 5, time: '14:00~17:00', teacher: '최유진' }
    ],
    19: [
      { school: '보람초등학교', count: 6, time: '15:00~17:00', teacher: '이현아' },
      { school: '반곡초등학교', count: 6, time: '16:00~18:00', teacher: '강미영' }
    ]
  },

  /* ===== Users / Permissions ===== */
  users: [
    { id: 'USR-001', name: '김현수', email: 'hs.kim@sejong.go.kr', role: '관리자',     status: 'active',  joined: '2024-03-01', perms: { aft: true,  ft: true,  tr: true,  eq: true,  care: true,  admin: true  } },
    { id: 'USR-002', name: '이서연', email: 'sy.lee@sejong.go.kr', role: '담당자',     status: 'active',  joined: '2024-07-15', perms: { aft: true,  ft: true,  tr: false, eq: false, care: true,  admin: false } },
    { id: 'USR-003', name: '박지민', email: 'jm.park@sejong.go.kr',role: '담당자',     status: 'active',  joined: '2025-01-10', perms: { aft: false, ft: false, tr: true,  eq: true,  care: false, admin: false } },
    { id: 'USR-004', name: '최유진', email: 'yj.choi@sejong.go.kr',role: '열람자',     status: 'active',  joined: '2025-03-20', perms: { aft: false, ft: true,  tr: false, eq: false, care: true,  admin: false } },
    { id: 'USR-005', name: '황준혁', email: 'jh.hwang@naver.com',  role: '신청대기',   status: 'pending', joined: '2026-03-05', perms: { aft: false, ft: false, tr: false, eq: false, care: false, admin: false } },
    { id: 'USR-006', name: '나윤서', email: 'ys.na@naver.com',     role: '신청대기',   status: 'pending', joined: '2026-03-06', perms: { aft: false, ft: false, tr: false, eq: false, care: false, admin: false } }
  ],

  /* ===== Audit Log ===== */
  auditLog: [
    { id: 'LOG-001', user: '김현수',  file: '방과후강사_3월_목록.xlsx',    module: '방과후', ip: '192.168.1.10', datetime: '2026-03-06 09:42' },
    { id: 'LOG-002', user: '이서연',  file: '현장체험학습_신청서_FT001.pdf',module: '현장체험',ip: '192.168.1.22', datetime: '2026-03-06 08:55' },
    { id: 'LOG-003', user: '박지민',  file: '수학여행_컨설팅현황.xlsx',     module: '수학여행',ip: '192.168.1.35', datetime: '2026-03-05 17:30' },
    { id: 'LOG-004', user: '김현수',  file: '교구대여_승인내역_Feb.pdf',    module: '교구대여',ip: '192.168.1.10', datetime: '2026-03-05 15:10' },
    { id: 'LOG-005', user: '이서연',  file: '돌봄교실_3월_예약현황.xlsx',   module: '돌봄',   ip: '192.168.1.22', datetime: '2026-03-05 11:22' },
    { id: 'LOG-006', user: '최유진',  file: '안전요원_배정현황.pdf',         module: '현장체험',ip: '192.168.1.48', datetime: '2026-03-04 16:45' },
    { id: 'LOG-007', user: '김현수',  file: '강사심사_이지은.pdf',           module: '방과후', ip: '192.168.1.10', datetime: '2026-03-04 14:05' },
    { id: 'LOG-008', user: '박지민',  file: '수학여행_TR001_계약서.pdf',     module: '수학여행',ip: '192.168.1.35', datetime: '2026-03-03 10:30' }
  ],

  /* ===== System Config ===== */
  sysConfig: [
    { key: 'board_aft',   label: '방과후 강사 게시판명',   value: '방과후 강사 신청 및 심사' },
    { key: 'board_ft',    label: '현장체험 게시판명',       value: '현장체험학습 신청' },
    { key: 'board_tr',    label: '수학여행 게시판명',       value: '수학여행 컨설팅 신청' },
    { key: 'board_eq',    label: '교구 대여 게시판명',      value: '교구·악기 대여 신청' },
    { key: 'board_care',  label: '돌봄교실 게시판명',       value: '돌봄교실 예약 현황' },
    { key: 'notice_title','label': '공지 배너 제목',        value: '2026년 방과후·돌봄 운영 안내' },
    { key: 'notice_end',  label: '공지 배너 종료일',        value: '2026-03-31' }
  ]
};

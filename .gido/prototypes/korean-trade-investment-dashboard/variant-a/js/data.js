window.dashboardData = (() => {
  const generatedAt = '2026-03-08 09:12';

  const screenerRows = [
    { id: 1, market: 'KOSPI', company: '삼성전자', sector: '반도체', marketCap: '초대형', exportExposure: 78, importExposure: 41, usdSensitivity: 0.72, growthDelta: 14.2, newsMomentum: 18, score: '상', trust: '안정', source: '관세청·KRX·내부뉴스허브', baseDate: '2026-03-07' },
    { id: 2, market: 'KOSPI', company: '현대자동차', sector: '자동차', marketCap: '대형', exportExposure: 83, importExposure: 36, usdSensitivity: 0.68, growthDelta: 11.7, newsMomentum: 12, score: '상', trust: '안정', source: '관세청·KRX·환율API', baseDate: '2026-03-07' },
    { id: 3, market: 'KOSPI', company: 'LG에너지솔루션', sector: '이차전지', marketCap: '대형', exportExposure: 69, importExposure: 52, usdSensitivity: 0.61, growthDelta: 9.4, newsMomentum: 16, score: '상', trust: '주의', source: '산업통상자원부·KRX', baseDate: '2026-03-07' },
    { id: 4, market: 'KOSDAQ', company: '에코프로비엠', sector: '이차전지 소재', marketCap: '중대형', exportExposure: 65, importExposure: 49, usdSensitivity: 0.57, growthDelta: 13.1, newsMomentum: 19, score: '상', trust: '안정', source: '무역협회·KRX', baseDate: '2026-03-06' },
    { id: 5, market: 'KOSDAQ', company: '알테오젠', sector: '바이오', marketCap: '중대형', exportExposure: 44, importExposure: 18, usdSensitivity: 0.29, growthDelta: 8.2, newsMomentum: 14, score: '중', trust: '안정', source: '식약처·KRX·뉴스허브', baseDate: '2026-03-06' },
    { id: 6, market: 'KOSPI', company: '포스코퓨처엠', sector: '소재', marketCap: '대형', exportExposure: 58, importExposure: 61, usdSensitivity: 0.63, growthDelta: 6.5, newsMomentum: 9, score: '중', trust: '주의', source: '관세청·원자재API', baseDate: '2026-03-07' },
    { id: 7, market: 'KOSPI', company: 'HD현대중공업', sector: '조선', marketCap: '대형', exportExposure: 76, importExposure: 23, usdSensitivity: 0.74, growthDelta: 10.9, newsMomentum: 8, score: '상', trust: '안정', source: '산업부·KRX', baseDate: '2026-03-05' },
    { id: 8, market: 'KOSDAQ', company: 'ISC', sector: '반도체 부품', marketCap: '중형', exportExposure: 71, importExposure: 27, usdSensitivity: 0.55, growthDelta: 7.9, newsMomentum: 11, score: '중', trust: '안정', source: '관세청·기업공시', baseDate: '2026-03-07' },
    { id: 9, market: 'KOSPI', company: '한화에어로스페이스', sector: '방산', marketCap: '대형', exportExposure: 62, importExposure: 35, usdSensitivity: 0.59, growthDelta: 12.4, newsMomentum: 13, score: '상', trust: '안정', source: '무역협회·환율API', baseDate: '2026-03-06' },
    { id: 10, market: 'KOSDAQ', company: '씨젠', sector: '진단', marketCap: '중형', exportExposure: 52, importExposure: 21, usdSensitivity: 0.33, growthDelta: 4.1, newsMomentum: 7, score: '중', trust: '지연', source: '질병청·KRX·뉴스허브', baseDate: '2026-03-04' }
  ];

  const compareCompanies = [
    { company: '삼성전자', sector: '반도체', exportExposure: 78, growthDelta: 14.2, usdSensitivity: 0.72, newsHeat: '메모리 가격 반등', view: '북미 AI 수요와 중국 공급 조정이 동시 반영' },
    { company: 'SK하이닉스', sector: '반도체', exportExposure: 81, growthDelta: 15.6, usdSensitivity: 0.77, newsHeat: 'HBM 증설', view: 'AI 서버향 수출 기여가 경쟁사 대비 빠르게 확대' },
    { company: 'ISC', sector: '반도체 부품', exportExposure: 71, growthDelta: 7.9, usdSensitivity: 0.55, newsHeat: '테스트 소켓 회복', view: '업황 민감도는 높지만 밸류체인 선행 지표로 유효' },
    { company: '원익IPS', sector: '반도체 장비', exportExposure: 46, growthDelta: 5.4, usdSensitivity: 0.39, newsHeat: '국내 투자 재개', view: '설비투자 회복 확인이 필요' }
  ];

  const issueNews = [
    { id: 1, company: '현대자동차', title: '북미 전기차 인센티브 확대 기대에 부품 수출 상향', summary: '미국 판매 비중 확대가 북미 조립과 부품 조달 구조 개선 기대를 키우고 있습니다.', tags: ['미국', '전기차', '부품수출'], publishedAt: '2026-03-08 08:10', tone: 'safe', source: '연합인포맥스' },
    { id: 2, company: 'LG에너지솔루션', title: '유럽 배터리 공급망 규제 강화로 현지 합작 수혜 부각', summary: '유럽 현지 생산 비중이 높은 기업군이 규제 대응 측면에서 상대 우위를 확보했습니다.', tags: ['유럽', '배터리', '공급망'], publishedAt: '2026-03-08 07:42', tone: 'safe', source: '매일경제' },
    { id: 3, company: '포스코퓨처엠', title: '니켈 조달 단가 반등에 수입원가 민감도 재점검', summary: '원재료 가격 반등과 환율 상단 구간이 동시에 작용하면서 수입 노출 기업의 이익 가시성이 낮아졌습니다.', tags: ['원자재', '수입원가', '환율'], publishedAt: '2026-03-07 18:35', tone: 'warn', source: '한국경제' },
    { id: 4, company: '한화에어로스페이스', title: '중동 수출 계약 후속 보도로 기사량 급증', summary: '계약 체결 자체보다 후속 생산 일정과 현금 인식 시점이 시장 관심사로 이동했습니다.', tags: ['방산', '중동', '계약'], publishedAt: '2026-03-07 16:02', tone: 'safe', source: '서울경제' },
    { id: 5, company: '씨젠', title: '유럽향 진단 수요 회복 속도는 완만', summary: '기사량은 증가했지만 매출 기여로 바로 연결되기보다는 채널 재정비 단계로 해석됩니다.', tags: ['유럽', '진단', '채널'], publishedAt: '2026-03-07 14:28', tone: 'warn', source: '이데일리' },
    { id: 6, company: '에코프로비엠', title: '미국 양극재 공급계약 기대에 관련 키워드 상위 부상', summary: '북미 완성차향 노출이 커질수록 환율 수혜와 소재 가격 변동성이 함께 확대됩니다.', tags: ['양극재', '미국', '계약기대'], publishedAt: '2026-03-07 11:16', tone: 'safe', source: '전자신문' },
    { id: 7, company: '삼성전자', title: '중국 스마트폰 재고 조정 완화 신호', summary: '중국 수요 개선이 메모리 가격과 세트 판매 모두에 완만한 회복 신호를 주고 있습니다.', tags: ['중국', '스마트폰', '메모리'], publishedAt: '2026-03-06 19:12', tone: 'safe', source: '아시아경제' }
  ];

  const mapCells = [
    { market: 'KOSPI', sector: '반도체', level: 'high', tradeScore: 87, delta: '+14.8%' },
    { market: 'KOSPI', sector: '자동차', level: 'high', tradeScore: 83, delta: '+11.2%' },
    { market: 'KOSPI', sector: '조선', level: 'high', tradeScore: 79, delta: '+9.4%' },
    { market: 'KOSPI', sector: '화학', level: 'medium', tradeScore: 61, delta: '+3.1%' },
    { market: 'KOSPI', sector: '방산', level: 'high', tradeScore: 74, delta: '+10.7%' },
    { market: 'KOSDAQ', sector: '이차전지 소재', level: 'high', tradeScore: 81, delta: '+12.3%' },
    { market: 'KOSDAQ', sector: '바이오', level: 'medium', tradeScore: 52, delta: '+4.9%' },
    { market: 'KOSDAQ', sector: '반도체 부품', level: 'medium', tradeScore: 67, delta: '+6.8%' },
    { market: 'KOSDAQ', sector: '게임', level: 'low', tradeScore: 28, delta: '-1.4%' },
    { market: 'KOSDAQ', sector: '로봇', level: 'medium', tradeScore: 49, delta: '+2.8%' }
  ];

  const exposureBreakdown = [
    { company: '현대자동차', us: 46, china: 11, europe: 28, exportVsImport: '수출 우위', insight: '북미 판매와 유럽 친환경차 수요가 동시 견인' },
    { company: '삼성전자', us: 31, china: 24, europe: 18, exportVsImport: '수출 우위', insight: '중국 세트 수요 개선 여부가 델타 확대 변수' },
    { company: '포스코퓨처엠', us: 16, china: 22, europe: 19, exportVsImport: '수입 혼합', insight: '원재료 수입 가격과 북미 공급 증가가 혼재' },
    { company: '에코프로비엠', us: 24, china: 18, europe: 20, exportVsImport: '수출 확장', insight: '미국 완성차 공급 기대가 강도 확대 요인' },
    { company: '씨젠', us: 9, china: 6, europe: 37, exportVsImport: '수출 우위', insight: '유럽 채널 정상화가 가장 핵심적인 관찰 변수' }
  ];

  const fxScenarios = [
    { band: '1,300원 이하', exporters: '수출 수혜 둔화', importers: '원가 부담 완화', highlight: '자동차·조선의 탄력 축소' },
    { band: '1,300~1,340원', exporters: '가장 균형적', importers: '흡수 가능 구간', highlight: '반도체·배터리의 실적 추정 안정화' },
    { band: '1,340~1,380원', exporters: '수혜 가시화', importers: '원가 압박 확대', highlight: '소재주와 내수 부품주의 격차 확대' },
    { band: '1,380원 이상', exporters: '수혜 확대', importers: '민감도 경고', highlight: '원재료 수입 기업의 추정치 하향 가능성' }
  ];

  const insightNotes = [
    { title: '상관 강도 상', detail: '무역 연계도와 성장 델타가 동시에 우상향인 기업군은 기사량 급증보다 실적 민감도가 높습니다.' },
    { title: '상관 강도 중', detail: '뉴스 모멘텀은 강하지만 수출 연계 강도가 보통 수준이면 후행 확인이 필요합니다.' },
    { title: '상관 강도 하', detail: '기사량만 증가하고 노출도 변화가 낮은 경우 단기 이벤트성 가능성이 큽니다.' }
  ];

  const apiStatuses = [
    { name: '기업 데이터 API', status: '정상', latency: '184ms', syncAt: '2026-03-08 09:05', successRate: 99.2, issue: '시가총액 보조필드 1건 재동기화 완료' },
    { name: '무역 데이터 API', status: '주의', latency: '612ms', syncAt: '2026-03-08 08:58', successRate: 96.7, issue: '중국 권역 데이터 응답 지연 3회' },
    { name: '환율 데이터 API', status: '정상', latency: '128ms', syncAt: '2026-03-08 09:07', successRate: 99.8, issue: '전일 종가 보정 없음' },
    { name: '뉴스 메타 API', status: '지연', latency: '1.8s', syncAt: '2026-03-08 08:41', successRate: 92.4, issue: '일부 업종 태그 매핑 재시도 대기' }
  ];

  const newsOps = [
    { queue: '뉴스 수집', processed: 1240, failed: 14, retry: 9, note: '중복 URL 제거 후 잔여 실패는 금융업종 RSS 2건' },
    { queue: '기업 매핑', processed: 1198, failed: 21, retry: 12, note: '유사 종목명 충돌로 수동 확인 필요 4건' },
    { queue: '이슈 태그 정제', processed: 1172, failed: 11, retry: 6, note: '영문 기사 키워드 표준화 규칙 적용 대기' }
  ];

  const timeline = [
    { time: '09:07', title: '환율 데이터 동기화 완료', detail: '달러/원 현물·NDF 기준값이 모두 반영되었습니다.', tone: 'safe' },
    { time: '08:58', title: '무역 데이터 응답 지연 감지', detail: '중국 권역 응답시간이 기준 500ms를 초과했습니다.', tone: 'warn' },
    { time: '08:41', title: '뉴스 메타 태그 매핑 누락', detail: '반도체 소부장 기사 6건에서 업종 태그가 비어 있습니다.', tone: 'danger' },
    { time: '08:18', title: '기업 시가총액 스냅샷 갱신', detail: '100개 기업 기준 시총 구간이 장전 데이터로 갱신되었습니다.', tone: 'safe' }
  ];

  const detailCompany = {
    name: '현대자동차',
    market: 'KOSPI',
    sector: '자동차',
    summary: '북미 중심 수출 노출과 전기차 인센티브 수혜 기대가 동시에 관찰되는 대표 종목입니다.',
    evidence: [
      { label: '수출 연관도', value: '83점', source: '관세청 완성차 수출통계', formula: '최근 30일 국가별 비중 가중합', updatedAt: '2026-03-08 08:58' },
      { label: '성장 델타', value: '+11.7%', source: 'KRX 시총·거래량 변화', formula: '최근 14일 대비 14일 전 구간 비교', updatedAt: '2026-03-08 09:05' },
      { label: '환율 민감도', value: '0.68', source: '내부 회귀모형 v2.3', formula: '달러/원 1% 변화 대비 영업이익 민감계수', updatedAt: '2026-03-08 09:07' }
    ]
  };

  return {
    meta: {
      projectName: '코스피·코스닥 100개 기업 투자 대시보드',
      generatedAt,
      totalCompanies: 100,
      trustWarningCount: 5
    },
    screenerRows,
    compareCompanies,
    issueNews,
    mapCells,
    exposureBreakdown,
    fxScenarios,
    insightNotes,
    apiStatuses,
    newsOps,
    timeline,
    detailCompany
  };
})();

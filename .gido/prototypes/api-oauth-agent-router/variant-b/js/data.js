window.RouterMockData = (() => {
  const now = dayjs();

  const summary = {
    generatedAt: now.format('YYYY-MM-DD HH:mm:ss'),
    totalRequestsPerMin: 18420,
    authSuccessRate: 97.8,
    fallbackRate: 6.4,
    expiringTokens: 14,
    criticalAlerts: 3
  };

  const statusCards = [
    {
      id: 'req-min',
      label: '분당 요청량',
      value: '18,420건',
      delta: '+4.8%',
      trend: 'up',
      hint: 'Claude Code · Gemini · OpenAI 라우팅 전체',
      status: '정상',
      progress: 78
    },
    {
      id: 'auth-ok',
      label: 'OAuth 성공률',
      value: '97.8%',
      delta: '-0.6%',
      trend: 'down',
      hint: 'Google Workspace 스코프 부족 증가',
      status: '경고',
      progress: 64
    },
    {
      id: 'fallback',
      label: 'Fallback 전환율',
      value: '6.4%',
      delta: '+2.1%',
      trend: 'down',
      hint: 'Anthropic → OpenAI 우회 급증',
      status: '위험',
      progress: 41
    },
    {
      id: 'token-risk',
      label: '만료 예정 토큰',
      value: '14건',
      delta: '+3건',
      trend: 'down',
      hint: '24시간 이내 재인증 필요',
      status: '토큰 만료 24시간 전',
      progress: 29
    }
  ];

  const alertStrip = {
    level: '치명',
    title: '복수 공급자 인증 체인 지연',
    description: 'Google OAuth scope mismatch와 OpenAI upstream latency가 동시에 발생해 fallback 실패 위험이 상승했습니다.',
    actionLabel: '복구 액션 열기'
  };

  const providers = [
    { id: 'router-core', name: '라우터 코어', type: 'Core', state: '정상', x: 41, y: 45, latency: '38ms', qps: '5,600 rpm' },
    { id: 'claude-api', name: 'Claude API', type: 'Agent', state: '경고', x: 16, y: 22, latency: '410ms', qps: '4,200 rpm' },
    { id: 'openai-api', name: 'OpenAI API', type: 'Agent', state: '정상', x: 71, y: 18, latency: '280ms', qps: '5,140 rpm' },
    { id: 'gemini-api', name: 'Gemini API', type: 'Agent', state: '위험', x: 74, y: 72, latency: '920ms', qps: '2,180 rpm' },
    { id: 'google-oauth', name: 'Google OAuth', type: 'OAuth', state: '위험', x: 20, y: 74, latency: '1,120ms', qps: '1,040 rpm' },
    { id: 'github-oauth', name: 'GitHub OAuth', type: 'OAuth', state: '정상', x: 55, y: 82, latency: '156ms', qps: '1,940 rpm' },
    { id: 'fallback-bus', name: 'Fallback Bus', type: 'Recovery', state: '경고', x: 85, y: 46, latency: '510ms', qps: '680 rpm' }
  ];

  const providerLinks = [
    { from: 'claude-api', to: 'router-core', level: '경고' },
    { from: 'openai-api', to: 'router-core', level: '정상' },
    { from: 'gemini-api', to: 'router-core', level: '위험' },
    { from: 'google-oauth', to: 'router-core', level: '위험' },
    { from: 'github-oauth', to: 'router-core', level: '정상' },
    { from: 'router-core', to: 'fallback-bus', level: '경고' }
  ];

  const oauthTiles = [
    {
      id: 'workspace-admin',
      provider: 'Google Workspace',
      agent: '사내 코딩 에이전트 라우터',
      state: '재인증 필요',
      scopes: ['openid', 'profile', 'email', 'https://www.googleapis.com/auth/cloud-platform'],
      expiresAt: now.add(6, 'hour').format('MM-DD HH:mm'),
      owner: '플랫폼 운영팀',
      note: 'cloud-platform scope 누락으로 배포 에이전트 요청 12% 재시도 중'
    },
    {
      id: 'github-app',
      provider: 'GitHub App OAuth',
      agent: '코드 리뷰 에이전트',
      state: '정상',
      scopes: ['repo', 'read:org', 'workflow'],
      expiresAt: now.add(12, 'day').format('MM-DD HH:mm'),
      owner: '개발 생산성팀',
      note: '조직 레포지토리 접근 정상 유지'
    },
    {
      id: 'openai-admin',
      provider: 'OpenAI Admin API',
      agent: 'API 라우팅 감사기',
      state: '토큰 만료 24시간 전',
      scopes: ['usage.read', 'projects.read'],
      expiresAt: now.add(21, 'hour').format('MM-DD HH:mm'),
      owner: '보안 관제팀',
      note: '만료 직전이며 신규 키 교체 대기 중'
    },
    {
      id: 'anthropic-console',
      provider: 'Anthropic Console',
      agent: '고급 추론 에이전트',
      state: '경고',
      scopes: ['org:read', 'keys:manage'],
      expiresAt: now.add(3, 'day').format('MM-DD HH:mm'),
      owner: 'AI 플랫폼팀',
      note: 'rate limit 임계치 87% 도달'
    },
    {
      id: 'azure-ad',
      provider: 'Azure AD',
      agent: '사내 문서 에이전트',
      state: '정상',
      scopes: ['User.Read', 'Files.Read.All'],
      expiresAt: now.add(18, 'day').format('MM-DD HH:mm'),
      owner: '정보보호팀',
      note: '권한 동기화 정상'
    },
    {
      id: 'slack-bot',
      provider: 'Slack Bot OAuth',
      agent: '경보 브로드캐스터',
      state: '위험',
      scopes: ['chat:write', 'channels:read'],
      expiresAt: now.add(2, 'hour').format('MM-DD HH:mm'),
      owner: 'SRE 운영실',
      note: '채널 posting scope가 비활성화되어 경보 전송 누락 발생'
    }
  ];

  const riskQueue = [
    {
      id: 'risk-1',
      level: '치명',
      title: 'Slack Bot 재인증 실패로 치명 경보 누락',
      owner: 'SRE 운영실',
      due: now.add(38, 'minute').format('HH:mm'),
      impact: '치명 경보 3건이 메신저로 전파되지 않았습니다.'
    },
    {
      id: 'risk-2',
      level: '위험',
      title: 'Google Workspace scope 부족으로 배포 라우팅 지연',
      owner: '플랫폼 운영팀',
      due: now.add(1, 'hour').format('HH:mm'),
      impact: '배포 에이전트 인증 단계 재시도가 12% 증가했습니다.'
    },
    {
      id: 'risk-3',
      level: '경고',
      title: 'Anthropic rate limit 임계치 87%',
      owner: 'AI 플랫폼팀',
      due: now.add(4, 'hour').format('HH:mm'),
      impact: '고난도 추론 트래픽이 OpenAI로 우회 중입니다.'
    },
    {
      id: 'risk-4',
      level: '경고',
      title: 'OpenAI Admin 토큰 21시간 후 만료',
      owner: '보안 관제팀',
      due: now.add(21, 'hour').format('MM-DD HH:mm'),
      impact: '사용량 감사 리포트가 내일 오전부터 중단될 수 있습니다.'
    }
  ];

  const requestStream = [
    {
      id: 'REQ-23018',
      time: now.subtract(1, 'minute').format('HH:mm:ss'),
      agent: '배포 에이전트',
      route: 'Claude → Google OAuth',
      status: '실패',
      detail: 'scope mismatch로 토큰 재발급 실패',
      latency: '1.82s'
    },
    {
      id: 'REQ-23017',
      time: now.subtract(2, 'minute').format('HH:mm:ss'),
      agent: '코드 리뷰 에이전트',
      route: 'GitHub App → OpenAI',
      status: '정상',
      detail: '리뷰 코멘트 생성 완료',
      latency: '420ms'
    },
    {
      id: 'REQ-23016',
      time: now.subtract(2, 'minute').format('HH:mm:ss'),
      agent: '고급 추론 에이전트',
      route: 'Claude → fallback(OpenAI)',
      status: 'fallback',
      detail: 'rate limit 회피로 OpenAI 우회',
      latency: '960ms'
    },
    {
      id: 'REQ-23015',
      time: now.subtract(3, 'minute').format('HH:mm:ss'),
      agent: '경보 브로드캐스터',
      route: 'Slack OAuth',
      status: '실패',
      detail: 'chat:write 권한 비활성화',
      latency: '730ms'
    },
    {
      id: 'REQ-23014',
      time: now.subtract(4, 'minute').format('HH:mm:ss'),
      agent: '문서 에이전트',
      route: 'Azure AD → Gemini',
      status: '정상',
      detail: '내부 문서 요약 결과 저장',
      latency: '650ms'
    },
    {
      id: 'REQ-23013',
      time: now.subtract(5, 'minute').format('HH:mm:ss'),
      agent: 'API 라우팅 감사기',
      route: 'OpenAI Admin API',
      status: '정상',
      detail: '감사 로그 수집 완료',
      latency: '310ms'
    },
    {
      id: 'REQ-23012',
      time: now.subtract(6, 'minute').format('HH:mm:ss'),
      agent: '테스트 생성 에이전트',
      route: 'Gemini → fallback(OpenAI)',
      status: 'fallback',
      detail: '업스트림 지연 800ms 초과',
      latency: '1.24s'
    },
    {
      id: 'REQ-23011',
      time: now.subtract(7, 'minute').format('HH:mm:ss'),
      agent: '배포 에이전트',
      route: 'Claude → GitHub App',
      status: '정상',
      detail: '배포 체크리스트 생성',
      latency: '520ms'
    }
  ];

  const incidentTimeline = [
    {
      id: 'INC-7784',
      time: now.subtract(9, 'minute').format('HH:mm'),
      level: '치명',
      title: 'Slack Bot 경보 전파 중단',
      description: '경보 브로드캐스터의 OAuth scope가 삭제되어 치명 알림 3건이 누락되었습니다.'
    },
    {
      id: 'INC-7783',
      time: now.subtract(18, 'minute').format('HH:mm'),
      level: '위험',
      title: 'Google OAuth 토큰 재발급 실패 급증',
      description: '배포 에이전트 인증 단계에서 scope mismatch 오류가 연속 발생했습니다.'
    },
    {
      id: 'INC-7782',
      time: now.subtract(26, 'minute').format('HH:mm'),
      level: '경고',
      title: 'Anthropic rate limit 85% 돌파',
      description: '고급 추론 에이전트 요청이 OpenAI fallback 버스로 전환되기 시작했습니다.'
    },
    {
      id: 'INC-7781',
      time: now.subtract(35, 'minute').format('HH:mm'),
      level: '경고',
      title: 'Gemini 응답 지연',
      description: '문서 에이전트와 테스트 생성 에이전트의 응답 시간이 900ms를 넘겼습니다.'
    }
  ];

  const fallbackEvents = [
    { label: 'Claude → OpenAI', value: 124, change: '+18%', state: '경고' },
    { label: 'Gemini → OpenAI', value: 67, change: '+24%', state: '위험' },
    { label: 'Slack 알림 재전송', value: 12, change: '+200%', state: '치명' },
    { label: 'OAuth 재인증 큐', value: 19, change: '+5건', state: '경고' }
  ];

  const errorBreakdown = [
    { type: '인증 실패', count: 38, ratio: 34 },
    { type: '규칙 미매칭', count: 21, ratio: 19 },
    { type: '업스트림 장애', count: 28, ratio: 25 },
    { type: 'fallback 실패', count: 15, ratio: 13 },
    { type: 'rate limit 초과', count: 10, ratio: 9 }
  ];

  const failureSteps = [
    { step: '요청 수신', state: 'ok', detail: '배포 에이전트 요청 접수' },
    { step: '라우팅 규칙 매칭', state: 'ok', detail: '우선 공급자 Claude로 선택' },
    { step: 'OAuth 토큰 검증', state: 'warn', detail: 'Google Workspace scope 부족 감지' },
    { step: '재발급 시도', state: 'fail', detail: 'cloud-platform scope 누락으로 실패' },
    { step: 'Fallback 전환', state: 'warn', detail: '대체 공급자 OpenAI 연결 대기' },
    { step: '최종 응답', state: 'fail', detail: '응답 SLA 1.5초 초과로 실패 처리' }
  ];

  const auditLogs = [
    {
      id: 'AUD-9821',
      time: now.subtract(4, 'minute').format('MM-DD HH:mm:ss'),
      actor: '김영희',
      action: '복구 액션 승인',
      target: 'Slack Bot OAuth 재연결',
      status: '실패',
      level: '위험'
    },
    {
      id: 'AUD-9820',
      time: now.subtract(9, 'minute').format('MM-DD HH:mm:ss'),
      actor: '이상원',
      action: '라우팅 규칙 수정',
      target: 'Claude 우선순위 하향',
      status: '성공',
      level: '경고'
    },
    {
      id: 'AUD-9819',
      time: now.subtract(16, 'minute').format('MM-DD HH:mm:ss'),
      actor: '박지민',
      action: 'OAuth 스코프 변경 요청',
      target: 'Google Workspace',
      status: '대기',
      level: '경고'
    },
    {
      id: 'AUD-9818',
      time: now.subtract(21, 'minute').format('MM-DD HH:mm:ss'),
      actor: '최윤아',
      action: '토큰 교체 예약',
      target: 'OpenAI Admin API',
      status: '성공',
      level: '정상'
    },
    {
      id: 'AUD-9817',
      time: now.subtract(28, 'minute').format('MM-DD HH:mm:ss'),
      actor: '정민수',
      action: '경보 임계치 상향',
      target: 'Anthropic rate limit',
      status: '성공',
      level: '경고'
    },
    {
      id: 'AUD-9816',
      time: now.subtract(40, 'minute').format('MM-DD HH:mm:ss'),
      actor: '한서연',
      action: 'Fallback 버스 점검',
      target: 'OpenAI 우회 라우트',
      status: '성공',
      level: '정상'
    },
    {
      id: 'AUD-9815',
      time: now.subtract(52, 'minute').format('MM-DD HH:mm:ss'),
      actor: '오지훈',
      action: '서비스 계정 비활성화',
      target: 'Slack Bot OAuth',
      status: '성공',
      level: '위험'
    }
  ];

  const actionPanel = [
    {
      id: 'ACT-1',
      level: '치명',
      title: 'Slack Bot OAuth 즉시 재연결',
      description: '경보 브로드캐스터 권한을 다시 부여하고 테스트 알림을 전송합니다.',
      owner: 'SRE 운영실',
      actionLabel: '재연결 승인',
      impact: '치명 알림 복구 예상 3분'
    },
    {
      id: 'ACT-2',
      level: '위험',
      title: 'Google Workspace scope 확장 후 토큰 재발급',
      description: 'cloud-platform scope를 복구해 배포 에이전트 인증 지연을 해소합니다.',
      owner: '플랫폼 운영팀',
      actionLabel: '스코프 복구',
      impact: '배포 지연 12% 감소 예상'
    },
    {
      id: 'ACT-3',
      level: '경고',
      title: 'Anthropic 우선순위 10분간 하향',
      description: 'rate limit 완화까지 OpenAI fallback 임계값을 완화합니다.',
      owner: 'AI 플랫폼팀',
      actionLabel: '라우팅 조정',
      impact: '추론 실패 재시도 18% 감소 예상'
    },
    {
      id: 'ACT-4',
      level: '경고',
      title: 'OpenAI Admin 토큰 선교체 예약 실행',
      description: '야간 시간대 토큰 교체를 즉시 진행합니다.',
      owner: '보안 관제팀',
      actionLabel: '토큰 교체',
      impact: '감사 리포트 중단 위험 제거'
    }
  ];

  const agentHealth = [
    { name: '배포 에이전트', state: '위험', successRate: 92, queue: '14건', provider: 'Claude + Google OAuth' },
    { name: '코드 리뷰 에이전트', state: '정상', successRate: 99, queue: '4건', provider: 'GitHub App + OpenAI' },
    { name: '고급 추론 에이전트', state: '경고', successRate: 95, queue: '8건', provider: 'Claude + fallback' },
    { name: '문서 에이전트', state: '경고', successRate: 96, queue: '11건', provider: 'Azure AD + Gemini' },
    { name: '경보 브로드캐스터', state: '치명', successRate: 61, queue: '3건', provider: 'Slack OAuth' },
    { name: 'API 라우팅 감사기', state: '정상', successRate: 98, queue: '2건', provider: 'OpenAI Admin API' }
  ];

  return {
    summary,
    alertStrip,
    statusCards,
    providers,
    providerLinks,
    oauthTiles,
    riskQueue,
    requestStream,
    incidentTimeline,
    fallbackEvents,
    errorBreakdown,
    failureSteps,
    auditLogs,
    actionPanel,
    agentHealth
  };
})();

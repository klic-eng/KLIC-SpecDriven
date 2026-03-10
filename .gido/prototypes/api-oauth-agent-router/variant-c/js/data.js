window.RouterPrototypeData = (() => {
  const today = dayjs();

  const pages = [
    { id: 'page-dashboard', step: 1, title: '시작 대시보드', short: '시작', status: '연결 필요' },
    { id: 'page-provider', step: 2, title: '공급자 선택 단계', short: '공급자', status: '검토 진행 중' },
    { id: 'page-api', step: 3, title: 'API 키 연결 단계', short: 'API 키', status: '입력 필요' },
    { id: 'page-oauth', step: 4, title: 'OAuth 인증 단계', short: 'OAuth', status: '권한 확인 필요' },
    { id: 'page-scope', step: 5, title: '권한 확인 단계', short: '권한', status: '검토 필요' },
    { id: 'page-routing', step: 6, title: '라우팅 규칙 생성 단계', short: '규칙', status: '설정 가능' },
    { id: 'page-plan', step: 7, title: '상품/플랜 구성 단계', short: '플랜', status: '선택 가능' },
    { id: 'page-test', step: 8, title: '테스트 요청 시뮬레이션', short: '테스트', status: '검증 가능' },
    { id: 'page-review', step: 9, title: '게시 전 검토', short: '검토', status: '검토 대기' },
    { id: 'page-launch', step: 10, title: '운영 시작 안내', short: '시작 안내', status: '게시 준비 완료' }
  ];

  const providers = [
    {
      id: 'anthropic',
      name: 'Anthropic API',
      icon: 'ri-sparkling-2-line',
      type: 'API + OAuth',
      summary: '고급 코딩 에이전트 요청을 안정적으로 전달하는 공급자입니다.',
      status: '연결 필요',
      testRoute: '코드 리뷰 요청',
      support: '평일 09:00~18:00 운영 지원'
    },
    {
      id: 'openai',
      name: 'OpenAI Platform',
      icon: 'ri-openai-fill',
      type: 'API + 조직 권한',
      summary: '범용 코딩·요약 에이전트를 함께 구성할 때 적합합니다.',
      status: '권한 확인 필요',
      testRoute: '초안 생성 요청',
      support: '조직별 키 분리 지원'
    },
    {
      id: 'github',
      name: 'GitHub OAuth App',
      icon: 'ri-github-fill',
      type: 'OAuth 전용',
      summary: '저장소 읽기, PR 점검, 워크플로 트리거 연결에 사용합니다.',
      status: '검토 완료',
      testRoute: '저장소 읽기 요청',
      support: '권한 범위별 재동의 가능'
    },
    {
      id: 'google',
      name: 'Google Workspace',
      icon: 'ri-google-fill',
      type: 'OAuth + 조직 승인',
      summary: '문서/시트 기반 운영 흐름을 연결할 때 편리합니다.',
      status: '연결 필요',
      testRoute: '운영 보고서 저장',
      support: '관리자 승인 절차 안내 제공'
    }
  ];

  const plans = [
    {
      id: 'starter',
      name: 'Starter 운영 플랜',
      monthly: '89,000원',
      summary: '에이전트 3개, 테스트 시뮬레이션 100건, 운영자 2명',
      fit: '소규모 내부 도입팀',
      status: '추천'
    },
    {
      id: 'growth',
      name: 'Growth 운영 플랜',
      monthly: '249,000원',
      summary: '에이전트 10개, 테스트 시뮬레이션 1,000건, 운영자 8명',
      fit: '여러 공급자를 함께 운영하는 팀',
      status: '가장 많이 선택'
    },
    {
      id: 'enterprise',
      name: 'Enterprise 보안 플랜',
      monthly: '별도 협의',
      summary: '전용 승인 흐름, 감사 로그, SSO 연동 지원',
      fit: '보안 검토가 중요한 조직',
      status: '검토 요청 가능'
    }
  ];

  const scopes = [
    {
      id: 'repo-read',
      title: '저장소 읽기',
      level: '필수',
      description: '에이전트가 라우팅 대상 리포지토리의 구조와 파일 목록을 읽습니다.',
      guide: '읽기 전용으로 시작하고, 게시 전 재검토할 수 있습니다.',
      status: '검토 완료'
    },
    {
      id: 'pr-comment',
      title: 'PR 코멘트 작성',
      level: '선택',
      description: '리뷰 결과를 Pull Request 코멘트로 남길 수 있습니다.',
      guide: '운영 시작 전 사용자 승인 템플릿을 함께 설정하세요.',
      status: '권한 확인 필요'
    },
    {
      id: 'workflow-run',
      title: '워크플로 실행',
      level: '선택',
      description: '검토가 끝난 뒤 자동 테스트 워크플로를 호출합니다.',
      guide: '실패 시 되돌리기 규칙과 함께 운영하는 것을 권장합니다.',
      status: '연결 필요'
    },
    {
      id: 'docs-read',
      title: '운영 문서 읽기',
      level: '필수',
      description: '에이전트가 운영 가이드와 연결 정책을 참고합니다.',
      guide: '민감 문서는 제외하고 승인된 문서만 연결할 수 있습니다.',
      status: '검토 완료'
    }
  ];

  const routingPresets = [
    {
      id: 'code-review',
      name: '코드 리뷰 요청',
      provider: 'Anthropic API',
      trigger: 'PR 생성 또는 수동 요청',
      fallback: 'OpenAI Platform',
      status: '권장 구성'
    },
    {
      id: 'draft-response',
      name: '초안 응답 생성',
      provider: 'OpenAI Platform',
      trigger: '운영 콘솔에서 즉시 실행',
      fallback: 'Anthropic API',
      status: '테스트 권장'
    },
    {
      id: 'repo-check',
      name: '저장소 구조 점검',
      provider: 'GitHub OAuth App',
      trigger: '매일 09:30 자동 점검',
      fallback: '없음',
      status: '안정적'
    }
  ];

  const reviewChecklist = [
    { id: 'check-provider', text: '공급자 선택과 연결 상태를 다시 확인했습니다.', done: true },
    { id: 'check-scope', text: '필수 권한과 선택 권한의 범위를 운영자와 함께 검토했습니다.', done: true },
    { id: 'check-routing', text: '오배선 방지를 위해 기본 라우팅과 예외 규칙을 검토했습니다.', done: false },
    { id: 'check-test', text: '테스트 요청 시뮬레이션 결과를 저장했습니다.', done: false },
    { id: 'check-notify', text: '운영 시작 후 알림 수신자를 지정했습니다.', done: true }
  ];

  const simulationLogs = [
    {
      time: today.subtract(15, 'minute').format('HH:mm'),
      title: '코드 리뷰 요청 시뮬레이션',
      detail: 'Anthropic API로 정상 전달되었고 4.2초 안에 첫 응답이 도착했습니다.',
      status: '성공'
    },
    {
      time: today.subtract(11, 'minute').format('HH:mm'),
      title: '저장소 읽기 권한 점검',
      detail: 'GitHub OAuth App scope 중 workflow 실행은 미동의 상태로 확인되었습니다.',
      status: '주의'
    },
    {
      time: today.subtract(3, 'minute').format('HH:mm'),
      title: '초안 응답 라우팅 테스트',
      detail: 'OpenAI Platform 연결은 정상이며 예비 경로도 준비되어 있습니다.',
      status: '성공'
    }
  ];

  const launchTips = [
    '운영 시작 후 첫 1주일은 알림 빈도를 높여 실제 배선 흐름을 점검하세요.',
    '선택 권한은 운영 안정화 이후 단계적으로 넓히는 것이 안전합니다.',
    '분기별로 공급자 상태와 라우팅 규칙을 다시 검토하면 오배선 위험을 줄일 수 있습니다.'
  ];

  const defaultState = {
    currentPage: 'page-dashboard',
    selectedProvider: 'anthropic',
    selectedPlan: 'growth',
    routeName: '코드 리뷰 요청',
    routeTrigger: 'PR 생성 시 자동 실행',
    routeCondition: '저장소가 production 브랜치에 병합되기 전',
    routeFallback: 'OpenAI Platform으로 우회',
    apiKeyLabel: '운영용 기본 키',
    apiKeyMasked: 'sk-live-****-9142',
    oauthStatus: '권한 확인 필요',
    publishReady: false,
    simulationPassed: true
  };

  return {
    pages,
    providers,
    plans,
    scopes,
    routingPresets,
    reviewChecklist,
    simulationLogs,
    launchTips,
    defaultState
  };
})();

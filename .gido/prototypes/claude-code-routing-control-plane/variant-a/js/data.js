window.ControlPlaneData = (() => {
  const now = dayjs();

  const pages = [
    { id: 'overview', label: 'Routing Overview', icon: 'ri-dashboard-line', section: 'Core' },
    { id: 'compatibility', label: 'Compatibility Summary', icon: 'ri-layout-grid-line', section: 'Core' },
    { id: 'support-boundary', label: 'Support Boundary', icon: 'ri-shield-check-line', section: 'Core' },
    { id: 'provider-registry', label: 'Provider Registry', icon: 'ri-server-line', section: 'Registry' },
    { id: 'model-registry', label: 'Model Registry', icon: 'ri-cpu-line', section: 'Registry' },
    { id: 'gateway-registry', label: 'Gateway Registry', icon: 'ri-route-line', section: 'Registry' },
    { id: 'routing-rules', label: 'Routing Rules Studio', icon: 'ri-flow-chart', section: 'Design' },
    { id: 'fallback-chain', label: 'Fallback Chain Editor', icon: 'ri-git-branch-line', section: 'Design' },
    { id: 'task-router', label: 'Task-Type Router', icon: 'ri-node-tree', section: 'Design' },
    { id: 'transform-lab', label: 'Transform Lab', icon: 'ri-code-box-line', section: 'Lab' },
    { id: 'protocol-check', label: 'Protocol Contract Check', icon: 'ri-file-shield-line', section: 'Lab' },
    { id: 'alias-translator', label: 'Model Alias Translator', icon: 'ri-translate-2', section: 'Lab' },
    { id: 'debug-trace', label: 'Debug Trace Viewer', icon: 'ri-bug-line', section: 'Observe' },
    { id: 'route-timeline', label: 'Route Timeline', icon: 'ri-timeline-view', section: 'Observe' },
    { id: 'health-latency', label: 'Health & Latency Monitor', icon: 'ri-heart-pulse-line', section: 'Observe' },
    { id: 'incident-classifier', label: 'Incident Classifier', icon: 'ri-alarm-warning-line', section: 'Respond' },
    { id: 'error-kb', label: 'Error Knowledge Base', icon: 'ri-book-2-line', section: 'Respond' },
    { id: 'recovery-playbook', label: 'Recovery Playbook', icon: 'ri-first-aid-kit-line', section: 'Respond' },
    { id: 'setup-activation', label: 'Setup & Activation', icon: 'ri-settings-3-line', section: 'Team' },
    { id: 'presets-rollout', label: 'Presets & Team Rollout', icon: 'ri-team-line', section: 'Team' }
  ];

  const kpis = [
    { label: '활성 라우트', value: 42, delta: '+6', tone: 'safe' },
    { label: '호환성 경고', value: 11, delta: '+2', tone: 'warn' },
    { label: '실패 후 복구', value: '97.2%', delta: '+1.1%', tone: 'safe' },
    { label: '평균 추가 지연', value: '124ms', delta: '-19ms', tone: 'safe' }
  ];

  const providers = [
    { name: 'OpenAI', status: '공식 지원', auth: 'Provider-native', region: '미국 동부', p95: 820, models: 7, note: 'header preservation 안정' },
    { name: 'Anthropic', status: '공식 지원', auth: 'Browser/Auth session', region: '미국 서부', p95: 910, models: 5, note: 'session 패턴 검증 완료' },
    { name: 'OpenRouter', status: '문서화 패턴', auth: 'Gateway key', region: '글로벌', p95: 1080, models: 24, note: 'capability slot 편차 존재' },
    { name: 'Cloudflare AI Gateway', status: '현장 패턴', auth: 'Gateway key', region: 'APAC', p95: 760, models: 12, note: 'OpenAI-compatible shim 필요' },
    { name: 'Azure OpenAI', status: '공식 지원', auth: 'Azure token', region: '한국 중부', p95: 690, models: 6, note: 'deployment name alias 주의' },
    { name: 'LiteLLM', status: '현장 패턴', auth: 'Gateway key', region: '사내 VPC', p95: 540, models: 31, note: 'fallback 구성 유연' },
    { name: 'Vertex AI', status: '문서화 패턴', auth: 'Service account', region: '도쿄', p95: 970, models: 8, note: 'protocol 편차 확인 필요' }
  ];

  const models = [
    { alias: 'claude-sonnet', resolved: 'anthropic/claude-sonnet-4-5', provider: 'Anthropic', slot: 'chat+tools', pinning: '권장', support: '공식' },
    { alias: 'claude-opus', resolved: 'anthropic/claude-opus-4-5', provider: 'Anthropic', slot: 'reasoning', pinning: '강제', support: '공식' },
    { alias: 'gpt-4.1', resolved: 'openai/gpt-4.1', provider: 'OpenAI', slot: 'chat+json', pinning: '옵션', support: '공식' },
    { alias: 'gpt-4.1-mini', resolved: 'openai/gpt-4.1-mini', provider: 'OpenAI', slot: 'routing-fast', pinning: '옵션', support: '공식' },
    { alias: 'gemini-2.5-pro', resolved: 'vertex/gemini-2.5-pro', provider: 'Vertex AI', slot: 'multimodal', pinning: '권장', support: '문서화' },
    { alias: 'llama-4-maverick', resolved: 'openrouter/meta-llama/llama-4-maverick', provider: 'OpenRouter', slot: 'fallback', pinning: '권장', support: '현장 패턴' },
    { alias: 'deepseek-r1', resolved: 'litellm/deepseek-r1', provider: 'LiteLLM', slot: 'reasoning-fallback', pinning: '강제', support: '현장 패턴' }
  ];

  const gateways = [
    { name: 'Native Claude Code', type: 'Client', trust: 'high', authSkip: '예', compatibility: '완전', note: 'browser/auth session 유지' },
    { name: 'OpenAI-compatible Shim', type: 'Transform', trust: 'medium', authSkip: '부분', compatibility: '부분', note: 'messages schema 점검 필요' },
    { name: 'Cloudflare Gateway', type: 'Gateway', trust: 'medium', authSkip: '아니오', compatibility: '부분', note: 'header alias 필요' },
    { name: 'LiteLLM Router', type: 'Gateway', trust: 'medium', authSkip: '예', compatibility: '조건부', note: 'tool calling 편차 존재' },
    { name: 'In-house Proxy', type: 'Gateway', trust: 'low', authSkip: '예', compatibility: '미확정', note: '운영 support boundary 외부' }
  ];

  const compatibilityMatrix = [
    ['Claude Code Native', 'Anthropic', 'claude-sonnet-4-5', '지원', '지원', '지원', '공식'],
    ['Claude Code Native', 'OpenAI', 'gpt-4.1', '연결 가능', '부분 지원', '지원', '문서화'],
    ['Claude Code Native', 'Cloudflare Gateway', 'claude-sonnet-4-5', '연결 가능', '검증 필요', '부분', '현장'],
    ['OpenAI Shim', 'Azure OpenAI', 'gpt-4.1', '지원', '지원', '지원', '공식'],
    ['LiteLLM Router', 'OpenRouter', 'llama-4-maverick', '지원', '부분 지원', '부분', '현장'],
    ['In-house Proxy', 'Vertex AI', 'gemini-2.5-pro', '연결 가능', '미확정', '부분', '현장']
  ];

  const routeRules = [
    { task: '코드 수정', primary: 'Anthropic / claude-sonnet-4-5', fallback: 'OpenAI / gpt-4.1', transform: 'header-preserve', confidence: '94%' },
    { task: '테스트 생성', primary: 'OpenAI / gpt-4.1', fallback: 'Anthropic / claude-sonnet-4-5', transform: 'json-normalize', confidence: '91%' },
    { task: '대규모 리팩터링', primary: 'Anthropic / claude-opus-4-5', fallback: 'deepseek-r1', transform: 'session-tag', confidence: '89%' },
    { task: '빠른 Q&A', primary: 'gpt-4.1-mini', fallback: 'claude-sonnet-4-5', transform: 'light-shim', confidence: '96%' }
  ];

  const fallbackChain = [
    { step: 1, route: 'Anthropic / claude-sonnet-4-5', trigger: '5xx 또는 tool capability miss', action: '3초 내 재시도 없이 step2 이동' },
    { step: 2, route: 'OpenAI / gpt-4.1', trigger: 'protocol compatibility pass', action: 'header preserve 유지' },
    { step: 3, route: 'LiteLLM / deepseek-r1', trigger: 'reasoning slot 필요', action: 'read-only mode 강제' },
    { step: 4, route: 'Operator approval', trigger: 'trust surface 확대', action: '사람 승인 후 진행' }
  ];

  const taskRoutes = [
    { type: 'plan', model: 'claude-opus-4-5', reason: '장문 추론 안정', latency: '1.9s' },
    { type: 'edit', model: 'claude-sonnet-4-5', reason: '코드 컨텍스트 유지', latency: '1.2s' },
    { type: 'test', model: 'gpt-4.1', reason: '구조화 출력 안정', latency: '980ms' },
    { type: 'explain', model: 'gpt-4.1-mini', reason: '빠른 응답', latency: '640ms' },
    { type: 'recover', model: 'deepseek-r1', reason: 'fallback reasoning', latency: '1.5s' }
  ];

  const transforms = {
    before: [
      'POST /v1/messages',
      'x-claude-client: claude-code',
      'anthropic-beta: tools-2026-01',
      'model: claude-sonnet',
      'tool_choice: auto'
    ],
    after: [
      'POST /v1/chat/completions',
      'x-router-client: claude-code',
      'openai-beta: responses-compat',
      'model: gpt-4.1',
      'tool_choice: auto',
      'metadata.session_pattern: browser-auth'
    ]
  };

  const traces = [
    { time: now.subtract(7, 'minute').format('HH:mm:ss'), title: 'task router hit', desc: '코드 수정 요청이 reasoning slot 대신 edit slot으로 분류되었습니다.', highlight: false },
    { time: now.subtract(6, 'minute').format('HH:mm:ss'), title: 'provider compatibility check', desc: 'Cloudflare Gateway는 연결되었지만 tool call 계약에서 경고가 감지되었습니다.', highlight: true },
    { time: now.subtract(5, 'minute').format('HH:mm:ss'), title: 'fallback engaged', desc: 'Anthropic provider 5xx 이후 OpenAI 경로로 무중단 전환되었습니다.', highlight: true },
    { time: now.subtract(4, 'minute').format('HH:mm:ss'), title: 'header preservation verified', desc: 'browser/auth session 헤더가 transform 이후에도 유지되었습니다.', highlight: false },
    { time: now.subtract(2, 'minute').format('HH:mm:ss'), title: 'support boundary notice', desc: '운영 지원 범위를 벗어난 in-house proxy 패턴이 탐지되었습니다.', highlight: true }
  ];

  const timeline = Array.from({ length: 8 }).map((_, index) => ({
    time: now.subtract(index * 3 + 2, 'minute').format('HH:mm'),
    route: ['client', 'router', 'transform', 'provider', 'model'][index % 5],
    state: ['정상', '정상', '변환', 'fallback', '복구'][index % 5],
    summary: [
      'Claude Code 세션 시작',
      'task type 분류',
      'OpenAI-compatible shim 적용',
      'provider 장애 감지 후 우회',
      'latency 정상화'
    ][index % 5],
    highlight: index === 2 || index === 3
  }));

  const incidents = [
    { class: '연결 성공 / 기능 불일치', count: 6, severity: 'warn', owner: 'Protocol team' },
    { class: 'header preservation 손실', count: 3, severity: 'danger', owner: 'Gateway ops' },
    { class: 'provider-native auth skip 실패', count: 2, severity: 'critical', owner: 'Auth team' },
    { class: 'model alias drift', count: 5, severity: 'warn', owner: 'Registry team' },
    { class: 'support boundary 외 요청', count: 4, severity: 'danger', owner: 'Field engineering' }
  ];

  const knowledgeBase = [
    { code: 'CP-201', title: 'OpenAI shim에서 tools 응답 누락', summary: '연결은 성공하지만 tool choice가 강제 no-op으로 다운그레이드되는 사례', action: 'protocol contract check 재실행' },
    { code: 'CP-305', title: 'Browser/Auth session 헤더 손실', summary: '게이트웨이 hop 추가 시 세션 쿠키와 사용자 식별 헤더가 누락됨', action: 'header preservation transform 적용' },
    { code: 'CP-411', title: 'Model alias mapping 충돌', summary: 'claude-sonnet alias가 구버전 모델로 resolve되는 사례', action: 'registry pinning 갱신' },
    { code: 'CP-509', title: '지원 범위 밖 우회 경로', summary: '현장 패턴을 공식 지원처럼 노출해 운영 오판 유발', action: 'support boundary 카드 표시 강화' }
  ];

  const playbook = [
    { step: '1. 장애 유형 판별', owner: 'On-call', eta: '2분', detail: '연결 실패인지, 기능 불일치인지, trust surface 확장인지 먼저 분류합니다.' },
    { step: '2. fallback chain 재평가', owner: 'Router', eta: '3분', detail: 'task type과 capability slot 기준으로 대체 경로를 계산합니다.' },
    { step: '3. transform diff 검증', owner: 'Protocol', eta: '4분', detail: '요청 전/후 payload 차이와 header preservation 결과를 확인합니다.' },
    { step: '4. support boundary 공지', owner: 'Ops lead', eta: '2분', detail: '공식 지원인지 현장 패턴인지 즉시 사용자에게 표시합니다.' },
    { step: '5. 팀 preset 업데이트', owner: 'Platform', eta: '8분', detail: '재발 방지를 위해 권장 preset을 재배포합니다.' }
  ];

  const setupChecklist = [
    { item: 'Claude Code client 등록', state: '완료', note: 'browser/auth session pattern 활성화' },
    { item: 'Gateway health probe 연결', state: '완료', note: '30초 주기 헬스 체크' },
    { item: 'Transform chain 서명', state: '진행 중', note: 'header preserve 검증 필요' },
    { item: 'Model alias registry 배포', state: '완료', note: '팀 공용 preset 반영' },
    { item: 'Incident webhook 연동', state: '대기', note: 'Slack / PagerDuty 연결 예정' }
  ];

  const presets = [
    { team: '플랫폼팀', preset: 'strict-compat', adoption: '91%', rollout: '오늘 14:00', note: '공식 지원 경로만 사용' },
    { team: '개발생산성팀', preset: 'balanced-fallback', adoption: '78%', rollout: '오늘 16:30', note: 'fallback 허용, trust notice 표시' },
    { team: '보안아키텍처팀', preset: 'provider-native-only', adoption: '64%', rollout: '내일 09:00', note: 'auth skip 금지' },
    { team: '현장기술지원팀', preset: 'field-observe', adoption: '53%', rollout: '내일 11:00', note: '현장 패턴 관찰 전용' }
  ];

  const trustSurface = [
    { label: '공식 지원', value: 18 },
    { label: '문서화 패턴', value: 9 },
    { label: '현장 패턴', value: 7 },
    { label: '미확정', value: 4 }
  ];

  return {
    pages,
    kpis,
    providers,
    models,
    gateways,
    compatibilityMatrix,
    routeRules,
    fallbackChain,
    taskRoutes,
    transforms,
    traces,
    timeline,
    incidents,
    knowledgeBase,
    playbook,
    setupChecklist,
    presets,
    trustSurface,
    generatedAt: now.format('YYYY-MM-DD HH:mm')
  };
})();

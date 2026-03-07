// API Router - Mock Data
// 목업 데이터: 현실적인 한국어 + 실제 API 패턴

const AppData = {

  // === 프로바이더 목록 ===
  providers: [
    {
      id: 'openai',
      name: 'OpenAI',
      shortName: 'OAI',
      color: '#10A37F',
      status: 'active',
      keyCount: 4,
      activeKeys: 3,
      totalRequests: 284320,
      avgLatency: 312,
      errorRate: 0.8,
      models: ['gpt-4o', 'gpt-4o-mini', 'gpt-4-turbo', 'text-embedding-3-large'],
      rateLimit: '90,000 TPM'
    },
    {
      id: 'anthropic',
      name: 'Anthropic',
      shortName: 'ANC',
      color: '#CC785C',
      status: 'active',
      keyCount: 3,
      activeKeys: 3,
      totalRequests: 156890,
      avgLatency: 428,
      errorRate: 0.2,
      models: ['claude-opus-4-5', 'claude-sonnet-4-5', 'claude-haiku-3-5'],
      rateLimit: '40,000 TPM'
    },
    {
      id: 'google',
      name: 'Google AI',
      shortName: 'GAI',
      color: '#4285F4',
      status: 'degraded',
      keyCount: 2,
      activeKeys: 1,
      totalRequests: 89240,
      avgLatency: 521,
      errorRate: 3.4,
      models: ['gemini-2.0-flash', 'gemini-1.5-pro', 'text-embedding-004'],
      rateLimit: '60,000 TPM'
    },
    {
      id: 'mistral',
      name: 'Mistral AI',
      shortName: 'MST',
      color: '#FF7000',
      status: 'active',
      keyCount: 2,
      activeKeys: 2,
      totalRequests: 42180,
      avgLatency: 198,
      errorRate: 0.1,
      models: ['mistral-large-latest', 'mistral-small-latest', 'codestral-latest'],
      rateLimit: '500,000 TPM'
    },
    {
      id: 'cohere',
      name: 'Cohere',
      shortName: 'COH',
      color: '#39594A',
      status: 'inactive',
      keyCount: 1,
      activeKeys: 0,
      totalRequests: 12400,
      avgLatency: 0,
      errorRate: 0,
      models: ['command-r-plus', 'command-r', 'embed-multilingual-v3.0'],
      rateLimit: '10,000 TPM'
    }
  ],

  // === API 키 목록 ===
  keys: [
    // OpenAI 키
    {
      id: 'key-001',
      providerId: 'openai',
      name: '프로덕션 GPT-4o 기본',
      keyValue: 'sk-proj-A7mK2nPqRs9vBxYcLf4eGhJdTuWiMoZn3Ep8kVjNrX5QbDgHyC',
      keyMasked: 'sk-proj-A7mK...gHyC',
      status: 'active',
      environment: 'production',
      createdAt: '2026-01-15',
      expiresAt: '2026-07-15',
      lastUsed: '2026-03-06 14:32:18',
      requestCount: 142680,
      errorCount: 1142,
      rateLimit: 45000,
      tags: ['production', 'gpt-4o', 'chat'],
      model: 'gpt-4o'
    },
    {
      id: 'key-002',
      providerId: 'openai',
      name: '스테이징 GPT-4o',
      keyValue: 'sk-proj-B8nL3oQrSt0wCyZdMg5fHiKeUvXjNpAo4Fq9lWkOrY6RcEhIzD',
      keyMasked: 'sk-proj-B8nL...IzD',
      status: 'active',
      environment: 'staging',
      createdAt: '2026-02-01',
      expiresAt: '2026-08-01',
      lastUsed: '2026-03-06 10:15:44',
      requestCount: 28940,
      errorCount: 231,
      rateLimit: 20000,
      tags: ['staging', 'gpt-4o'],
      model: 'gpt-4o'
    },
    {
      id: 'key-003',
      providerId: 'openai',
      name: '임베딩 전용 키',
      keyValue: 'sk-proj-C9oM4pRsSu1xDzAeNh6gIjLfVwYkOpBp5Gr0mXlPsZ7SdFiJaE',
      keyMasked: 'sk-proj-C9oM...JaE',
      status: 'active',
      environment: 'production',
      createdAt: '2025-12-10',
      expiresAt: '2026-06-10',
      lastUsed: '2026-03-06 13:58:02',
      requestCount: 112700,
      errorCount: 890,
      rateLimit: 30000,
      tags: ['embedding', 'text-embedding-3-large'],
      model: 'text-embedding-3-large'
    },
    {
      id: 'key-004',
      providerId: 'openai',
      name: '개발용 GPT-4o-mini',
      keyValue: 'sk-proj-D0pN5qStTv2yEaBfOi7hJkMgWxZlPqCq6Hs1nYmQuA8TeGjKbF',
      keyMasked: 'sk-proj-D0pN...KbF',
      status: 'inactive',
      environment: 'development',
      createdAt: '2025-11-20',
      expiresAt: null,
      lastUsed: '2026-02-14 09:20:11',
      requestCount: 18420,
      errorCount: 148,
      rateLimit: 10000,
      tags: ['dev', 'gpt-4o-mini'],
      model: 'gpt-4o-mini'
    },
    // Anthropic 키
    {
      id: 'key-005',
      providerId: 'anthropic',
      name: 'Claude Opus 프로덕션',
      keyValue: 'ANTHROPIC_KEY_sk-ant-api03-A4kM7nPqRs2vBxYcLf8eGhJd-xFT9uwp1mN3op8kVjNrX5Qb',
      keyMasked: 'sk-ant-api03-A4kM...5Qb',
      status: 'active',
      environment: 'production',
      createdAt: '2026-01-20',
      expiresAt: null,
      lastUsed: '2026-03-06 14:28:55',
      requestCount: 84320,
      errorCount: 168,
      rateLimit: 20000,
      tags: ['production', 'claude-opus'],
      model: 'claude-opus-4-5'
    },
    {
      id: 'key-006',
      providerId: 'anthropic',
      name: 'Claude Sonnet 로드밸런싱 A',
      keyValue: 'ANTHROPIC_KEY_sk-ant-api03-B5lN8oQrSt3wCyZdMg9fHiKe-yGU0vxq2nO4pq9lWkOrY6Rc',
      keyMasked: 'sk-ant-api03-B5lN...6Rc',
      status: 'active',
      environment: 'production',
      createdAt: '2026-02-05',
      expiresAt: null,
      lastUsed: '2026-03-06 14:31:42',
      requestCount: 43280,
      errorCount: 86,
      rateLimit: 20000,
      tags: ['production', 'claude-sonnet', 'load-balance'],
      model: 'claude-sonnet-4-5'
    },
    {
      id: 'key-007',
      providerId: 'anthropic',
      name: 'Claude Sonnet 로드밸런싱 B',
      keyValue: 'ANTHROPIC_KEY_sk-ant-api03-C6mO9pRsSu4xDzAeNh0gIjLf-zHV1wyr3oP5qr0mXlPsZ7Sd',
      keyMasked: 'sk-ant-api03-C6mO...7Sd',
      status: 'active',
      environment: 'production',
      createdAt: '2026-02-05',
      expiresAt: null,
      lastUsed: '2026-03-06 14:30:19',
      requestCount: 29290,
      errorCount: 58,
      rateLimit: 20000,
      tags: ['production', 'claude-sonnet', 'load-balance'],
      model: 'claude-sonnet-4-5'
    },
    // Google AI 키
    {
      id: 'key-008',
      providerId: 'google',
      name: 'Gemini Pro 기본',
      keyValue: 'AIzaSyD7nPqRs2vBxYcLf8eGhJdTuWiMoZn3Ep8kVjNrX5QbDgHyC',
      keyMasked: 'AIzaSyD7...HyC',
      status: 'degraded',
      environment: 'production',
      createdAt: '2025-12-01',
      expiresAt: '2026-06-01',
      lastUsed: '2026-03-06 11:42:18',
      requestCount: 56840,
      errorCount: 1932,
      rateLimit: 30000,
      tags: ['production', 'gemini-pro'],
      model: 'gemini-2.0-flash'
    },
    {
      id: 'key-009',
      providerId: 'google',
      name: 'Gemini Flash 백업',
      keyValue: 'AIzaSyE8oQrSt3wCyZdMg9fHiKeUvXjNpAo4Fq9lWkOrY6RcEhIzD',
      keyMasked: 'AIzaSyE8...IzD',
      status: 'inactive',
      environment: 'production',
      createdAt: '2026-01-08',
      expiresAt: '2026-07-08',
      lastUsed: '2026-03-01 08:12:33',
      requestCount: 32400,
      errorCount: 288,
      rateLimit: 30000,
      tags: ['backup', 'gemini-flash'],
      model: 'gemini-2.0-flash'
    },
    // Mistral 키
    {
      id: 'key-010',
      providerId: 'mistral',
      name: 'Mistral Large 프로덕션',
      keyValue: 'MST_PROD_7f4a2b9c1d8e3f6a5b0c7d4e1f8a2b5c9d6e3f0a7b4c1d8e5f2a9b6c3d',
      keyMasked: 'MST_PROD_7f4a...3d',
      status: 'active',
      environment: 'production',
      createdAt: '2026-01-25',
      expiresAt: null,
      lastUsed: '2026-03-06 14:15:08',
      requestCount: 28640,
      errorCount: 28,
      rateLimit: 250000,
      tags: ['production', 'mistral-large'],
      model: 'mistral-large-latest'
    },
    {
      id: 'key-011',
      providerId: 'mistral',
      name: 'Codestral 코드 생성',
      keyValue: 'MST_CODE_8g5b3c0d2e9f4g7b1d8e5f2g9h6i3j0k7l4m1n8o5p2q9r6s3t0u',
      keyMasked: 'MST_CODE_8g5b...0u',
      status: 'active',
      environment: 'production',
      createdAt: '2026-02-10',
      expiresAt: null,
      lastUsed: '2026-03-06 13:44:22',
      requestCount: 13540,
      errorCount: 14,
      rateLimit: 250000,
      tags: ['production', 'codestral', 'code-gen'],
      model: 'codestral-latest'
    },
    // Cohere 키
    {
      id: 'key-012',
      providerId: 'cohere',
      name: 'Command R+ 이전 키',
      keyValue: 'COH_KEY_9h6c4d1e3f0g8c2e9f6g3h0i7j4k1l8m5n2o9p6q3r0s7t4u1v8w',
      keyMasked: 'COH_KEY_9h6c...8w',
      status: 'inactive',
      environment: 'production',
      createdAt: '2025-10-15',
      expiresAt: '2026-04-15',
      lastUsed: '2026-01-30 16:20:44',
      requestCount: 12400,
      errorCount: 248,
      rateLimit: 5000,
      tags: ['deprecated', 'command-r'],
      model: 'command-r-plus'
    }
  ],

  // === 라우팅 규칙 ===
  routingRules: [
    {
      id: 'rule-001',
      name: 'GPT-4o 채팅 우선 라우팅',
      priority: 1,
      status: 'active',
      conditions: [
        { type: 'model', value: 'gpt-4o' },
        { type: 'tag', value: 'chat' }
      ],
      strategy: 'primary-with-fallback',
      targetProvider: 'openai',
      targetKey: 'key-001',
      fallbackProvider: 'anthropic',
      fallbackKey: 'key-006',
      requestCount: 128420,
      matchRate: '45.2%',
      description: '채팅 요청을 OpenAI GPT-4o로 우선 처리하고, 실패 시 Claude Sonnet으로 자동 폴백'
    },
    {
      id: 'rule-002',
      name: 'Claude Sonnet 로드밸런싱',
      priority: 2,
      status: 'active',
      conditions: [
        { type: 'model', value: 'claude-sonnet' },
        { type: 'tag', value: 'production' }
      ],
      strategy: 'round-robin',
      targetProvider: 'anthropic',
      targetKeys: ['key-006', 'key-007'],
      requestCount: 72570,
      matchRate: '25.6%',
      description: '프로덕션 Claude Sonnet 요청을 두 키 사이에 라운드로빈으로 분산'
    },
    {
      id: 'rule-003',
      name: '코드 생성 특화 라우팅',
      priority: 3,
      status: 'active',
      conditions: [
        { type: 'tag', value: 'code-gen' },
        { type: 'model', value: 'codestral' }
      ],
      strategy: 'primary-only',
      targetProvider: 'mistral',
      targetKey: 'key-011',
      requestCount: 13540,
      matchRate: '4.8%',
      description: '코드 생성 태그가 있는 요청을 Mistral Codestral로 전용 라우팅'
    },
    {
      id: 'rule-004',
      name: 'Gemini 고속 처리 라우팅',
      priority: 4,
      status: 'degraded',
      conditions: [
        { type: 'model', value: 'gemini-flash' },
        { type: 'tag', value: 'batch' }
      ],
      strategy: 'primary-with-fallback',
      targetProvider: 'google',
      targetKey: 'key-008',
      fallbackProvider: 'openai',
      fallbackKey: 'key-002',
      requestCount: 32180,
      matchRate: '11.3%',
      description: '배치 처리 요청을 Gemini Flash로 고속 처리 (현재 성능 저하 상태)'
    },
    {
      id: 'rule-005',
      name: '임베딩 전용 라우팅',
      priority: 5,
      status: 'active',
      conditions: [
        { type: 'tag', value: 'embedding' }
      ],
      strategy: 'primary-only',
      targetProvider: 'openai',
      targetKey: 'key-003',
      requestCount: 112700,
      matchRate: '39.7%',
      description: '모든 임베딩 요청을 text-embedding-3-large 전용 키로 처리'
    },
    {
      id: 'rule-006',
      name: '비용 절감 GPT-4o-mini',
      priority: 6,
      status: 'inactive',
      conditions: [
        { type: 'tag', value: 'low-cost' },
        { type: 'model', value: 'gpt-4o-mini' }
      ],
      strategy: 'primary-only',
      targetProvider: 'openai',
      targetKey: 'key-004',
      requestCount: 0,
      matchRate: '0%',
      description: '비용 최적화가 필요한 요청에 GPT-4o-mini 사용 (현재 비활성)'
    },
    {
      id: 'rule-007',
      name: '기본 폴백 규칙',
      priority: 99,
      status: 'active',
      conditions: [],
      strategy: 'primary-with-fallback',
      targetProvider: 'openai',
      targetKey: 'key-001',
      fallbackProvider: 'anthropic',
      fallbackKey: 'key-005',
      requestCount: 25310,
      matchRate: '8.9%',
      description: '위 규칙에 매칭되지 않는 모든 요청의 기본 처리 규칙'
    }
  ],

  // === 최근 요청 활동 ===
  recentActivity: [
    { type: 'success', text: 'GPT-4o 요청 정상 처리 (latency: 287ms)', time: '14:32:18', provider: 'OpenAI' },
    { type: 'warning', text: 'Gemini API 응답 지연 감지 (latency: 3,420ms)', time: '14:28:55', provider: 'Google AI' },
    { type: 'success', text: 'Claude Sonnet 로드밸런싱 자동 전환 완료', time: '14:15:08', provider: 'Anthropic' },
    { type: 'error', text: 'Gemini Flash 연결 오류 (HTTP 503)', time: '14:10:22', provider: 'Google AI' },
    { type: 'success', text: 'Codestral 코드 생성 요청 처리 (latency: 198ms)', time: '13:58:02', provider: 'Mistral' },
    { type: 'info', text: '임베딩 배치 요청 완료 (1,240건 처리)', time: '13:44:22', provider: 'OpenAI' },
    { type: 'warning', text: 'OpenAI Rate Limit 사용량 78% 초과', time: '13:30:14', provider: 'OpenAI' },
    { type: 'success', text: '라우팅 규칙 #2 자동 로드밸런싱 동작', time: '13:15:44', provider: 'Anthropic' }
  ],

  // === 시스템 요약 ===
  summary: {
    totalKeys: 12,
    activeKeys: 8,
    inactiveKeys: 3,
    degradedKeys: 1,
    totalProviders: 5,
    activeProviders: 4,
    totalRequestsToday: 584340,
    avgLatency: 336,
    errorRate: 1.2,
    alerts: [
      { id: 'alert-001', type: 'warning', message: 'Gemini API 응답 시간이 비정상적으로 높습니다 (평균 521ms). 키 key-008 상태 확인이 필요합니다.', dismissible: true },
      { id: 'alert-002', type: 'warning', message: 'key-003 (임베딩 전용) 만료 예정: 96일 남음 (2026-06-10)', dismissible: true }
    ]
  },

  // === 컴플라이언스 설정 ===
  compliance: {
    score: 87,
    ipWhitelist: ['10.0.1.0/24', '10.0.2.0/24', '192.168.100.50', '203.0.113.0/28'],
    rateLimitEnabled: true,
    rateLimitMax: 1000,
    rateLimitWindow: 60,
    logRetentionDays: 90,
    encryptionEnabled: true,
    auditLogEnabled: true,
    dlpEnabled: false,
    keyRotationDays: 180,
    settings: {
      maskResponsePII: true,
      blockPromptInjection: true,
      enforceContentFilter: false,
      requireRequestSignature: true,
      allowedModels: ['gpt-4o', 'gpt-4o-mini', 'claude-opus-4-5', 'claude-sonnet-4-5', 'gemini-2.0-flash', 'mistral-large-latest']
    }
  }
};

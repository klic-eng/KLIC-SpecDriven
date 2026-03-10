window.PROTOTYPE_DATA = {
  summary: { activeRoutes: 28, authRisk: 3, fallbackRate: '6.8%', monthlyCost: '1,284,000원' },
  providers: [
    { name: 'Claude Router', status: '연결 정상', token: '만료 6일 전', scope: '충분', model: 'claude-opus-4-6' },
    { name: 'OpenAI Gateway', status: '401 증가', token: '재인증 필요', scope: 'scope 부족', model: 'gpt-5.4' },
    { name: 'Gemini Bridge', status: '429 증가', token: '정상', scope: '충분', model: 'gemini-3-pro' }
  ],
  routes: [
    { name: 'premium-code-review', priority: 1, fallback: 'enabled', provider: 'Claude Router', status: '연결 정상' },
    { name: 'cost-saver-draft', priority: 2, fallback: 'enabled', provider: 'Gemini Bridge', status: '429 증가' },
    { name: 'oauth-fix-fastlane', priority: 1, fallback: 'disabled', provider: 'OpenAI Gateway', status: 'scope 부족' }
  ],
  logs: [
    { id: 'req_240307_1021', route: 'premium-code-review', code: 200, latency: '1.2s', stage: '완료' },
    { id: 'req_240307_1018', route: 'oauth-fix-fastlane', code: 401, latency: '0.4s', stage: '인증 실패' },
    { id: 'req_240307_1011', route: 'cost-saver-draft', code: 429, latency: '2.1s', stage: 'fallback 전환' }
  ]
};

import { useState } from 'react';
import { MermaidDiagram } from '../components/common/MermaidDiagram';
import { CytoscapeDiagram } from '../components/diagram/CytoscapeDiagram';
import { D3Diagram } from '../components/diagram/D3Diagram';
import { ReactFlowDiagram } from '../components/diagram/ReactFlowDiagram';

interface CompareData {
  id: string;
  name: string;
  nameKo: string;
  requirements: number;
}

const phase1Data: CompareData = {
  id: 'phase-1-auth',
  name: 'Authentication & Authorization',
  nameKo: '인증/권한 시스템',
  requirements: 39,
};

const phase2Data: CompareData = {
  id: 'phase-2-content',
  name: 'Content Management',
  nameKo: '콘텐츠 관리 시스템',
  requirements: 44,
};

// Phase 1: Mermaid
const phase1Mermaid = `graph TB
    subgraph "Phase 1: 인증/권한 시스템"
        A[회원 관리] --> B[로그인/로그아웃]
        A --> C[권한 관리]
        B --> D[JWT 토큰]
        B --> E[세션 관리]
        C --> F[RBAC]
        C --> G[메뉴 권한]
        A --> H[회원 승인/반려]
        A --> I[비밀번호 관리]
        D --> J[토큰 갱신]
        E --> K[타임아웃]
        style A fill:#e1f5ff
        style B fill:#fff4e6
        style C fill:#f0f9ff
        style D fill:#fef3c7
        style F fill:#dcfce7
    end
`;

// Phase 2: Mermaid
const phase2Mermaid = `graph TB
    subgraph "Phase 2: 콘텐츠 관리 시스템"
        A[메뉴 관리] --> B[트리 구조]
        A --> C[메뉴 권한]
        D[게시판 관리] --> E[게시판 유형]
        D --> F[게시판 권한]
        G[게시글 관리] --> H[WYSIWYG]
        G --> I[댓글]
        G --> J[공지사항]
        K[파일 관리] --> L[업로드]
        K --> M[이미지 리사이징]
        B --> N[메뉴 순서]
        E --> O[게시판 설정]
        style A fill:#e1f5ff
        style D fill:#fff4e6
        style G fill:#f0f9ff
        style K fill:#fef3c7
    end
`;

// Phase 1: Cytoscape
const phase1Cytoscape = {
  nodes: [
    { data: { id: 'member', label: '회원 관리', type: 'core' } },
    { data: { id: 'login', label: '로그인/로그아웃', type: 'feature' } },
    { data: { id: 'auth', label: '권한 관리', type: 'feature' } },
    { data: { id: 'jwt', label: 'JWT 토큰', type: 'tech' } },
    { data: { id: 'session', label: '세션 관리', type: 'tech' } },
    { data: { id: 'rbac', label: 'RBAC', type: 'tech' } },
    { data: { id: 'menu-auth', label: '메뉴 권한', type: 'feature' } },
    { data: { id: 'approval', label: '회원 승인/반려', type: 'feature' } },
    { data: { id: 'password', label: '비밀번호 관리', type: 'feature' } },
  ],
  edges: [
    { data: { source: 'member', target: 'login' } },
    { data: { source: 'member', target: 'auth' } },
    { data: { source: 'login', target: 'jwt' } },
    { data: { source: 'login', target: 'session' } },
    { data: { source: 'auth', target: 'rbac' } },
    { data: { source: 'auth', target: 'menu-auth' } },
    { data: { source: 'member', target: 'approval' } },
    { data: { source: 'member', target: 'password' } },
  ],
};

// Phase 2: Cytoscape
const phase2Cytoscape = {
  nodes: [
    { data: { id: 'menu', label: '메뉴 관리', type: 'core' } },
    { data: { id: 'tree', label: '트리 구조', type: 'feature' } },
    { data: { id: 'menu-perm', label: '메뉴 권한', type: 'feature' } },
    { data: { id: 'board', label: '게시판 관리', type: 'core' } },
    { data: { id: 'board-type', label: '게시판 유형', type: 'feature' } },
    { data: { id: 'board-auth', label: '게시판 권한', type: 'feature' } },
    { data: { id: 'post', label: '게시글 관리', type: 'core' } },
    { data: { id: 'editor', label: 'WYSIWYG', type: 'tech' } },
    { data: { id: 'comment', label: '댓글', type: 'feature' } },
    { data: { id: 'notice', label: '공지사항', type: 'feature' } },
    { data: { id: 'file', label: '파일 관리', type: 'core' } },
    { data: { id: 'upload', label: '업로드', type: 'feature' } },
    { data: { id: 'resize', label: '이미지 리사이징', type: 'feature' } },
  ],
  edges: [
    { data: { source: 'menu', target: 'tree' } },
    { data: { source: 'menu', target: 'menu-perm' } },
    { data: { source: 'board', target: 'board-type' } },
    { data: { source: 'board', target: 'board-auth' } },
    { data: { source: 'post', target: 'editor' } },
    { data: { source: 'post', target: 'comment' } },
    { data: { source: 'post', target: 'notice' } },
    { data: { source: 'file', target: 'upload' } },
    { data: { source: 'file', target: 'resize' } },
  ],
};

// Phase 1: D3 데이터 (트리 구조)
const phase1D3 = {
  id: 'root',
  label: 'Phase 1',
  type: 'core',
  children: [
    {
      id: 'member',
      label: '회원 관리',
      type: 'core',
      children: [
        { id: 'login', label: '로그인', type: 'feature', children: [
          { id: 'jwt', label: 'JWT', type: 'tech' },
          { id: 'session', label: '세션', type: 'tech' },
        ]},
        { id: 'auth', label: '권한', type: 'feature', children: [
          { id: 'rbac', label: 'RBAC', type: 'tech' },
          { id: 'menu-auth', label: '메뉴권한', type: 'feature' },
        ]},
        { id: 'password', label: '비밀번호', type: 'feature' },
        { id: 'approval', label: '승인', type: 'feature' },
      ],
    },
  ],
};

// Phase 2: D3 데이터
const phase2D3 = {
  id: 'root',
  label: 'Phase 2',
  type: 'core',
  children: [
    {
      id: 'menu',
      label: '메뉴 관리',
      type: 'core',
      children: [
        { id: 'tree', label: '트리', type: 'feature' },
        { id: 'menu-perm', label: '권한', type: 'feature' },
      ],
    },
    {
      id: 'board',
      label: '게시판',
      type: 'core',
      children: [
        { id: 'board-type', label: '유형', type: 'feature' },
        { id: 'post', label: '게시글', type: 'core', children: [
          { id: 'editor', label: '에디터', type: 'tech' },
          { id: 'comment', label: '댓글', type: 'feature' },
        ]},
      ],
    },
    {
      id: 'file',
      label: '파일',
      type: 'core',
      children: [
        { id: 'upload', label: '업로드', type: 'feature' },
        { id: 'resize', label: '리사이징', type: 'feature' },
      ],
    },
  ],
};

// Phase 1: React Flow 데이터
const phase1ReactFlow = {
  nodes: [
    { id: 'member', position: { x: 250, y: 0 }, data: { label: '회원 관리', type: 'core' } },
    { id: 'login', position: { x: 100, y: 100 }, data: { label: '로그인', type: 'feature' } },
    { id: 'auth', position: { x: 400, y: 100 }, data: { label: '권한', type: 'feature' } },
    { id: 'jwt', position: { x: 50, y: 200 }, data: { label: 'JWT', type: 'tech' } },
    { id: 'session', position: { x: 150, y: 200 }, data: { label: '세션', type: 'tech' } },
    { id: 'rbac', position: { x: 350, y: 200 }, data: { label: 'RBAC', type: 'tech' } },
    { id: 'menu-auth', position: { x: 450, y: 200 }, data: { label: '메뉴권한', type: 'feature' } },
    { id: 'password', position: { x: 250, y: 200 }, data: { label: '비밀번호', type: 'feature' } },
    { id: 'approval', position: { x: 250, y: 300 }, data: { label: '승인', type: 'feature' } },
  ],
  edges: [
    { id: 'member-login', source: 'member', target: 'login' },
    { id: 'member-auth', source: 'member', target: 'auth' },
    { id: 'login-jwt', source: 'login', target: 'jwt' },
    { id: 'login-session', source: 'login', target: 'session' },
    { id: 'auth-rbac', source: 'auth', target: 'rbac' },
    { id: 'auth-menu', source: 'auth', target: 'menu-auth' },
    { id: 'member-password', source: 'member', target: 'password' },
    { id: 'member-approval', source: 'member', target: 'approval' },
  ],
};

// Phase 2: React Flow 데이터
const phase2ReactFlow = {
  nodes: [
    { id: 'menu', position: { x: 100, y: 0 }, data: { label: '메뉴', type: 'core' } },
    { id: 'board', position: { x: 350, y: 0 }, data: { label: '게시판', type: 'core' } },
    { id: 'file', position: { x: 600, y: 0 }, data: { label: '파일', type: 'core' } },
    { id: 'tree', position: { x: 50, y: 100 }, data: { label: '트리', type: 'feature' } },
    { id: 'menu-perm', position: { x: 150, y: 100 }, data: { label: '권한', type: 'feature' } },
    { id: 'board-type', position: { x: 300, y: 100 }, data: { label: '유형', type: 'feature' } },
    { id: 'post', position: { x: 400, y: 100 }, data: { label: '게시글', type: 'core' } },
    { id: 'upload', position: { x: 550, y: 100 }, data: { label: '업로드', type: 'feature' } },
    { id: 'resize', position: { x: 650, y: 100 }, data: { label: '리사이징', type: 'feature' } },
    { id: 'editor', position: { x: 350, y: 200 }, data: { label: '에디터', type: 'tech' } },
    { id: 'comment', position: { x: 450, y: 200 }, data: { label: '댓글', type: 'feature' } },
  ],
  edges: [
    { id: 'menu-tree', source: 'menu', target: 'tree' },
    { id: 'menu-perm', source: 'menu', target: 'menu-perm' },
    { id: 'board-type', source: 'board', target: 'board-type' },
    { id: 'board-post', source: 'board', target: 'post' },
    { id: 'file-upload', source: 'file', target: 'upload' },
    { id: 'file-resize', source: 'file', target: 'resize' },
    { id: 'post-editor', source: 'post', target: 'editor' },
    { id: 'post-comment', source: 'post', target: 'comment' },
  ],
};

export function DiagramCompare() {
  const [selectedPhase, setSelectedPhase] = useState<'phase1' | 'phase2'>('phase1');
  const [selectedTool, setSelectedTool] = useState<'all' | 'mermaid' | 'cytoscape' | 'd3' | 'reactflow'>('all');

  const currentData = selectedPhase === 'phase1' ? phase1Data : phase2Data;
  const currentMermaid = selectedPhase === 'phase1' ? phase1Mermaid : phase2Mermaid;
  const currentCytoscape = selectedPhase === 'phase1' ? phase1Cytoscape : phase2Cytoscape;
  const currentD3 = selectedPhase === 'phase1' ? phase1D3 : phase2D3;
  const currentReactFlow = selectedPhase === 'phase1' ? phase1ReactFlow : phase2ReactFlow;

  return (
    <div className="p-6 max-w-[1800px] mx-auto">
      {/* 헤더 */}
      <div className="mb-6">
        <h1 className="text-3xl font-bold text-gray-900 dark:text-white mb-2">
          다이어그램 라이브러리 4종 비교
        </h1>
        <p className="text-gray-600 dark:text-gray-400">
          Phase 1, 2 데이터를 활용한 Mermaid, Cytoscape.js, D3.js, React Flow 비교
        </p>
      </div>

      {/* 컨트롤 패널 */}
      <div className="mb-6 flex flex-wrap gap-4">
        {/* Phase 선택 */}
        <div className="flex items-center gap-2 bg-white dark:bg-gray-800 rounded-lg p-2 border border-gray-200 dark:border-gray-700">
          <span className="text-sm font-medium text-gray-700 dark:text-gray-300 px-2">Phase:</span>
          <button
            onClick={() => setSelectedPhase('phase1')}
            className={`px-4 py-2 rounded-lg font-medium transition-colors ${
              selectedPhase === 'phase1'
                ? 'bg-blue-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            Phase 1: 인증/권한
          </button>
          <button
            onClick={() => setSelectedPhase('phase2')}
            className={`px-4 py-2 rounded-lg font-medium transition-colors ${
              selectedPhase === 'phase2'
                ? 'bg-blue-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            Phase 2: 콘텐츠
          </button>
        </div>

        {/* 도구 선택 */}
        <div className="flex items-center gap-2 bg-white dark:bg-gray-800 rounded-lg p-2 border border-gray-200 dark:border-gray-700">
          <span className="text-sm font-medium text-gray-700 dark:text-gray-300 px-2">보기:</span>
          <button
            onClick={() => setSelectedTool('all')}
            className={`px-3 py-2 rounded-lg font-medium transition-colors ${
              selectedTool === 'all'
                ? 'bg-green-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            전체 비교
          </button>
          <button
            onClick={() => setSelectedTool('mermaid')}
            className={`px-3 py-2 rounded-lg font-medium transition-colors ${
              selectedTool === 'mermaid'
                ? 'bg-blue-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            Mermaid
          </button>
          <button
            onClick={() => setSelectedTool('cytoscape')}
            className={`px-3 py-2 rounded-lg font-medium transition-colors ${
              selectedTool === 'cytoscape'
                ? 'bg-purple-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            Cytoscape
          </button>
          <button
            onClick={() => setSelectedTool('d3')}
            className={`px-3 py-2 rounded-lg font-medium transition-colors ${
              selectedTool === 'd3'
                ? 'bg-orange-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            D3.js
          </button>
          <button
            onClick={() => setSelectedTool('reactflow')}
            className={`px-3 py-2 rounded-lg font-medium transition-colors ${
              selectedTool === 'reactflow'
                ? 'bg-cyan-500 text-white'
                : 'bg-gray-100 dark:bg-gray-700 text-gray-700 dark:text-gray-300 hover:bg-gray-200 dark:hover:bg-gray-600'
            }`}
          >
            React Flow
          </button>
        </div>
      </div>

      {/* Phase 정보 */}
      <div className="mb-6 bg-white dark:bg-gray-800 rounded-lg p-4 border border-gray-200 dark:border-gray-700">
        <div className="flex items-center justify-between">
          <div>
            <h2 className="text-xl font-bold text-gray-900 dark:text-white">{currentData.nameKo}</h2>
            <p className="text-gray-600 dark:text-gray-400">{currentData.name}</p>
          </div>
          <div className="text-right">
            <div className="text-3xl font-bold text-blue-500">{currentData.requirements}</div>
            <div className="text-sm text-gray-600 dark:text-gray-400">요구사항</div>
          </div>
        </div>
      </div>

      {/* 다이어그램 표시 영역 */}
      {selectedTool === 'all' ? (
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-8">
          {/* Mermaid */}
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
            <div className="bg-blue-500 text-white px-4 py-3">
              <h3 className="font-bold text-lg">1. Mermaid</h3>
              <p className="text-sm opacity-90">텍스트 기반 | 가볍고 간단</p>
            </div>
            <div className="p-4">
              <MermaidDiagram chart={currentMermaid} />
            </div>
          </div>

          {/* Cytoscape */}
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
            <div className="bg-purple-500 text-white px-4 py-3">
              <h3 className="font-bold text-lg">2. Cytoscape.js</h3>
              <p className="text-sm opacity-90">그래프 시각화 | 인터랙티브</p>
            </div>
            <div className="p-4">
              <CytoscapeDiagram data={currentCytoscape} />
            </div>
          </div>

          {/* D3.js */}
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
            <div className="bg-orange-500 text-white px-4 py-3">
              <h3 className="font-bold text-lg">3. D3.js</h3>
              <p className="text-sm opacity-90">데이터 시각화 | 고급 커스터마이징</p>
            </div>
            <div className="p-4">
              <D3Diagram data={currentD3} />
            </div>
          </div>

          {/* React Flow */}
          <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
            <div className="bg-cyan-500 text-white px-4 py-3">
              <h3 className="font-bold text-lg">4. React Flow</h3>
              <p className="text-sm opacity-90">React 전용 | 노드 에디터 최적</p>
            </div>
            <div className="p-4" style={{ height: '450px' }}>
              <ReactFlowDiagram data={currentReactFlow} />
            </div>
          </div>
        </div>
      ) : selectedTool === 'mermaid' ? (
        <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
          <div className="bg-blue-500 text-white px-4 py-3">
            <h3 className="font-bold text-lg">Mermaid</h3>
          </div>
          <div className="p-4">
            <MermaidDiagram chart={currentMermaid} />
          </div>
        </div>
      ) : selectedTool === 'cytoscape' ? (
        <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
          <div className="bg-purple-500 text-white px-4 py-3">
            <h3 className="font-bold text-lg">Cytoscape.js</h3>
          </div>
          <div className="p-4">
            <CytoscapeDiagram data={currentCytoscape} />
          </div>
        </div>
      ) : selectedTool === 'd3' ? (
        <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
          <div className="bg-orange-500 text-white px-4 py-3">
            <h3 className="font-bold text-lg">D3.js</h3>
          </div>
          <div className="p-4">
            <D3Diagram data={currentD3} />
          </div>
        </div>
      ) : (
        <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
          <div className="bg-cyan-500 text-white px-4 py-3">
            <h3 className="font-bold text-lg">React Flow</h3>
          </div>
          <div className="p-4" style={{ height: '450px' }}>
            <ReactFlowDiagram data={currentReactFlow} />
          </div>
        </div>
      )}

      {/* 상세 비교 테이블 */}
      <div className="bg-white dark:bg-gray-800 rounded-lg border border-gray-200 dark:border-gray-700 overflow-hidden">
        <div className="px-6 py-4 border-b border-gray-200 dark:border-gray-700">
          <h3 className="text-xl font-bold text-gray-900 dark:text-white">상세 비교 (4종)</h3>
        </div>
        <div className="overflow-x-auto">
          <table className="w-full">
            <thead className="bg-gray-50 dark:bg-gray-900">
              <tr>
                <th className="px-4 py-3 text-left text-xs font-medium text-gray-500 dark:text-gray-400 uppercase">
                  항목
                </th>
                <th className="px-4 py-3 text-left text-xs font-medium text-blue-600 dark:text-blue-400 uppercase">
                  Mermaid
                </th>
                <th className="px-4 py-3 text-left text-xs font-medium text-purple-600 dark:text-purple-400 uppercase">
                  Cytoscape.js
                </th>
                <th className="px-4 py-3 text-left text-xs font-medium text-orange-600 dark:text-orange-400 uppercase">
                  D3.js
                </th>
                <th className="px-4 py-3 text-left text-xs font-medium text-cyan-600 dark:text-cyan-400 uppercase">
                  React Flow
                </th>
              </tr>
            </thead>
            <tbody className="bg-white dark:bg-gray-800 divide-y divide-gray-200 dark:divide-gray-700">
              <tr>
                <td className="px-4 py-3 text-sm font-medium text-gray-900 dark:text-white">번들 크기</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">~200KB</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">~900KB</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">~250KB</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">~400KB</td>
              </tr>
              <tr>
                <td className="px-4 py-3 text-sm font-medium text-gray-900 dark:text-white">문법/데이터</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">텍스트 (Markdown)</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">JSON 객체</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">JS + SVG/DOM</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">React 컴포넌트</td>
              </tr>
              <tr>
                <td className="px-4 py-3 text-sm font-medium text-gray-900 dark:text-white">인터랙티브</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">기본</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">고급</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">최고급</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">고급</td>
              </tr>
              <tr>
                <td className="px-4 py-3 text-sm font-medium text-gray-900 dark:text-white">학습 곡선</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">낮음</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">중간</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">높음</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">중간</td>
              </tr>
              <tr>
                <td className="px-4 py-3 text-sm font-medium text-gray-900 dark:text-white">React 통합</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">래퍼 필요</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">래퍼 필요</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">수동 통합</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">네이티브 ✓</td>
              </tr>
              <tr>
                <td className="px-4 py-3 text-sm font-medium text-gray-900 dark:text-white">최적 용도</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">문서화</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">네트워크</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">커스텀 시각화</td>
                <td className="px-4 py-3 text-sm text-gray-600 dark:text-gray-400">워크플로우/에디터</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      {/* 추천 카드 */}
      <div className="mt-6 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <div className="bg-blue-50 dark:bg-blue-900/20 rounded-lg p-4 border border-blue-200 dark:border-blue-800">
          <h4 className="font-bold text-blue-900 dark:text-blue-300 mb-2">Mermaid</h4>
          <ul className="text-sm text-blue-800 dark:text-blue-400 space-y-1">
            <li>• 빠른 문서화</li>
            <li>• 간단한 플로우차트</li>
            <li>• Markdown 지원</li>
            <li>• 번들 최소화</li>
          </ul>
        </div>
        <div className="bg-purple-50 dark:bg-purple-900/20 rounded-lg p-4 border border-purple-200 dark:border-purple-800">
          <h4 className="font-bold text-purple-900 dark:text-purple-300 mb-2">Cytoscape.js</h4>
          <ul className="text-sm text-purple-800 dark:text-purple-400 space-y-1">
            <li>• 대규모 네트워크</li>
            <li>• 그래프 분석</li>
            <li>• 다양한 레이아웃</li>
            <li>• 생물정보학 등</li>
          </ul>
        </div>
        <div className="bg-orange-50 dark:bg-orange-900/20 rounded-lg p-4 border border-orange-200 dark:border-orange-800">
          <h4 className="font-bold text-orange-900 dark:text-orange-300 mb-2">D3.js</h4>
          <ul className="text-sm text-orange-800 dark:text-orange-400 space-y-1">
            <li>• 완전 커스터마이징</li>
            <li>• 복잡한 시각화</li>
            <li>• 데이터 저널리즘</li>
            <li>• SVG/DOM 직접 제어</li>
          </ul>
        </div>
        <div className="bg-cyan-50 dark:bg-cyan-900/20 rounded-lg p-4 border border-cyan-200 dark:border-cyan-800">
          <h4 className="font-bold text-cyan-900 dark:text-cyan-300 mb-2">React Flow</h4>
          <ul className="text-sm text-cyan-800 dark:text-cyan-400 space-y-1">
            <li>• React 프로젝트</li>
            <li>• 노드 에디터</li>
            <li>• 워크플로우 빌더</li>
            <li>• 자동 레이아웃</li>
          </ul>
        </div>
      </div>
    </div>
  );
}

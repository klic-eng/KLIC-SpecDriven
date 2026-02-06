// HADA Review Page - 인지적 사고 검토

import { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import {
  listReviews,
  createReview,
  deleteReview,
  executeAgent,
  type HadaReview,
  type AgentType,
  type ReviewTargetType,
} from '../api/hada';

// 에이전트 정보
const AGENTS = [
  { type: 'inverter' as AgentType, name: 'The Inverter', emoji: '🛡️', color: 'red', description: '역전 사고 - 위험/실패 분석' },
  { type: 'reducer' as AgentType, name: 'The Reducer', emoji: '⚡', color: 'blue', description: '제1원리 - 사고 해체' },
  { type: 'moonshoter' as AgentType, name: 'The Moonshoter', emoji: '🚀', color: 'green', description: '10X 사고 - 질적 도약' },
  { type: 'governor' as AgentType, name: 'The Governor', emoji: '⚖️', color: 'yellow', description: '원칙 관리 - 시스템화' },
  { type: 'paradox' as AgentType, name: 'The Paradox', emoji: '🧩', color: 'purple', description: '조율 - 합성' },
];

export function HadaReview() {
  const queryClient = useQueryClient();
  const [selectedReview, setSelectedReview] = useState<HadaReview | null>(null);
  const [isCreating, setIsCreating] = useState(false);

  // 리뷰 목록 조회
  const { data: reviewsData, isLoading } = useQuery({
    queryKey: ['hada-reviews'],
    queryFn: listReviews,
  });

  // 리뷰 생성
  const createMutation = useMutation({
    mutationFn: (request: { targetType: ReviewTargetType; targetValue: string; task?: string }) => {
      if (request.targetType === 'spec') {
        return createReview({ target_type: 'spec', spec_name: request.targetValue, task: request.task });
      } else {
        return createReview({ target_type: 'code', code_paths: [request.targetValue], task: request.task });
      }
    },
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: ['hada-reviews'] });
      setSelectedReview(data);
      setIsCreating(false);
    },
  });

  // 리뷰 삭제
  const deleteMutation = useMutation({
    mutationFn: deleteReview,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['hada-reviews'] });
      if (selectedReview) {
        setSelectedReview(null);
      }
    },
  });

  const reviews = reviewsData?.reviews || [];

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500"></div>
      </div>
    );
  }

  return (
    <div className="container mx-auto px-4 py-8">
      {/* 헤더 */}
      <div className="mb-8">
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-3xl font-bold text-gray-900 dark:text-white">
              🧩 HADA Review
            </h1>
            <p className="text-gray-600 dark:text-gray-400 mt-2">
              인지적 사고 3단계 검토 시스템
            </p>
          </div>
          <button
            onClick={() => setIsCreating(true)}
            className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition"
          >
            + 새 리뷰
          </button>
        </div>
      </div>

      {/* 생성 폼 */}
      {isCreating && (
        <CreateReviewForm
          onSubmit={(data) => createMutation.mutate(data)}
          onCancel={() => setIsCreating(false)}
          isLoading={createMutation.isPending}
        />
      )}

      {/* 메인 콘텐츠 */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* 리뷰 목록 */}
        <div className="lg:col-span-1">
          <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-4">
            <h2 className="text-lg font-semibold mb-4 text-gray-900 dark:text-white">
              리뷰 목록 ({reviews.length})
            </h2>
            {reviews.length === 0 ? (
              <p className="text-gray-500 text-center py-8">리뷰가 없습니다</p>
            ) : (
              <div className="space-y-2 max-h-[600px] overflow-y-auto">
                {reviews.map((review) => (
                  <ReviewCard
                    key={review.id}
                    review={review}
                    isSelected={selectedReview?.id === review.id}
                    onClick={() => setSelectedReview(review)}
                    onDelete={() => deleteMutation.mutate(review.id)}
                  />
                ))}
              </div>
            )}
          </div>
        </div>

        {/* 리뷰 상세 또는 에이전트 실행 */}
        <div className="lg:col-span-2">
          {selectedReview ? (
            <ReviewDetail review={selectedReview} onClose={() => setSelectedReview(null)} />
          ) : (
            <AgentExecutionPanel />
          )}
        </div>
      </div>
    </div>
  );
}

// 리뷰 카드
function ReviewCard({
  review,
  isSelected,
  onClick,
  onDelete,
}: {
  review: HadaReview;
  isSelected: boolean;
  onClick: () => void;
  onDelete: () => void;
}) {
  const getStatusColor = () => {
    if (review.guardrail?.passed) return 'bg-green-100 text-green-800';
    return 'bg-yellow-100 text-yellow-800';
  };

  const formatDate = (dateStr: string) => {
    return new Date(dateStr).toLocaleString('ko-KR');
  };

  return (
    <div
      className={`p-3 rounded-lg border cursor-pointer transition ${
        isSelected
          ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20'
          : 'border-gray-200 dark:border-gray-700 hover:border-gray-300'
      }`}
      onClick={onClick}
    >
      <div className="flex items-start justify-between">
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2">
            <span className="font-medium text-gray-900 dark:text-white truncate">
              {review.target.type === 'spec' ? `📋 ${review.target.spec_name}` : `💻 ${review.target.code_paths?.[0]}`}
            </span>
            {review.guardrail && (
              <span className={`px-2 py-0.5 text-xs rounded-full ${getStatusColor()}`}>
                {review.guardrail.passed ? 'PASS' : 'REVIEW'}
              </span>
            )}
          </div>
          <p className="text-xs text-gray-500 mt-1">{formatDate(review.timestamp)}</p>
        </div>
        <button
          onClick={(e) => {
            e.stopPropagation();
            onDelete();
          }}
          className="text-gray-400 hover:text-red-500 transition"
        >
          ✕
        </button>
      </div>
    </div>
  );
}

// 리뷰 상세
function ReviewDetail({ review, onClose }: { review: HadaReview; onClose: () => void }) {
  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-6">
      <div className="flex items-center justify-between mb-6">
        <h2 className="text-xl font-bold text-gray-900 dark:text-white">
          리뷰 상세
        </h2>
        <button
          onClick={onClose}
          className="text-gray-400 hover:text-gray-600 dark:hover:text-gray-300"
        >
          ✕
        </button>
      </div>

      {/* 대상 정보 */}
      <div className="mb-6 p-4 bg-gray-50 dark:bg-gray-700 rounded-lg">
        <h3 className="font-semibold text-gray-900 dark:text-white mb-2">검토 대상</h3>
        <p className="text-gray-700 dark:text-gray-300">
          {review.target.type === 'spec' ? `스펙: ${review.target.spec_name}` : `코드: ${review.target.code_paths?.join(', ')}`}
        </p>
      </div>

      {/* 단계 결과 */}
      {review.phases.map((phase) => (
        <div key={phase.phase} className="mb-6">
          <h3 className="font-semibold text-gray-900 dark:text-white mb-3">
            Phase {phase.phase}
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
            {phase.options.map((option) => (
              <div
                key={option.id}
                className="p-3 border rounded-lg bg-gray-50 dark:bg-gray-700"
              >
                <h4 className="font-medium text-gray-900 dark:text-white">{option.title}</h4>
                <p className="text-sm text-gray-600 dark:text-gray-400 mt-1">{option.description}</p>
                <div className="mt-2 text-xs text-gray-500">
                  from: {option.from_agent}
                </div>
              </div>
            ))}
          </div>
        </div>
      ))}

      {/* 가드레일 결과 */}
      {review.guardrail && (
        <div className="mt-6 p-4 bg-gray-50 dark:bg-gray-700 rounded-lg">
          <h3 className="font-semibold text-gray-900 dark:text-white mb-3">
            가드레일 결과
          </h3>
          <div className="flex items-center gap-4 mb-3">
            <div className="text-2xl font-bold">
              {review.guardrail.passed ? '✅ PASS' : '⚠️ NEEDS_REVIEW'}
            </div>
            <div className="text-lg">
              점수: {Math.round(review.guardrail.score * 100)}%
            </div>
          </div>
          {review.guardrail.blockers.length > 0 && (
            <div className="mt-3">
              <h4 className="font-medium text-red-600 dark:text-red-400">블로커:</h4>
              <ul className="list-disc list-inside text-sm text-gray-700 dark:text-gray-300">
                {review.guardrail.blockers.map((blocker, i) => (
                  <li key={i}>{blocker}</li>
                ))}
              </ul>
            </div>
          )}
        </div>
      )}
    </div>
  );
}

// 생성 폼
function CreateReviewForm({
  onSubmit,
  onCancel,
  isLoading,
}: {
  onSubmit: (data: { targetType: ReviewTargetType; targetValue: string; task?: string }) => void;
  onCancel: () => void;
  isLoading: boolean;
}) {
  const [targetType, setTargetType] = useState<ReviewTargetType>('spec');
  const [targetValue, setTargetValue] = useState('');
  const [task, setTask] = useState('');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onSubmit({ targetType, targetValue, task: task || undefined });
  };

  return (
    <div className="mb-6 p-6 bg-white dark:bg-gray-800 rounded-lg shadow">
      <h2 className="text-xl font-bold text-gray-900 dark:text-white mb-4">새 리뷰 생성</h2>
      <form onSubmit={handleSubmit} className="space-y-4">
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            검토 대상 유형
          </label>
          <select
            value={targetType}
            onChange={(e) => setTargetType(e.target.value as ReviewTargetType)}
            className="w-full px-3 py-2 border rounded-lg focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600"
          >
            <option value="spec">스펙</option>
            <option value="code">코드</option>
          </select>
        </div>
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            {targetType === 'spec' ? '스펙 이름' : '코드 경로'}
          </label>
          <input
            type="text"
            value={targetValue}
            onChange={(e) => setTargetValue(e.target.value)}
            placeholder={targetType === 'spec' ? 'user-auth' : 'src/main.rs'}
            className="w-full px-3 py-2 border rounded-lg focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600"
            required
          />
        </div>
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            검토 과제 (선택)
          </label>
          <input
            type="text"
            value={task}
            onChange={(e) => setTask(e.target.value)}
            placeholder="검토할 과제나 질문"
            className="w-full px-3 py-2 border rounded-lg focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600"
          />
        </div>
        <div className="flex gap-3">
          <button
            type="submit"
            disabled={isLoading}
            className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition disabled:opacity-50"
          >
            {isLoading ? '생성 중...' : '생성'}
          </button>
          <button
            type="button"
            onClick={onCancel}
            className="px-4 py-2 border rounded-lg hover:bg-gray-50 dark:hover:bg-gray-700 transition"
          >
            취소
          </button>
        </div>
      </form>
    </div>
  );
}

// 에이전트 실행 패널
function AgentExecutionPanel() {
  const [selectedAgent, setSelectedAgent] = useState<AgentType | null>(null);
  const [task, setTask] = useState('');
  const [result, setResult] = useState<any>(null);

  const executeMutation = useMutation({
    mutationFn: (request: { agent: AgentType; task: string }) =>
      executeAgent({ agent: request.agent, task: request.task }),
    onSuccess: (data) => {
      setResult(data);
    },
  });

  if (selectedAgent && result) {
    return (
      <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-6">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-xl font-bold text-gray-900 dark:text-white">
            {result.emoji} {result.agent}
          </h2>
          <button
            onClick={() => {
              setSelectedAgent(null);
              setResult(null);
              setTask('');
            }}
            className="text-gray-400 hover:text-gray-600"
          >
            ✕
          </button>
        </div>
        <div className="prose dark:prose-invert max-w-none">
          <pre className="whitespace-pre-wrap text-sm bg-gray-50 dark:bg-gray-700 p-4 rounded-lg">
            {result.result.content}
          </pre>
        </div>
      </div>
    );
  }

  return (
    <div className="bg-white dark:bg-gray-800 rounded-lg shadow p-6">
      <h2 className="text-xl font-bold text-gray-900 dark:text-white mb-4">
        단일 에이전트 실행
      </h2>
      <div className="space-y-4">
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            에이전트 선택
          </label>
          <div className="grid grid-cols-2 md:grid-cols-3 gap-2">
            {AGENTS.map((agent) => (
              <button
                key={agent.type}
                onClick={() => setSelectedAgent(agent.type)}
                className={`p-3 rounded-lg border-2 text-center transition ${
                  selectedAgent === agent.type
                    ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20'
                    : 'border-gray-200 dark:border-gray-700 hover:border-gray-300'
                }`}
              >
                <div className="text-2xl mb-1">{agent.emoji}</div>
                <div className="text-sm font-medium text-gray-900 dark:text-white">
                  {agent.name}
                </div>
              </button>
            ))}
          </div>
        </div>
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            과제
          </label>
          <textarea
            value={task}
            onChange={(e) => setTask(e.target.value)}
            placeholder="분석할 과제를 입력하세요"
            rows={4}
            className="w-full px-3 py-2 border rounded-lg focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600"
          />
        </div>
        <button
          onClick={() => selectedAgent && executeMutation.mutate({ agent: selectedAgent, task })}
          disabled={!selectedAgent || !task || executeMutation.isPending}
          className="w-full px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition disabled:opacity-50"
        >
          {executeMutation.isPending ? '실행 중...' : '실행'}
        </button>
      </div>
    </div>
  );
}

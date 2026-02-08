import { FileText, CheckCircle, TrendingUp, MessageSquare, ShieldCheck, Brain } from 'lucide-react';

interface Props {
  onAction: (action: string) => void;
  disabled?: boolean;
}

const actions = [
  {
    id: 'understand',
    label: '스펙 이해하기',
    icon: FileText,
    color: 'bg-blue-500 hover:bg-blue-600',
  },
  {
    id: 'validate',
    label: '검증하기',
    icon: CheckCircle,
    color: 'bg-green-500 hover:bg-green-600',
  },
  {
    id: 'gap',
    label: '진행 확인',
    icon: TrendingUp,
    color: 'bg-purple-500 hover:bg-purple-600',
  },
  {
    id: 'compliance',
    label: '준수 검사',
    icon: ShieldCheck,
    color: 'bg-amber-500 hover:bg-amber-600',
  },
  {
    id: 'hada_think',
    label: 'HADA 분석',
    icon: Brain,
    color: 'bg-gradient-to-r from-pink-500 to-violet-500 hover:from-pink-600 hover:to-violet-600',
  },
  {
    id: 'review',
    label: '리뷰',
    icon: MessageSquare,
    color: 'bg-orange-500 hover:bg-orange-600',
  },
];

export function QuickActions({ onAction, disabled }: Props) {
  return (
    <div className="flex gap-2 px-4 py-3 bg-gray-100 dark:bg-gray-800 border-b border-gray-200 dark:border-gray-700 overflow-x-auto">
      {actions.map((action) => {
        const Icon = action.icon;
        return (
          <button
            key={action.id}
            onClick={() => onAction(action.id)}
            disabled={disabled}
            className={`flex items-center gap-2 px-4 py-2 rounded-full text-white text-sm font-medium transition-colors whitespace-nowrap disabled:opacity-50 disabled:cursor-not-allowed ${action.color}`}
          >
            <Icon className="w-4 h-4" />
            {action.label}
          </button>
        );
      })}
    </div>
  );
}

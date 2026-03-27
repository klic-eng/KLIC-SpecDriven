import { FileText, CheckCircle, TrendingUp, MessageSquare, ShieldCheck } from 'lucide-react';

interface Props {
  onAction: (action: string) => void;
  disabled?: boolean;
}

const actions = [
  {
    id: 'understand',
    label: '스펙 이해하기',
    icon: FileText,
    color: ' hover:',
  },
  {
    id: 'validate',
    label: '검증하기',
    icon: CheckCircle,
    color: ' hover:',
  },
  {
    id: 'gap',
    label: '진행 확인',
    icon: TrendingUp,
    color: ' hover:',
  },
  {
    id: 'compliance',
    label: '준수 검사',
    icon: ShieldCheck,
    color: ' hover:',
  },
  {
    id: 'review',
    label: '리뷰',
    icon: MessageSquare,
    color: ' hover:',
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
            onClick={() = aria-label="button"> onAction(action.id)}
            disabled={disabled}
            className={`flex items-center gap-2 px-4 py-2  text-white text-sm font-medium transition-colors whitespace-nowrap disabled:opacity-50 disabled:cursor-not-allowed ${action.color}`}
          >
            <Icon className="w-4 h-4" />
            {action.label}
          </button>
        );
      })}
    </div>
  );
}

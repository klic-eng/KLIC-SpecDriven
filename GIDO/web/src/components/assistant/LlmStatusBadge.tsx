interface LlmStatusBadgeProps {
  online: boolean;
  provider?: string;
  model?: string;
  onClick: () => void;
}

export function LlmStatusBadge({ online, provider, model, onClick }: LlmStatusBadgeProps) {
  const getStatusConfig = () => {
    if (!online || !provider) {
      return {
        text: '오프라인',
        bgColor: 'bg-gray-100 dark:bg-gray-700',
        textColor: 'text-gray-600 dark:text-gray-400',
        dotColor: 'bg-gray-400',
      };
    }

    const providerColors: Record<string, { bg: string; text: string }> = {
      zhipu: { bg: 'bg-blue-100 dark:bg-blue-900/30', text: 'text-blue-700 dark:text-blue-400' },
      openai: { bg: 'bg-green-100 dark:bg-green-900/30', text: 'text-green-700 dark:text-green-400' },
      anthropic: { bg: 'bg-purple-100 dark:bg-purple-900/30', text: 'text-purple-700 dark:text-purple-400' },
      gemini: { bg: 'bg-red-100 dark:bg-red-900/30', text: 'text-red-700 dark:text-red-400' },
    };

    const colors = providerColors[provider] || providerColors.zhipu;

    return {
      text: `${provider} 온라인`,
      bgColor: colors.bg,
      textColor: colors.text,
      dotColor: 'bg-green-500 animate-pulse',
    };
  };

  const config = getStatusConfig();

  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium transition-all ${config.bgColor} ${config.textColor} hover:opacity-80`}
      title={online ? `${provider} ${model} 연결됨 (클릭하여 새로고침)` : "로컬 모드 (클릭하여 새로고침)"}
     aria-label="button">
      <span className={`w-2 h-2 rounded-full ${config.dotColor}`} />
      {config.text}
    </button>
  );
}

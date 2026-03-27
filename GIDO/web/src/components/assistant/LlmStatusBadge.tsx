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
      zhipu: { bg: ' dark:/30', text: ' dark:' },
      openai: { bg: ' dark:/30', text: ' dark:' },
      anthropic: { bg: ' dark:/30', text: ' dark:' },
      gemini: { bg: ' dark:/30', text: ' dark:' },
    };

    const colors = providerColors[provider] || providerColors.zhipu;

    return {
      text: `${provider} 온라인`,
      bgColor: colors.bg,
      textColor: colors.text,
      dotColor: ' animate-pulse',
    };
  };

  const config = getStatusConfig();

  return (
    <button
      onClick={onClick}
      className={`flex items-center gap-1.5 px-2.5 py-1  text-xs font-medium transition-all ${config.bgColor} ${config.textColor} hover:opacity-80`}
      title={online ? `${provider} ${model} 연결됨 (클릭하여 새로고침)` : "로컬 모드 (클릭하여 새로고침)"}
     aria-label="button">
      <span className={`w-2 h-2  ${config.dotColor}`} />
      {config.text}
    </button>
  );
}

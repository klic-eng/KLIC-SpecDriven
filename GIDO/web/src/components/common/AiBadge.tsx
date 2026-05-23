import { Sparkles } from "lucide-react";
import { cn } from "@/lib/utils";

/**
 * AiBadge — AI 생성 콘텐츠 라벨
 *
 * fulfills: G-COR-CONST-006, K-LAW_004
 * K-LAW_004: AI가 생성한 콘텐츠에는 AI 기반임을 표시한다.
 */

interface AiBadgeProps {
  className?: string;
}

export function AiBadge({ className }: AiBadgeProps) {
  return (
    <span
      data-testid="ai-badge"
      aria-label="AI generated content"
      className={cn(
        "inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-medium",
        className,
      )}
      style={{
        backgroundColor: "var(--status-success)",
        color: "var(--text-on-brand)",
      }}
    >
      <Sparkles className="w-3 h-3" data-testid="ai-icon" />
      AI
    </span>
  );
}

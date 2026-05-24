import {
  Lightbulb,
  FileText,
  CheckCircle,
  Code,
  BarChart3,
  GitPullRequest,
  ShieldCheck,
  Lock,
  Rocket,
  Shield,
  FlaskConical,
  ShieldAlert,
  Hammer,
  TrendingUp,
  Zap,
  Brain,
  Link2,
  Palette,
  FileCheck,
  Clock,
  AlertTriangle,
  Timer,
  RefreshCw,
  FolderKanban,
  Activity,
  ListChecks,
  BadgeCheck,
} from "lucide-react";

/**
 * 단일 아이콘 레지스트리 — K-INV-001 (정규소스단일성)
 *
 * 모든 컴포넌트가 이 매핑을 참조한다.
 * 워크플로우 단계/엔진/KPI 아이콘 추가 시 이 파일만 수정.
 */

export const ICON_MAP: Record<
  string,
  React.ComponentType<{ className?: string; style?: React.CSSProperties }>
> = {
  Lightbulb,
  FileText,
  CheckCircle,
  Code,
  BarChart3,
  GitPullRequest,
  ShieldCheck,
  Lock,
  Rocket,
  Shield,
  FlaskConical,
  ShieldAlert,
  Hammer,
  TrendingUp,
  Zap,
  Brain,
  Link2,
  Palette,
  FileCheck,
  Clock,
  AlertTriangle,
  Timer,
  RefreshCw,
  FolderKanban,
  Activity,
  ListChecks,
  BadgeCheck,
};

export function resolveIcon(
  name: string,
): React.ComponentType<{ className?: string; style?: React.CSSProperties }> | undefined {
  return ICON_MAP[name];
}

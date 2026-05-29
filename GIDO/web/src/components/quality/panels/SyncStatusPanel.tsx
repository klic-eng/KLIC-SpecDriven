import { useMemo } from "react";
import { SyncStatusTree, type SyncNode } from "@/components/charts/SyncStatusTree";
import { KpiCard } from "@/components/dashboard/KpiCard";
import { useSync } from "@/hooks/useSync";
import { formatPercent } from "@/lib/number-format";

export function SyncStatusPanel() {
  const { data: syncResponse, isLoading, isError } = useSync();

  const syncItems: SyncNode[] = useMemo(() => {
    if (!syncResponse) return [];

    const children: SyncNode[] = [];
    if (syncResponse.implemented.length > 0) {
      children.push({ id: "sync-implemented", label: `구현됨 (${syncResponse.implemented.length})`, status: "synced" });
    }
    if (syncResponse.missing.length > 0) {
      children.push({ id: "sync-missing", label: `미구현 (${syncResponse.missing.length})`, status: "error" });
    }
    if (syncResponse.orphans.length > 0) {
      children.push({ id: "sync-orphans", label: `고아 코드 (${syncResponse.orphans.length})`, status: "pending" });
    }

    if (children.length === 0) return [];
    const rate = normalizeRate(syncResponse.status.rate);
    return [{
      id: "sync-root",
      label: `동기화 (${formatPercent(rate)})`,
      status: rate >= 90 ? "synced" : rate >= 70 ? "pending" : "error",
      children,
    }];
  }, [syncResponse]);

  if (isLoading) {
    return <div className="mt-4 p-6 text-sm" style={{ color: "var(--text-muted)" }}>로딩 중...</div>;
  }

  if (isError) {
    return <EmptySyncState>동기화 데이터를 가져올 수 없습니다</EmptySyncState>;
  }

  if (!syncResponse) {
    return <EmptySyncState>동기화 상태 데이터 없음</EmptySyncState>;
  }

  const rate = normalizeRate(syncResponse.status.rate);

  return (
    <section data-testid="sync-status-panel" className="mt-4 space-y-4">
      <div className="grid grid-cols-2 gap-3 md:grid-cols-4">
        <KpiCard label="동기화율" value={formatPercent(rate)} icon="RefreshCw" />
        <KpiCard label="구현됨" value={String(syncResponse.implemented.length)} icon="CheckCircle" />
        <KpiCard label="미구현" value={String(syncResponse.missing.length)} icon="AlertTriangle" />
        <KpiCard label="Orphan" value={String(syncResponse.orphans.length)} icon="GitPullRequest" />
      </div>
      {syncItems.length > 0 ? (
        <SyncStatusTree items={syncItems} title="동기화 상태" />
      ) : (
        <EmptySyncState>동기화 상태 데이터 없음</EmptySyncState>
      )}
    </section>
  );
}

function EmptySyncState({ children }: { children: React.ReactNode }) {
  return (
    <section
      className="mt-4 rounded-lg border p-8 text-center"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      <p className="text-sm" style={{ color: "var(--text-muted)" }}>{children}</p>
    </section>
  );
}

function normalizeRate(rate: number): number {
  return rate <= 1 ? rate * 100 : rate;
}

import { useState, useMemo } from "react";
import { X, Plus } from "lucide-react";
import type { CopulaNode, CopulaEdge } from "@/api/copula";

const ASSET_TYPES = [
  { value: "spec", label: "스펙" },
  { value: "requirement", label: "요구사항" },
  { value: "code", label: "코드" },
  { value: "test", label: "테스트" },
  { value: "component", label: "컴포넌트" },
  { value: "document", label: "문서" },
  { value: "issue", label: "이슈" },
];

const RELATION_TYPES = [
  { value: "implements", label: "구현 (implements)" },
  { value: "references", label: "참조 (references)" },
  { value: "validates", label: "검증 (validates)" },
  { value: "elaborates", label: "파생 (elaborates)" },
  { value: "includes", label: "포함 (includes)" },
];

const STATUSES = ["ACTIVE", "IN_PROGRESS", "VERIFIED", "STALE", "BLOCKED"] as const;

interface AddNodeModalProps {
  existingNodes: CopulaNode[];
  onAdd: (node: { node: CopulaNode; edge?: CopulaEdge }) => void;
  onClose: () => void;
}

export default function AddNodeModal({ existingNodes, onAdd, onClose }: AddNodeModalProps) {
  const [type, setType] = useState("spec");
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [status, setStatus] = useState<string>("ACTIVE");
  const [tags, setTags] = useState("");
  const [author, setAuthor] = useState("Copula Engine");
  const [targetId, setTargetId] = useState("");
  const [relationType, setRelationType] = useState("references");

  const typeCounts = useMemo(() => {
    const counts: Record<string, number> = {};
    for (const n of existingNodes) counts[n.node_type] = (counts[n.node_type] ?? 0) + 1;
    return counts;
  }, [existingNodes]);

  const autoId = useMemo(() => {
    const prefix = type.toUpperCase().slice(0, 4);
    const count = (typeCounts[type] ?? 0) + 1;
    return `${prefix}-${String(count).padStart(3, "0")}`;
  }, [type, typeCounts]);

  const handleSubmit = () => {
    if (!name.trim()) return;

    const tagList = tags
      .split(",")
      .map((t) => t.trim())
      .filter(Boolean)
      .map((t) => (t.startsWith("#") ? t : `#${t}`));

    const newNode: CopulaNode = {
      id: autoId,
      label: name.trim(),
      node_type: type,
      confidence: "high",
      confidence_score: 0.9,
      tier: null,
      domain: tagList[0]?.replace("#", "") ?? type,
      community: null,
      summary: description.trim() || `${name.trim()} 지식 자산`,
      source: "manual",
    };

    let edge: CopulaEdge | undefined;
    if (targetId) {
      edge = {
        id: `edge-${autoId}-${targetId}`,
        source: autoId,
        target: targetId,
        edge_type: relationType,
        confidence: "high",
        confidence_score: 0.85,
        evidence: null,
      };
    }

    onAdd({ node: newNode, edge });
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center" style={{ backgroundColor: "rgba(0,0,0,0.6)" }}>
      <div
        className="w-full max-w-lg rounded-lg border p-6 space-y-4 shadow-xl"
        style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
      >
        <div className="flex items-center justify-between">
          <h2 className="text-lg font-semibold" style={{ color: "var(--text-primary)" }}>지식 자산 추가</h2>
          <button onClick={onClose} className="p-1 rounded hover:bg-[var(--bg-elevated)]" style={{ color: "var(--text-muted)" }}>
            <X className="w-5 h-5" />
          </button>
        </div>

        <div className="grid gap-3">
          <div className="grid grid-cols-2 gap-3">
            <label className="flex flex-col gap-1 text-xs">
              <span style={{ color: "var(--text-muted)" }}>자산 유형</span>
              <select
                value={type}
                onChange={(e) => setType(e.target.value)}
                className="rounded border px-2 py-1.5 text-sm outline-none"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
              >
                {ASSET_TYPES.map((t) => (
                  <option key={t.value} value={t.value}>{t.label}</option>
                ))}
              </select>
            </label>
            <label className="flex flex-col gap-1 text-xs">
              <span style={{ color: "var(--text-muted)" }}>자산 ID (자동 생성)</span>
              <input
                readOnly
                value={autoId}
                className="rounded border px-2 py-1.5 text-sm outline-none opacity-60"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-secondary)" }}
              />
            </label>
          </div>

          <label className="flex flex-col gap-1 text-xs">
            <span style={{ color: "var(--text-muted)" }}>이름 *</span>
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="자산 이름 입력"
              className="rounded border px-2 py-1.5 text-sm outline-none"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
            />
          </label>

          <label className="flex flex-col gap-1 text-xs">
            <span style={{ color: "var(--text-muted)" }}>설명</span>
            <textarea
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              rows={2}
              placeholder="자산에 대한 설명"
              className="rounded border px-2 py-1.5 text-sm outline-none resize-none"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
            />
          </label>

          <div className="grid grid-cols-2 gap-3">
            <label className="flex flex-col gap-1 text-xs">
              <span style={{ color: "var(--text-muted)" }}>상태</span>
              <select
                value={status}
                onChange={(e) => setStatus(e.target.value)}
                className="rounded border px-2 py-1.5 text-sm outline-none"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
              >
                {STATUSES.map((s) => (
                  <option key={s} value={s}>{s}</option>
                ))}
              </select>
            </label>
            <label className="flex flex-col gap-1 text-xs">
              <span style={{ color: "var(--text-muted)" }}>태그 (콤마 구분)</span>
              <input
                value={tags}
                onChange={(e) => setTags(e.target.value)}
                placeholder="#auth, #security"
                className="rounded border px-2 py-1.5 text-sm outline-none"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
              />
            </label>
          </div>

          <label className="flex flex-col gap-1 text-xs">
            <span style={{ color: "var(--text-muted)" }}>작성자</span>
            <input
              value={author}
              onChange={(e) => setAuthor(e.target.value)}
              className="rounded border px-2 py-1.5 text-sm outline-none"
              style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
            />
          </label>

          {/* Relationship section */}
          <div className="rounded border p-3 space-y-2" style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)" }}>
            <span className="text-xs font-medium" style={{ color: "var(--text-secondary)" }}>기존 노드에 연결 (선택)</span>
            <div className="grid grid-cols-2 gap-2">
              <select
                value={targetId}
                onChange={(e) => setTargetId(e.target.value)}
                className="rounded border px-2 py-1 text-xs outline-none"
                style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
              >
                <option value="">연결 안 함</option>
                {existingNodes.slice(0, 100).map((n) => (
                  <option key={n.id} value={n.id}>{n.label} ({n.id})</option>
                ))}
              </select>
              {targetId && (
                <select
                  value={relationType}
                  onChange={(e) => setRelationType(e.target.value)}
                  className="rounded border px-2 py-1 text-xs outline-none"
                  style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-surface)", color: "var(--text-primary)" }}
                >
                  {RELATION_TYPES.map((r) => (
                    <option key={r.value} value={r.value}>{r.label}</option>
                  ))}
                </select>
              )}
            </div>
          </div>
        </div>

        <div className="flex justify-end gap-2 pt-2">
          <button
            onClick={onClose}
            className="rounded border px-4 py-2 text-sm"
            style={{ borderColor: "var(--border-default)", color: "var(--text-primary)" }}
          >
            취소
          </button>
          <button
            onClick={handleSubmit}
            disabled={!name.trim()}
            className="inline-flex items-center gap-1.5 rounded px-4 py-2 text-sm font-medium disabled:opacity-40"
            style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
          >
            <Plus className="w-4 h-4" />
            추가
          </button>
        </div>
      </div>
    </div>
  );
}

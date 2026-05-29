import { useState, useRef, useEffect } from "react";
import { Sparkles, ChevronDown, Loader2 } from "lucide-react";
import { copulaApi } from "@/api/copula";
import type { CopulaNode, CopulaEdge } from "@/api/copula";

interface AICopilotPanelProps {
  nodes: CopulaNode[];
  edges: CopulaEdge[];
  onGenerate: (result: { nodes: CopulaNode[]; edges: CopulaEdge[] }) => void;
}

interface LogEntry {
  step: number;
  message: string;
  done: boolean;
}

const STEPS: string[] = [
  "자연어 스펙 디코딩 및 구조적 의도 분석 중...",
  "Copula 엔진 API에 지식 생성 요청 중...",
  "Copula store에 지식 자산 노드/엣지 저장 중...",
  "Copula 엔진: 지식 그래프 연동 완료",
];

export default function AICopilotPanel({ nodes, onGenerate }: AICopilotPanelProps) {
  const [prompt, setPrompt] = useState("");
  const [isRunning, setIsRunning] = useState(false);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [collapsed, setCollapsed] = useState(false);
  const logRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (logRef.current) logRef.current.scrollTop = logRef.current.scrollHeight;
  }, [logs]);

  const handleGenerate = async () => {
    if (!prompt.trim() || isRunning) return;
    const query = prompt.trim();
    const anchorNodeId = nodes.find((node) => node.node_type.toLowerCase() === "spec")?.id ?? nodes[0]?.id ?? null;
    setIsRunning(true);
    setError(null);
    setLogs([{ step: 1, message: STEPS[0], done: true }]);

    try {
      setLogs(STEPS.slice(0, 2).map((message, index) => ({ step: index + 1, message, done: true })));
      const result = await copulaApi.generateWithAi({ prompt: query, anchor_node_id: anchorNodeId });
      setLogs(STEPS.map((message, index) => ({ step: index + 1, message, done: true })));
      onGenerate({ nodes: result.nodes, edges: result.edges });
      setPrompt("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Copula AI 연동에 실패했습니다.");
      setLogs((current) => [
        ...current,
        { step: current.length + 1, message: "Copula 엔진 API 호출 실패", done: false },
      ]);
    } finally {
      setIsRunning(false);
    }
  };

  if (collapsed) {
    return (
      <button
        onClick={() => setCollapsed(false)}
        className="fixed bottom-20 right-6 z-40 inline-flex items-center gap-1.5 rounded-full px-3 py-2 shadow-lg border"
        style={{ backgroundColor: "var(--brand-primary)", color: "white", borderColor: "var(--brand-primary)" }}
      >
        <Sparkles className="w-4 h-4" />
        <span className="text-xs font-medium">AI Copilot</span>
      </button>
    );
  }

  return (
    <div
      className="fixed bottom-20 right-6 z-40 w-72 rounded-lg border shadow-xl"
      style={{ backgroundColor: "var(--bg-surface)", borderColor: "var(--border-default)" }}
    >
      {/* Header */}
      <div
        className="flex items-center justify-between px-3 py-2 border-b rounded-t-lg"
        style={{ borderColor: "var(--border-default)", backgroundColor: "color-mix(in srgb, var(--brand-primary) 10%, var(--bg-surface))" }}
      >
        <div className="flex items-center gap-1.5">
          <Sparkles className="w-3.5 h-3.5" style={{ color: "var(--brand-primary)" }} />
          <span className="text-xs font-semibold" style={{ color: "var(--brand-primary)" }}>Copula AI Engine</span>
        </div>
        <button onClick={() => setCollapsed(true)} className="p-0.5 rounded hover:bg-[var(--bg-elevated)]" style={{ color: "var(--text-muted)" }}>
          <ChevronDown className="w-3.5 h-3.5" />
        </button>
      </div>

      {/* Input */}
      <div className="p-3 space-y-2">
        <textarea
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          placeholder="확장할 스펙이나 개발 시나리오를 설명하세요..."
          rows={2}
          disabled={isRunning}
          className="w-full rounded border px-2 py-1.5 text-xs outline-none resize-none disabled:opacity-50"
          style={{ borderColor: "var(--border-default)", backgroundColor: "var(--bg-elevated)", color: "var(--text-primary)" }}
        />
        <button
          onClick={handleGenerate}
          disabled={isRunning || !prompt.trim()}
          className="w-full inline-flex items-center justify-center gap-1.5 rounded px-3 py-1.5 text-xs font-medium disabled:opacity-40"
          style={{ backgroundColor: "var(--brand-primary)", color: "white" }}
        >
          {isRunning ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Sparkles className="w-3.5 h-3.5" />}
          Copula 자율 노드 생성
        </button>
        {error && (
          <p className="text-[10px]" role="alert" style={{ color: "var(--status-danger)" }}>
            {error}
          </p>
        )}
      </div>

      {/* Console log */}
      {logs.length > 0 && (
        <div
          ref={logRef}
          className="px-3 pb-3 max-h-36 overflow-y-auto space-y-1"
        >
          {logs.map((entry) => (
            <div key={entry.step} className="flex items-start gap-1.5 text-[10px] font-mono" style={{ color: "var(--text-muted)" }}>
              <span style={{ color: "var(--status-success)" }}>{">"}</span>
              <span>{entry.message}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

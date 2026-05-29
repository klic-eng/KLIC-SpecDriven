import { useEffect, useRef, useState } from "react";
import * as d3 from "d3";
import { Hand, LocateFixed, Maximize, Settings, ZoomIn, ZoomOut } from "lucide-react";
import type { GraphResponse } from "@/api/copula";

const PALETTE: Record<string, string> = {
  spec: "#a374ff", requirement: "#3d7bff", code: "#2ed47a",
  test: "#22d3ee", component: "#f5a623", document: "#b06bff",
  issue: "#ff8c1a", user: "#ff4d5e", external: "#14d9c4", platform: "#4f8cff",
  decision: "#d946ef", experiment: "#38bdf8", pattern: "#10b981",
  rule: "#f59e0b", concept: "#14d9c4", bug: "#ff8c1a",
  metric: "#84cc16", muse: "#10b981", plugin: "#4f8cff", knowledge: "#14d9c4", unknown: "#94a3b8",
};

const HUB_DEFS: { type: string; name: string; en: string; r: number }[] = [
  { type: "spec", name: "스펙", en: "Spec", r: 32 },
  { type: "requirement", name: "요구사항", en: "Requirement", r: 34 },
  { type: "code", name: "코드", en: "Code", r: 40 },
  { type: "test", name: "테스트", en: "Test", r: 36 },
  { type: "component", name: "컴포넌트", en: "Component", r: 30 },
  { type: "document", name: "문서", en: "Document", r: 38 },
  { type: "decision", name: "결정", en: "Decision", r: 31 },
  { type: "experiment", name: "실험", en: "Experiment", r: 31 },
  { type: "pattern", name: "패턴", en: "Pattern", r: 31 },
  { type: "rule", name: "규칙", en: "Rule", r: 31 },
  { type: "plugin", name: "플러그인", en: "Plugin", r: 31 },
  { type: "knowledge", name: "지식", en: "Knowledge", r: 31 },
  { type: "concept", name: "개념", en: "Concept", r: 31 },
  { type: "metric", name: "메트릭", en: "Metric", r: 31 },
  { type: "external", name: "외부 지식", en: "External", r: 31 },
  { type: "user", name: "사용자", en: "User", r: 32 },
  { type: "issue", name: "이슈", en: "Issue", r: 29 },
  { type: "bug", name: "버그", en: "Bug", r: 29 },
];

const EDGE_LABELS = ["구현", "참조", "검증", "포함", "관련", "정의", "생성", "사용"];
const SPEC_PATTERN = /\bG-([A-Z]+)-/i;
const SPEC_COLORS = ["#a374ff", "#3d7bff", "#2ed47a", "#f5a623", "#d946ef", "#14d9c4", "#84cc16", "#ff8c1a"];
const SPEC_LABELS: Record<string, string> = {
  SFR: "기능 요구사항",
  ECR: "시스템/배포",
  DAR: "데이터 요구사항",
  SIR: "인터페이스",
  PER: "성능",
  SER: "보안",
  QUR: "품질",
  STR: "표준",
  COR: "제약조건",
  TER: "테스트",
  PMR: "관리",
  PSR: "지원",
  UIR: "사용자 인터페이스",
  BIR: "업무/비즈니스",
  SNR: "시나리오",
  ACC: "접근성",
  INR: "통합",
  CNR: "호환성",
  PRR: "개인정보",
};
const KNOWLEDGE_LAYER_HUBS: Record<string, { name: string; en: string; color: string; r: number }> = {
  rule: { name: "Rule", en: "규칙 지식", color: PALETTE.rule, r: 31 },
  "gido-system": { name: "GIDO 시스템", en: "System", color: PALETTE.platform, r: 34 },
  copula: { name: "Copula", en: "GIDO Knowledge", color: PALETTE.external, r: 34 },
};
const KNOWLEDGE_LAYER_ORDER = ["rule", "gido-system", "copula"];
const CROSS_LINKS: [string, string][] = [
  ["spec", "requirement"], ["requirement", "code"], ["code", "test"],
  ["test", "component"], ["component", "document"], ["spec", "issue"],
  ["issue", "user"], ["user", "external"], ["external", "document"],
  ["code", "document"], ["requirement", "document"],
  ["spec", "code"], ["spec", "rule"], ["spec", "decision"],
  ["decision", "code"], ["rule", "code"], ["pattern", "code"],
  ["code", "experiment"], ["experiment", "metric"], ["bug", "code"],
  ["concept", "document"], ["concept", "spec"],
];

type DisplayOptionKey = "nodeLabels" | "edgeLabels" | "clusters" | "animation";

const DISPLAY_OPTIONS: { key: DisplayOptionKey; label: string }[] = [
  { key: "nodeLabels", label: "노드 레이블" },
  { key: "edgeLabels", label: "엣지 레이블" },
  { key: "clusters", label: "클러스터 표시" },
  { key: "animation", label: "애니메이션" },
];

const DEFAULT_DISPLAY_OPTIONS: Record<DisplayOptionKey, boolean> = {
  nodeLabels: true,
  edgeLabels: true,
  clusters: false,
  animation: false,
};

interface SimNode extends d3.SimulationNodeDatum {
  id: string; color: string; r: number;
  isCore?: boolean; isHub?: boolean; isSat?: boolean;
  hub?: string; name?: string; en?: string; count?: number; type?: string;
  angle?: number; selectId?: string;
}

interface SimLink extends d3.SimulationLinkDatum<SimNode> {
  color: string; isHub?: boolean; isCross?: boolean;
  isSat?: boolean; weak?: boolean; label?: string;
  _t?: number; _spd?: number; _cx?: number; _cy?: number;
}

function buildData(graph: GraphResponse) {
  const specNodes = graph.nodes
    .filter((node) => normalizeNodeType(node.node_type) === "spec")
    .sort((a, b) => getSpecCategory(a).localeCompare(getSpecCategory(b)) || a.label.localeCompare(b.label));

  const hasKnowledgeLayerNodes = graph.nodes.some((node) => normalizeNodeType(node.node_type) !== "spec" && getKnowledgeLayer(node));
  if (specNodes.length > 0 || hasKnowledgeLayerNodes) {
    return buildSpecClusterData(graph, specNodes);
  }

  return buildTypeHubData(graph);
}

function buildSpecClusterData(
  graph: GraphResponse,
  specNodes: GraphResponse["nodes"],
) {
  const nodes: SimNode[] = [{ id: "core", isCore: true, color: PALETTE.platform, r: 30 }];
  const links: SimLink[] = [];
  const specsByCategory = new Map<string, GraphResponse["nodes"]>();
  const specCategoryById = new Map<string, string>();
  const categoryColors = new Map<string, string>();
  const nodeHubById = new Map<string, string>();

  for (const spec of specNodes) {
    const category = getSpecCategory(spec);
    const specs = specsByCategory.get(category) ?? [];
    specs.push(spec);
    specsByCategory.set(category, specs);
    specCategoryById.set(spec.id, category);
  }

  const categories = Array.from(specsByCategory.keys()).sort((a, b) => a.localeCompare(b));
  const layerGroups = new Map<string, GraphResponse["nodes"]>();
  for (const node of graph.nodes) {
    if (specCategoryById.has(node.id)) continue;
    const layer = getKnowledgeLayer(node);
    if (!layer) continue;
    const list = layerGroups.get(layer) ?? [];
    list.push(node);
    layerGroups.set(layer, list);
  }
  const layers = KNOWLEDGE_LAYER_ORDER.filter((layer) => layerGroups.has(layer));
  const totalHubs = Math.max(categories.length + layers.length, 1);

  categories.forEach((category, index) => {
    const specs = specsByCategory.get(category) ?? [];
    if (!categoryColors.has(category)) categoryColors.set(category, SPEC_COLORS[categoryColors.size % SPEC_COLORS.length]);
    const color = categoryColors.get(category) ?? PALETTE.spec;
    const hubId = `speccat:${category}`;
    const angle = -90 + (360 / totalHubs) * index;

    nodes.push({
      id: hubId,
      selectId: specs[0]?.id,
      isHub: true,
      count: specs.length,
      color,
      r: 28 + Math.min(14, Math.sqrt(Math.max(1, specs.length)) * 2.4),
      angle,
      name: `G-${category}`,
      en: SPEC_LABELS[category] ?? "스펙",
      type: "Spec",
    });
    links.push({ source: "core", target: hubId, isHub: true, color, label: `${specs.length}` });

    specs.forEach((spec) => {
      nodeHubById.set(spec.id, hubId);
    });
  });

  layers.forEach((layer, layerIndex) => {
    const members = (layerGroups.get(layer) ?? []).slice().sort((a, b) => a.label.localeCompare(b.label));
    const def = KNOWLEDGE_LAYER_HUBS[layer];
    const hubId = `layer:${layer}`;
    const angle = -90 + (360 / totalHubs) * (categories.length + layerIndex);
    nodes.push({
      id: hubId,
      selectId: members[0]?.id,
      isHub: true,
      count: members.length,
      color: def.color,
      r: def.r + Math.min(10, Math.sqrt(Math.max(1, members.length)) * 1.8),
      angle,
      name: def.name,
      en: def.en,
      type: "Knowledge",
    });
    links.push({ source: "core", target: hubId, isHub: true, color: def.color, label: `${members.length}` });

    const addSatellite = (member: GraphResponse["nodes"][number], parentHubId: string, aggregateHubId = hubId, r = 4.6) => {
      nodeHubById.set(member.id, aggregateHubId);
      nodes.push({
        id: member.id,
        selectId: member.id,
        color: def.color,
        isSat: true,
        hub: parentHubId,
        r,
        name: member.label,
        type: normalizeNodeType(member.node_type),
      });
      links.push({ source: parentHubId, target: member.id, color: def.color, isSat: true });
    };

    if (layer === "gido-system") {
      const pluginRegistry = members.find((member) => member.id === "gido-plugin-skills");
      const pluginGroups = members.filter((member) => member.id.startsWith("gido-plugin-group-"));
      const pluginSkills = members.filter((member) => member.id.startsWith("gido-plugin-skill-"));
      const pluginNodeIds = new Set([pluginRegistry?.id, ...pluginGroups.map((member) => member.id), ...pluginSkills.map((member) => member.id)].filter(Boolean));

      members
        .filter((member) => !pluginNodeIds.has(member.id))
        .forEach((member) => addSatellite(member, hubId));

      if (pluginRegistry) addSatellite(pluginRegistry, hubId, hubId, 6.8);
      const registryHubId = pluginRegistry?.id ?? hubId;
      const pluginGroupNodeIds = new Set(pluginGroups.map((member) => member.id));
      pluginGroups.forEach((member) => addSatellite(member, registryHubId, hubId, 5.6));
      pluginSkills.forEach((member) => {
        const pluginGroupId = pluginGroupNodeIdFor(member);
        const parentHubId = pluginGroupId && pluginGroupNodeIds.has(pluginGroupId) ? pluginGroupId : registryHubId;
        addSatellite(member, parentHubId, hubId, 3.2);
      });
      return;
    }

    members.forEach((member) => addSatellite(member, hubId));
  });

  const crossCounts = new Map<string, number>();
  for (const edge of graph.edges) {
    const source = nodeHubById.get(edge.source);
    const target = nodeHubById.get(edge.target);
    if (!source || !target || source === target) continue;
    const key = [source, target].sort().join("\u0000");
    crossCounts.set(key, (crossCounts.get(key) ?? 0) + 1);
  }
  for (const [key, count] of crossCounts) {
    const [source, target] = key.split("\u0000");
    links.push({ source, target, isCross: true, color: "#5566aa", label: count > 1 ? `${count}` : "관련" });
  }

  return { nodes, links };
}

function buildTypeHubData(graph: GraphResponse) {
  const nodes: SimNode[] = [{ id: "core", isCore: true, color: PALETTE.platform, r: 30 }];
  const links: SimLink[] = [];
  const typeGroups = new Map<string, GraphResponse["nodes"]>();
  for (const n of graph.nodes) {
    const type = normalizeNodeType(n.node_type);
    const list = typeGroups.get(type) ?? [];
    list.push(n);
    typeGroups.set(type, list);
  }

  const hubsInData = new Set<string>();
  const hubDefs = buildHubDefs(typeGroups);
  hubDefs.forEach((h, index) => {
    const members = typeGroups.get(h.type) ?? [];
    const count = members.length;
    const angle = -90 + (360 / Math.max(hubDefs.length, 1)) * index;
    hubsInData.add(h.type);
    nodes.push({ ...h, id: h.type, angle, isHub: true, count, color: PALETTE[h.type] || PALETTE.unknown });
    links.push({ source: "core", target: h.type, isHub: true, color: PALETTE[h.type] || PALETTE.unknown, label: EDGE_LABELS[index % EDGE_LABELS.length] });
    const satCount = Math.min(Math.round(4 + (count / 4000) * 22), count);
    for (let i = 0; i < satCount; i++) {
      const sid = `${h.type}_s${i}`;
      nodes.push({
        id: sid,
        color: PALETTE[h.type] || PALETTE.unknown,
        isSat: true,
        hub: h.type,
        r: 2.5 + ((i % 5) * 0.7),
        name: members[i]?.label ?? `${h.name} #${i + 1}`,
        type: h.en,
      });
      links.push({ source: h.type, target: sid, color: PALETTE[h.type] || PALETTE.unknown, isSat: true });
      if (i > 2 && i % 5 === 0) links.push({ source: `${h.type}_s${i - 1}`, target: sid, color: PALETTE[h.type] || PALETTE.unknown, isSat: true, weak: true });
    }
  });
  for (const [a, b] of CROSS_LINKS) {
    if (hubsInData.has(a) && hubsInData.has(b)) links.push({ source: a, target: b, isCross: true, color: "#5566aa", label: EDGE_LABELS[(a.length + b.length) % EDGE_LABELS.length] });
  }
  return { nodes, links };
}

function normalizeNodeType(type: string | null | undefined) {
  const normalized = (type || "unknown")
    .trim()
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/[\s-]+/g, "_")
    .toLowerCase();

  if (normalized === "ext") return "external";
  if (normalized === "skill" || normalized === "plugin_skill" || normalized === "plugin_skill_group") return "plugin";
  return normalized || "unknown";
}

function getSpecCategory(node: GraphResponse["nodes"][number]) {
  const match = [node.label, node.id, node.source]
    .map((value) => value?.match(SPEC_PATTERN))
    .find(Boolean);
  return match?.[1]?.toUpperCase() ?? "SPEC";
}

function pluginGroupNodeIdFor(node: GraphResponse["nodes"][number]) {
  const communityMatch = node.community?.match(/^gido-plugin-(.+)$/);
  if (communityMatch?.[1]) return `gido-plugin-group-${communityMatch[1]}`;
  const idMatch = node.id.match(/^gido-plugin-group-(.+)$/);
  if (idMatch?.[1]) return node.id;
  return null;
}

function getKnowledgeLayer(node: GraphResponse["nodes"][number]) {
  const type = normalizeNodeType(node.node_type);
  const domain = (node.domain ?? "").toLowerCase();
  const identityText = [node.id, node.label, node.domain, node.community]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  const text = [node.id, node.label, node.community, node.summary, node.source]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
  if (type === "integration") {
    if (/copula|코풀라/.test(identityText)) return "copula";
    if (/gido|platform|system|시스템/.test(identityText)) return "gido-system";
    if (/sponte|스폰테|muse|뮤즈/.test(identityText)) return "gido-system";
  }
  if (type === "plugin") return "gido-system";
  if (type === "knowledge") {
    if (/copula|코풀라/.test(identityText)) return "copula";
    if (/gido|platform|system|시스템/.test(identityText)) return "gido-system";
  }
  if (type === "rule" || /rule|constitution|규칙|헌법/.test(text)) return "rule";
  if (type === "platform" || type === "system" || /gido|platform|system|시스템/.test(text) || /gido system|gido 시스템/.test(domain)) return "gido-system";
  if (/copula|코풀라/.test(text) || ((type === "concept" || type === "knowledge") && /copula|코풀라/.test(domain))) return "copula";
  return "gido-system";
}

function buildHubDefs(typeGroups: ReadonlyMap<string, unknown[]>) {
  const known = new Set(HUB_DEFS.map((hub) => hub.type));
  const dynamic = Array.from(typeGroups.keys())
    .filter((type) => !known.has(type))
    .sort((a, b) => a.localeCompare(b))
    .map((type) => ({
      type,
      name: type.replace(/_/g, " "),
      en: type.replace(/_/g, " "),
      r: 29,
    }));

  return [
    ...HUB_DEFS.filter((hub) => typeGroups.has(hub.type)),
    ...dynamic,
  ];
}

function hexPoints(cx: number, cy: number, r: number): string {
  let p = "";
  for (let i = 0; i < 6; i++) { const a = (Math.PI / 180) * (60 * i - 30); p += `${cx + r * Math.cos(a)},${cy + r * Math.sin(a)} `; }
  return p.trim();
}

function linkEndpointId(value: SimLink["source"] | SimLink["target"]) {
  if (value == null) return "";
  if (typeof value === "object") return value.id;
  return String(value);
}

interface KnowledgeGraphViewProps {
  graph: GraphResponse;
  selectedId?: string;
  onSelect: (id: string) => void;
}

export default function KnowledgeGraphView({ graph, onSelect }: KnowledgeGraphViewProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const svgSelectionRef = useRef<d3.Selection<SVGSVGElement, unknown, null, undefined> | null>(null);
  const zoomBehaviorRef = useRef<d3.ZoomBehavior<SVGSVGElement, unknown> | null>(null);
  const dataRef = useRef(graph);
  const selectRef = useRef(onSelect);
  const [displayOptions, setDisplayOptions] = useState(DEFAULT_DISPLAY_OPTIONS);
  const [showOptionsPanel, setShowOptionsPanel] = useState(true);
  const [zoomPercent, setZoomPercent] = useState(100);
  dataRef.current = graph;
  selectRef.current = onSelect;

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    const options = displayOptions;
    let alive = true;
    let sim: d3.Simulation<SimNode, SimLink> | null = null;

    // Defer to next frame so the browser has laid out the container
    const raf = requestAnimationFrame(() => {
      if (!alive || !el) return;

      const W = el.clientWidth || 960;
      const H = 520;

      d3.select(el).selectAll("[data-kg-owned='true']").remove();

      const svg = d3.select(el).append("svg")
        .attr("data-kg-owned", "true")
        .attr("data-kg-zoom-k", "1.00")
        .attr("width", W)
        .attr("height", H)
        .style("display", "block")
        .style("cursor", "grab");
      const defs = svg.append("defs");

      const glow = defs.append("filter").attr("id", "kg-glow").attr("x", "-60%").attr("y", "-60%").attr("width", "220%").attr("height", "220%");
      glow.append("feGaussianBlur").attr("stdDeviation", "3.2").attr("result", "b");
      const fm = glow.append("feMerge"); fm.append("feMergeNode").attr("in", "b"); fm.append("feMergeNode").attr("in", "SourceGraphic");

      const sg = defs.append("filter").attr("id", "kg-softglow").attr("x", "-120%").attr("y", "-120%").attr("width", "340%").attr("height", "340%");
      sg.append("feGaussianBlur").attr("stdDeviation", "7").attr("result", "b");
      const fm2 = sg.append("feMerge"); fm2.append("feMergeNode").attr("in", "b"); fm2.append("feMergeNode").attr("in", "SourceGraphic");

      const root = svg.append("g").attr("data-kg-root", "true");
      const zoomBehavior = d3.zoom<SVGSVGElement, unknown>()
        .scaleExtent([0.3, 4])
        .extent([[0, 0], [W, H]])
        .on("zoom", (e) => {
          root.attr("transform", e.transform);
          svg.attr("data-kg-zoom-k", e.transform.k.toFixed(2));
          setZoomPercent(Math.round(e.transform.k * 100));
        });
      svg.call(zoomBehavior);
      svgSelectionRef.current = svg;
      zoomBehaviorRef.current = zoomBehavior;

      const linkLayer = root.append("g");
      const flowLayer = root.append("g");
      const elabelLayer = root.append("g");
      const nodeLayer = root.append("g");

      const tip = d3.select(el).append("div")
        .attr("data-kg-owned", "true")
        .style("position", "absolute").style("pointer-events", "none").style("z-index", "40").style("opacity", "0").style("transition", "opacity .12s")
        .style("background", "rgba(8,12,22,0.95)").style("border", "1px solid rgba(120,160,255,0.25)")
        .style("border-radius", "9px").style("padding", "9px 12px").style("font-size", "12px").style("color", "#dce6ff")
        .style("box-shadow", "0 8px 28px rgba(0,0,0,0.6)").style("max-width", "220px");

      const legendEl = d3.select(el).append("div")
        .attr("data-kg-owned", "true")
        .attr("data-testid", "copula-knowledge-category-legend")
        .style("position", "absolute").style("bottom", "16px").style("left", "16px").style("right", "16px")
        .style("z-index", "15").style("display", "grid").style("grid-auto-flow", "column").style("grid-template-rows", "repeat(3, minmax(0, auto))").style("grid-auto-columns", "max-content")
        .style("column-gap", "16px").style("row-gap", "4px").style("justify-content", "center").style("overflow-x", "auto").style("white-space", "nowrap")
        .style("background", "rgba(13,20,36,0.78)").style("border", "1px solid rgba(120,160,255,0.12)")
        .style("border-radius", "12px").style("padding", "6px 14px").style("backdrop-filter", "blur(8px)");

      const { nodes, links } = buildData(dataRef.current);
      const core = nodes.find((n) => n.isCore)!;
      core.fx = W / 2; core.fy = H / 2;
      const RAD = Math.min(W, H) * 0.3;
      nodes.filter((n) => n.isHub).forEach((n) => {
        const a = ((n.angle ?? -90) * Math.PI) / 180;
        n.x = W / 2 + Math.cos(a) * RAD;
        n.y = H / 2 + Math.sin(a) * RAD;
      });
      const satellitesByHub = new Map<string, SimNode[]>();
      nodes.filter((n) => n.isSat && n.hub).forEach((n) => {
        const group = satellitesByHub.get(n.hub!) ?? [];
        group.push(n);
        satellitesByHub.set(n.hub!, group);
      });
      satellitesByHub.forEach((satellites, hubId) => {
        const hub = nodes.find((n) => n.id === hubId);
        if (!hub) return;
        const orbit = (hub.r ?? 28) + 34 + Math.min(24, satellites.length * 0.35);
        satellites.forEach((n, index) => {
          const a = ((index / Math.max(1, satellites.length)) * Math.PI * 2) + (((hub.angle ?? -90) * Math.PI) / 180);
          n.x = (hub.x ?? W / 2) + Math.cos(a) * orbit;
          n.y = (hub.y ?? H / 2) + Math.sin(a) * orbit;
        });
      });

      sim = d3.forceSimulation<SimNode>(nodes)
        .force("link", d3.forceLink<SimNode, SimLink>(links).id((d) => d.id)
          .distance((l) => l.isHub ? RAD : l.isCross ? RAD * 1.3 : 16 + Math.random() * 30)
          .strength((l) => l.isHub ? 0.9 : l.isCross ? 0.04 : 0.5))
        .force("charge", d3.forceManyBody<SimNode>().strength((d) => d.isCore ? -1200 : d.isHub ? -700 : -22))
        .force("collide", d3.forceCollide<SimNode>().radius((d) => (d.r || 3) + 4))
        .force("x", d3.forceX(W / 2).strength(0.02)).force("y", d3.forceY(H / 2).strength(0.02)).alphaDecay(0.025);

      const linkSel = linkLayer.selectAll("path").data(links).join("path")
        .attr("data-kg-link-source", (d) => linkEndpointId(d.source))
        .attr("data-kg-link-target", (d) => linkEndpointId(d.target))
        .attr("data-kg-link-kind", (d) => d.isHub ? "hub" : d.isCross ? "cross" : d.isSat ? "satellite" : "edge")
        .attr("stroke", (d) => d.color).style("stroke-opacity", (d) => d.weak ? 0.1 : d.isHub ? 0.45 : d.isCross ? 0.2 : 0.22)
        .style("display", (d) => (!options.clusters && d.isSat) ? "none" : null)
        .style("fill", "none").attr("stroke-width", (d) => d.isHub ? 1.6 : 1);

      const labeled = links.filter((d) => d.label && (d.isHub || d.isCross));
      const elabel = elabelLayer.selectAll("text").data(labeled).join("text")
        .attr("data-kg-edge-label", "true")
        .attr("font-size", "8.5px").attr("fill", "#54608a").style("pointer-events", "none").attr("text-anchor", "middle").text((d) => d.label!);
      elabelLayer.style("display", options.edgeLabels ? null : "none");

      const nodeSel = nodeLayer.selectAll<SVGGElement, SimNode>("g").data(nodes).join("g")
        .attr("data-kg-node-id", (d) => d.id)
        .attr("data-kg-node-kind", (d) => d.isCore ? "core" : d.isHub ? "hub" : "satellite")
        .attr("cursor", (d) => d.isSat ? "pointer" : "grab")
        .call(d3.drag<SVGGElement, SimNode>()
          .on("start", (e, d) => { if (!e.active) sim?.alphaTarget(0.3).restart(); d.fx = d.x; d.fy = d.y; })
          .on("drag", (e, d) => { d.fx = e.x; d.fy = e.y; })
          .on("end", (e, d) => { if (!e.active) sim?.alphaTarget(0); if (!d.isCore) { d.fx = null; d.fy = null; } }));

      // Core hexagon
      const coreSel = nodeSel.filter((d) => d.isCore);
      coreSel.append("polygon").attr("points", hexPoints(0, 0, 30)).attr("fill", "#13203f").attr("stroke", PALETTE.platform).attr("stroke-width", 2).attr("filter", "url(#kg-softglow)");
      coreSel.append("polygon").attr("points", hexPoints(0, 0, 17)).attr("fill", "none").attr("stroke", PALETTE.platform).attr("stroke-width", 2).style("opacity", 0.9);
      coreSel.append("text").attr("data-kg-node-label", "true").attr("text-anchor", "middle").attr("y", 52).attr("fill", "#dce6ff").attr("font-size", "14px").attr("font-weight", 700).style("display", options.nodeLabels ? null : "none").text("GIDO Platform");

      // Hubs
      const hubSel = nodeSel.filter((d) => d.isHub);
      hubSel.append("circle").attr("r", (d) => (d.r || 30) + 6).attr("fill", (d) => d.color).style("opacity", 0.12).attr("filter", "url(#kg-softglow)");
      hubSel.append("circle").attr("r", (d) => d.r || 30).attr("fill", "#0c1326").attr("stroke", (d) => d.color).attr("stroke-width", 2.5).attr("filter", "url(#kg-glow)");
      hubSel.append("text").attr("data-kg-node-label", "true").attr("text-anchor", "middle").attr("dy", "-2").attr("fill", (d) => d.color).attr("font-size", "11px").attr("font-weight", 600).style("display", options.nodeLabels ? null : "none").style("pointer-events", "none").text((d) => d.name!);
      hubSel.append("text").attr("data-kg-node-label", "true").attr("text-anchor", "middle").attr("dy", "11").attr("fill", (d) => d.color).style("display", options.nodeLabels ? null : "none").style("font-size", "8px").style("opacity", 0.7).style("pointer-events", "none").text((d) => `(${d.en})`);
      hubSel.append("text").attr("data-kg-node-label", "true").attr("text-anchor", "middle").attr("dy", "23").attr("fill", "#fff").attr("font-size", "9.5px").attr("font-weight", 700).style("display", options.nodeLabels ? null : "none").style("pointer-events", "none").text((d) => (d.count ?? 0).toLocaleString());

      // Satellites
      const satSel = nodeSel.filter((d) => d.isSat);
      satSel.style("display", options.clusters ? null : "none");
      satSel.append("circle").attr("r", (d) => d.r).attr("fill", (d) => d.color).style("opacity", 0.85).attr("stroke", (d) => d.color).attr("stroke-opacity", 0.4).attr("stroke-width", 3).attr("filter", "url(#kg-glow)");

      // Flow particles
      const flowLinks = links.filter((d) => d.isHub || d.isCross);
      const flowSel = flowLayer.selectAll("circle").data(flowLinks).join("circle")
        .attr("data-kg-flow-particle", "true")
        .attr("r", (d) => d.isHub ? 2.6 : 2).attr("fill", (d) => d.isHub ? d.color : "#88a0ff").attr("filter", "url(#kg-glow)")
        .style("display", options.animation ? null : "none");
      flowLinks.forEach((d) => { d._t = Math.random(); d._spd = 0.003 + Math.random() * 0.004; });

      // Legend
      nodes.filter((n) => n.isHub).slice(0, 14).forEach((hub) => {
          const c = hub.color ?? PALETTE.unknown;
          const label = hub.id.startsWith("speccat:") && hub.en ? `${hub.name ?? hub.id} = ${hub.en}` : (hub.name ?? hub.id);
          legendEl.append("div").style("display", "flex").style("align-items", "center").style("gap", "6px").style("font-size", "11px").style("color", "#8595b8").style("min-width", "max-content")
            .html(`<span style="width:9px;height:9px;border-radius:50%;background:${c};box-shadow:0 0 6px ${c};display:inline-block"></span>${label}`);
        });

      // Tick
      function curve(d: SimLink): string {
        const sx = typeof d.source === "object" ? (d.source as SimNode).x ?? 0 : 0;
        const sy = typeof d.source === "object" ? (d.source as SimNode).y ?? 0 : 0;
        const tx = typeof d.target === "object" ? (d.target as SimNode).x ?? 0 : 0;
        const ty = typeof d.target === "object" ? (d.target as SimNode).y ?? 0 : 0;
        const dr = Math.sqrt((tx - sx) ** 2 + (ty - sy) ** 2) * 1.6;
        return (d.isCross || d.isHub) ? `M${sx},${sy}A${dr},${dr} 0 0,1 ${tx},${ty}` : `M${sx},${sy}L${tx},${ty}`;
      }

      sim.on("tick", () => {
        linkSel.attr("d", curve);
        nodeSel.attr("transform", (d) => `translate(${d.x},${d.y})`);
        elabel.attr("x", (d) => ((typeof d.source === "object" ? (d.source as SimNode).x ?? 0 : 0) + (typeof d.target === "object" ? (d.target as SimNode).x ?? 0 : 0)) / 2)
          .attr("y", (d) => ((typeof d.source === "object" ? (d.source as SimNode).y ?? 0 : 0) + (typeof d.target === "object" ? (d.target as SimNode).y ?? 0 : 0)) / 2 - 3);
      });

      // Flow animation
      const animOn = options.animation;
      function animate() {
        if (!animOn || !alive) return;
        flowSel.attr("cx", (d) => {
          d._t = (d._t ?? 0) + (d._spd ?? 0.003); if (d._t! > 1) d._t! -= 1;
          const sx = typeof d.source === "object" ? (d.source as SimNode).x ?? 0 : 0;
          const sy = typeof d.source === "object" ? (d.source as SimNode).y ?? 0 : 0;
          const tx = typeof d.target === "object" ? (d.target as SimNode).x ?? 0 : 0;
          const ty = typeof d.target === "object" ? (d.target as SimNode).y ?? 0 : 0;
          d._cy = sy + (ty - sy) * d._t!;
          d._cx = sx + (tx - sx) * d._t!; return d._cx;
        }).attr("cy", (d) => d._cy ?? 0).style("opacity", (d) => 0.25 + Math.sin((d._t ?? 0) * Math.PI) * 0.75);
        requestAnimationFrame(animate);
      }
      if (animOn) animate();

      // Tooltip
      nodeSel.on("mousemove", (event: MouseEvent, d) => {
        const rect = el.getBoundingClientRect();
        const x = event.clientX - rect.left, y = event.clientY - rect.top;
        const html = d.isCore ? `<b>GIDO Platform</b><div style='font-size:10.5px;margin-top:3px;color:${PALETTE.platform}'>중앙 허브</div>`
          : d.isHub ? `<b>${d.id.startsWith("speccat:") && d.en ? `${d.name} = ${d.en}` : `${d.name} (${d.en})`}</b><div style='font-size:10.5px;margin-top:3px;color:${d.color}'>노드 ${(d.count ?? 0).toLocaleString()}개</div>`
          : `<b>${d.name}</b><div style='font-size:10.5px;margin-top:3px;color:${d.color}'>${d.type}</div>`;
        tip.html(html).style("left", `${x + 14}px`).style("top", `${y + 10}px`).style("opacity", "1");
      }).on("mouseleave", () => tip.style("opacity", "0"));

      // Hub highlight
      hubSel.on("mouseenter", (_e, d) => {
        nodeSel.style("opacity", (n) => (n.id === d.id || n.hub === d.id || n.isCore ? 1 : 0.12));
        linkSel.style("stroke-opacity", (l) => { const ls = l.source as SimNode, lt = l.target as SimNode; return ls.id === d.id || lt.id === d.id || ls.hub === d.id || lt.hub === d.id ? 0.6 : 0.04; });
      }).on("mouseleave", () => {
        nodeSel.style("opacity", 1);
        linkSel.style("stroke-opacity", (l) => l.weak ? 0.1 : l.isHub ? 0.45 : l.isCross ? 0.2 : 0.22);
      });

      // Click
      satSel.on("click", (_e, d) => { if (d.hub) selectRef.current(d.selectId ?? d.id); });
      hubSel.on("click", (_e, d) => { selectRef.current(d.selectId ?? d.id); });
    }); // end requestAnimationFrame

    return () => {
      alive = false;
      cancelAnimationFrame(raf);
      sim?.stop();
      if (el) {
        d3.select(el).selectAll("[data-kg-owned='true']").remove();
      }
      svgSelectionRef.current = null;
      zoomBehaviorRef.current = null;
    };
  }, [graph, displayOptions]);

  const toggleDisplayOption = (key: DisplayOptionKey) => {
    setDisplayOptions((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  const applyZoom = (action: "fit" | "center" | "in" | "out") => {
    const svg = svgSelectionRef.current;
    const zoom = zoomBehaviorRef.current;
    if (!svg || !zoom) return;

    if (action === "in") {
      zoom.scaleBy(svg, 1.3);
      return;
    }
    if (action === "out") {
      zoom.scaleBy(svg, 1 / 1.3);
      return;
    }
    zoom.transform(svg, d3.zoomIdentity);
  };

  const toolbarButtonStyle = (active = false) => ({
    background: active ? "rgba(77,120,255,0.16)" : "transparent",
    color: active ? "#cdd9ff" : "#7e8db5",
    border: "none",
  });

  return (
    <div
      className="relative overflow-hidden"
      data-testid="copula-knowledge-graph"
      style={{
        height: 520,
        background: "radial-gradient(900px 600px at 50% 48%, rgba(60,110,220,0.10), transparent 70%), linear-gradient(180deg,#0b1120,#080c16)",
        borderRadius: 8,
      }}
      ref={containerRef}
    >
      <div
        data-testid="copula-knowledge-toolbar"
        className="absolute left-3 top-3 z-20 flex flex-col gap-1 rounded-xl p-1.5 backdrop-blur-sm"
        style={{
          background: "rgba(13,20,36,0.78)",
          border: "1px solid rgba(120,160,255,0.14)",
        }}
      >
        <button type="button" data-testid="copula-knowledge-toolbar-pan" aria-label="손바닥 이동" aria-pressed="true" title="손바닥 이동" className="flex h-8 w-8 items-center justify-center rounded-lg transition-colors" style={toolbarButtonStyle(true)}>
          <Hand className="h-4 w-4" />
        </button>
        <button type="button" data-testid="copula-knowledge-toolbar-fit" aria-label="화면 맞춤" title="화면 맞춤" onClick={() => applyZoom("fit")} className="flex h-8 w-8 items-center justify-center rounded-lg transition-colors" style={toolbarButtonStyle()}>
          <Maximize className="h-4 w-4" />
        </button>
        <button type="button" data-testid="copula-knowledge-toolbar-center" aria-label="중앙 정렬" title="중앙 정렬" onClick={() => applyZoom("center")} className="flex h-8 w-8 items-center justify-center rounded-lg transition-colors" style={toolbarButtonStyle()}>
          <LocateFixed className="h-4 w-4" />
        </button>
        <span className="my-0.5 h-px" style={{ background: "rgba(120,160,255,0.12)" }} />
        <button type="button" data-testid="copula-knowledge-toolbar-zoom-in" aria-label="확대" title="확대" onClick={() => applyZoom("in")} className="flex h-8 w-8 items-center justify-center rounded-lg transition-colors" style={toolbarButtonStyle()}>
          <ZoomIn className="h-4 w-4" />
        </button>
        <button type="button" data-testid="copula-knowledge-toolbar-zoom-out" aria-label="축소" title="축소" onClick={() => applyZoom("out")} className="flex h-8 w-8 items-center justify-center rounded-lg transition-colors" style={toolbarButtonStyle()}>
          <ZoomOut className="h-4 w-4" />
        </button>
        <span className="text-center text-[9px] font-mono" style={{ color: "#687696" }}>{zoomPercent}%</span>
        <span className="my-0.5 h-px" style={{ background: "rgba(120,160,255,0.12)" }} />
        <button type="button" data-testid="copula-knowledge-toolbar-settings" aria-label="설정" aria-pressed={showOptionsPanel} title="설정" onClick={() => setShowOptionsPanel((value) => !value)} className="flex h-8 w-8 items-center justify-center rounded-lg transition-colors" style={toolbarButtonStyle(showOptionsPanel)}>
          <Settings className="h-4 w-4" />
        </button>
      </div>
      {showOptionsPanel && (
        <div
          data-testid="copula-knowledge-options"
          className="absolute top-3 right-3 z-20 flex flex-wrap justify-end gap-2 rounded-lg px-2 py-2 backdrop-blur-sm"
          style={{
            maxWidth: "calc(100% - 72px)",
            background: "rgba(13,20,36,0.78)",
            border: "1px solid rgba(120,160,255,0.14)",
          }}
        >
          {DISPLAY_OPTIONS.map(({ key, label }) => {
            const active = displayOptions[key];
            return (
              <button
                key={key}
                type="button"
                data-testid={`copula-knowledge-option-${key}`}
                aria-pressed={active}
                onClick={() => toggleDisplayOption(key)}
                className="flex items-center gap-1.5 rounded-md px-2 py-1 text-[11px] transition-colors"
                style={{
                  color: active ? "#cdd9ff" : "#687696",
                  background: active ? "rgba(77,120,255,0.16)" : "rgba(255,255,255,0.03)",
                  border: active ? "1px solid rgba(77,120,255,0.42)" : "1px solid rgba(120,160,255,0.10)",
                }}
              >
                <span
                  className="flex h-3.5 w-3.5 items-center justify-center rounded"
                  style={{
                    background: active ? "#3d7bff" : "transparent",
                    border: active ? "1px solid #3d7bff" : "1px solid #39507f",
                    color: active ? "#0A0E1A" : "transparent",
                    fontSize: 9,
                    lineHeight: 1,
                  }}
                >
                  ✓
                </span>
                {label}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}

// Graphify-style knowledge graph using vis-network
// Ref: https://github.com/safishamsi/graphify

import { useEffect, useRef, useCallback, useState, useMemo } from 'react';
import { Network } from 'vis-network';
import { DataSet } from 'vis-data';
import { useTheme } from '../../hooks/useTheme';
import type { CopulaNode, CopulaEdge, Community } from '../../api/copula';
import { formatPercent } from '../../lib/number-format';

interface Props {
  nodes: CopulaNode[];
  edges: CopulaEdge[];
  communities: Community[];
}

// Graphify palette — same style as Leiden community coloring
const communityPalette = [
  '#e74c3c', '#3498db', '#2ecc71', '#f39c12', '#9b59b6',
  '#1abc9c', '#e67e22', '#ecf0f1', '#95a5a6', '#d35400',
  '#c0392b', '#2980b9', '#27ae60', '#f1c40f', '#8e44ad',
  '#16a085', '#d4ac0e', '#bdc3c7', '#7f8c8d', '#e74c3c',
];

function getColor(idx: number): string {
  return communityPalette[idx % communityPalette.length];
}

function getCompactLabel(node: CopulaNode): string {
  if (!node.id.startsWith('gido://copula/')) {
    return node.label;
  }

  const symbolMatch = node.id.match(/::([^:]+)$/);
  if (symbolMatch) {
    return symbolMatch[1];
  }

  const pathMatch = node.id.match(/\/([^/]+)$/);
  if (pathMatch) {
    return pathMatch[1];
  }

  return node.label;
}

function getCompactMeta(node: CopulaNode): string {
  if (!node.id.startsWith('gido://copula/')) {
    return node.id;
  }

  const prefix = 'gido://copula/';
  return node.id.slice(prefix.length);
}

function getCompactCommunityLabel(label: string): string {
  const parts = label.split(/[/]/).filter(Boolean);
  const tail = parts.at(-1);
  return tail || label;
}

export function GraphifyGraph({ nodes, edges, communities }: Props) {
  const { theme } = useTheme();
  const isDark = theme === 'dark';
  const containerRef = useRef<HTMLDivElement>(null);
  const networkRef = useRef<Network | null>(null);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const visNodesRef = useRef<DataSet<any> | null>(null);
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const visEdgesRef = useRef<DataSet<any> | null>(null);
  const [selected, setSelected] = useState<{ id: string; label: string; meta: string; type: string; detail: string } | null>(null);
  const [searchQuery, setSearchQuery] = useState('');
  const [activeCommunity, setActiveCommunity] = useState<string | null>(null);
  const [activeDomain, setActiveDomain] = useState<string | null>(null);
  const [showAllCommunities, setShowAllCommunities] = useState(false);
  const nodeFontColor = isDark ? '#d1d5db' : '#374151';
  const edgeColor = isDark ? 'rgba(255,255,255,0.4)' : 'rgba(55,65,81,0.35)';
  const hiddenEdgeColor = isDark ? 'rgba(255,255,255,0.04)' : 'rgba(55,65,81,0.08)';
  const focusBorderColor = isDark ? '#ffffff' : '#111827';

  // Compute domain list
  const domainList = useMemo(() => {
    const counts: Record<string, number> = {};
    for (const n of nodes) {
      counts[n.domain] = (counts[n.domain] || 0) + 1;
    }
    return Object.entries(counts)
      .sort((a, b) => b[1] - a[1])
      .map(([name, count]) => ({ name, count }));
  }, [nodes]);

  // Build community → color map and node → community map
  const { nodeColorMap, communityColorList } = useMemo(() => {
    const colorMap: Record<string, string> = {};
    const cColors: { id: string; label: string; color: string; count: number }[] = [];
    for (let i = 0; i < communities.length; i++) {
      const c = communities[i];
      const color = getColor(i);
      cColors.push({ id: c.id, label: getCompactCommunityLabel(c.label), color, count: c.node_count });
      for (const nid of c.node_ids) {
        colorMap[nid] = color;
      }
    }
    return { nodeColorMap: colorMap, communityColorList: cColors };
  }, [communities]);

  // Build vis-network data
  useEffect(() => {
    if (!containerRef.current || nodes.length === 0) return;

    // Compute degree for sizing
    const degreeMap: Record<string, number> = {};
    for (const e of edges) {
      degreeMap[e.source] = (degreeMap[e.source] || 0) + 1;
      degreeMap[e.target] = (degreeMap[e.target] || 0) + 1;
    }
    const maxDegree = Math.max(1, ...Object.values(degreeMap));

    const visNodes = new DataSet(
      nodes.map(n => {
        const deg = degreeMap[n.id] || 0;
        const size = 4 + (deg / maxDegree) * 20;
        const compactLabel = getCompactLabel(n);
        const compactMeta = getCompactMeta(n);
        return {
          id: n.id,
          label: compactLabel.length > 30 ? compactLabel.slice(0, 30) + '…' : compactLabel,
          title: `<b>${compactLabel}</b><br/>${n.node_type} · ${formatPercent(n.confidence_score * 100)}<br/><span style="color:#888">${n.summary.slice(0, 80)}</span><br/><span style="color:#94a3b8">${compactMeta}</span>`,
          color: {
            background: nodeColorMap[n.id] || '#6b7280',
            border: nodeColorMap[n.id] || '#6b7280',
            highlight: { background: focusBorderColor, border: focusBorderColor },
            hover: { border: focusBorderColor },
          },
          font: { color: nodeFontColor, size: 10, face: 'Inter, system-ui' },
          size,
          shape: 'dot',
          borderWidth: 1,
          shadow: { enabled: true, color: 'rgba(0,0,0,0.3)', size: 4 },
        };
      })
    );

    const visEdges = new DataSet(
      edges.map(e => ({
        id: e.id,
        from: e.source,
        to: e.target,
        title: e.edge_type,
        color: { color: edgeColor, highlight: focusBorderColor },
        width: e.confidence_score >= 0.8 ? 2 : 1,
        smooth: { type: 'continuous' },
        arrows: { to: { enabled: true, scaleFactor: 0.3 } },
      }))
    );

    visNodesRef.current = visNodes;
    visEdgesRef.current = visEdges;

    const network = new Network(containerRef.current, { nodes: visNodes, edges: visEdges }, {
      nodes: { font: { color: nodeFontColor, size: 10 } },
      edges: { color: { inherit: false }, smooth: { type: 'continuous' } },
      physics: {
        enabled: true,
        solver: 'forceAtlas2Based',
        forceAtlas2Based: { gravitationalConstant: -50, centralGravity: 0.01, springLength: 100, springConstant: 0.08 },
        stabilization: { iterations: 150 },
      },
      interaction: {
        hover: true,
        tooltipDelay: 200,
        navigationButtons: false,
        keyboard: false,
        zoomView: true,
        dragView: true,
      },
      layout: { improvedLayout: true },
    });

    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    network.on('click', (params: any) => {
      if (params.nodes.length > 0) {
        const nodeId = params.nodes[0];
        const node = nodes.find(n => n.id === nodeId);
        if (node) {
          const deg = degreeMap[node.id] || 0;
          const com = communities.find(c => c.node_ids.includes(node.id));
          setSelected({
            id: node.id,
            label: getCompactLabel(node),
            meta: getCompactMeta(node),
            type: node.node_type,
            detail: `Confidence: ${formatPercent(node.confidence_score * 100)} · Degree: ${deg}${com ? ` · Community: ${com.label}` : ''}\n\n${node.summary}`,
          });
        }
      } else {
        setSelected(null);
      }
    });

    network.on('stabilized', () => {
      network.fit({ animation: { duration: 500, easingFunction: 'easeOutQuad' } });
    });

    networkRef.current = network;

    return () => {
      network.destroy();
      networkRef.current = null;
      visNodesRef.current = null;
      visEdgesRef.current = null;
    };
  }, [nodes, edges, communities, nodeColorMap, edgeColor, focusBorderColor, nodeFontColor]);

  // Search filter
  const handleSearch = useCallback((query: string) => {
    setSearchQuery(query);
    if (!networkRef.current) return;
    if (query.trim()) {
      const q = query.toLowerCase();
      const rankedMatches = nodes
        .map(n => {
          const compactLabel = getCompactLabel(n).toLowerCase();
          const rawLabel = n.label.toLowerCase();
          const rawId = n.id.toLowerCase();
          const compactMeta = getCompactMeta(n).toLowerCase();
          const score = compactLabel.includes(q)
            ? 3
            : rawLabel.includes(q)
              ? 2
              : compactMeta.includes(q) || rawId.includes(q)
                ? 1
                : 0;
          return { id: n.id, score };
        })
        .filter(item => item.score > 0)
        .sort((a, b) => b.score - a.score);
      const matchIds = rankedMatches.map(item => item.id);
      if (matchIds.length > 0) {
        networkRef.current.focus(matchIds[0], { scale: 1.5, animation: { duration: 500 } });
      }
      networkRef.current.setSelection(matchIds);
    } else {
      networkRef.current.unselectAll();
    }
  }, [nodes]);

  const handleCommunityClick = useCallback((communityId: string) => {
    const network = networkRef.current;
    const visNodes = visNodesRef.current;
    const visEdges = visEdgesRef.current;
    if (!network || !visNodes || !visEdges) return;

    // Toggle: clicking same community resets
    if (activeCommunity === communityId) {
      setActiveCommunity(null);
      // Restore all nodes to original
      visNodes.update(nodes.map(n => ({
        id: n.id,
        opacity: 1.0,
        borderWidth: 1,
        size: undefined,
      })));
      visEdges.update(edges.map(e => ({
        id: e.id,
        color: { color: edgeColor, highlight: focusBorderColor },
        width: e.confidence_score >= 0.8 ? 2 : 1,
        hidden: false,
      })));
      return;
    }

    setActiveCommunity(communityId);
    const com = communities.find(c => c.id === communityId);
    if (!com) return;

    const memberIds = new Set(com.node_ids);
    const edgeIds = new Set(edges
      .filter(e => memberIds.has(e.source) && memberIds.has(e.target))
      .map(e => e.id));

    // Dim non-member nodes, highlight members
    visNodes.update(nodes.map(n => ({
      id: n.id,
      opacity: memberIds.has(n.id) ? 1.0 : 0.15,
      borderWidth: memberIds.has(n.id) ? 2 : 0,
      size: memberIds.has(n.id) ? undefined : 2,
    })));

    // Hide non-member edges, highlight member edges
    visEdges.update(edges.map(e => ({
      id: e.id,
      color: edgeIds.has(e.id)
        ? { color: 'rgba(96,165,250,0.7)', highlight: '#60a5fa' }
        : { color: hiddenEdgeColor, highlight: hiddenEdgeColor },
      width: edgeIds.has(e.id) ? 2 : 0.3,
      hidden: !edgeIds.has(e.id),
    })));

    if (com.node_ids.length > 0) {
      network.focus(com.node_ids, { scale: 1.2, animation: { duration: 500 } });
    }
  }, [nodes, edges, communities, activeCommunity, edgeColor, focusBorderColor, hiddenEdgeColor]);

  // Domain filter — similar to community but by domain
  const handleDomainClick = useCallback((domain: string) => {
    const network = networkRef.current;
    const visNodes = visNodesRef.current;
    const visEdges = visEdgesRef.current;
    if (!network || !visNodes || !visEdges) return;

    if (activeDomain === domain) {
      setActiveDomain(null);
      setActiveCommunity(null);
      visNodes.update(nodes.map(n => ({
        id: n.id,
        opacity: 1.0,
        borderWidth: 1,
        size: undefined,
      })));
      visEdges.update(edges.map(e => ({
        id: e.id,
        color: { color: edgeColor, highlight: focusBorderColor },
        width: e.confidence_score >= 0.8 ? 2 : 1,
        hidden: false,
      })));
      return;
    }

    setActiveDomain(domain);
    setActiveCommunity(null);
    const memberIds = new Set(nodes.filter(n => n.domain === domain).map(n => n.id));
    const edgeIds = new Set(edges
      .filter(e => memberIds.has(e.source) && memberIds.has(e.target))
      .map(e => e.id));

    visNodes.update(nodes.map(n => ({
      id: n.id,
      opacity: memberIds.has(n.id) ? 1.0 : 0.15,
      borderWidth: memberIds.has(n.id) ? 2 : 0,
      size: memberIds.has(n.id) ? undefined : 2,
    })));

    visEdges.update(edges.map(e => ({
      id: e.id,
      color: edgeIds.has(e.id)
        ? { color: 'rgba(96,165,250,0.7)', highlight: '#60a5fa' }
        : { color: hiddenEdgeColor, highlight: hiddenEdgeColor },
      width: edgeIds.has(e.id) ? 2 : 0.3,
      hidden: !edgeIds.has(e.id),
    })));

    if (memberIds.size > 0) {
      network.focus(Array.from(memberIds), { scale: 1.2, animation: { duration: 500 } });
    }
  }, [nodes, edges, activeDomain, edgeColor, focusBorderColor, hiddenEdgeColor]);

  return (
    <div className="flex h-full w-full">
      <div className="flex w-56 flex-col border-r border-gray-200 bg-white/90 text-xs dark:border-gray-800 dark:bg-gray-900/80">
        <div className="border-b border-gray-200 p-3 dark:border-gray-800">
          <input
            type="text"
            value={searchQuery}
            onChange={e => handleSearch(e.target.value)}
            placeholder="노드 검색..."
            className="w-full rounded border border-gray-300 bg-white px-2 py-1.5 text-xs text-gray-900 placeholder-gray-400 focus:outline-none focus:ring-1 focus:ring-blue-500 dark:border-gray-700 dark:bg-gray-800 dark:text-gray-200 dark:placeholder-gray-500"
          />
        </div>

        <div className="border-b border-gray-200 p-3 text-gray-500 dark:border-gray-800">
          <div className="flex justify-between">
            <span>Nodes</span>
            <span className="text-gray-700 dark:text-gray-300">{nodes.length}</span>
          </div>
          <div className="mt-1 flex justify-between">
            <span>Edges</span>
            <span className="text-gray-700 dark:text-gray-300">{edges.length}</span>
          </div>
          <div className="mt-1 flex justify-between">
            <span>Communities</span>
            <span className="text-gray-700 dark:text-gray-300">{communities.length}</span>
          </div>
        </div>

        <div className="border-b border-gray-200 p-3 dark:border-gray-800">
          <div className="mb-2 font-medium text-gray-500">Domains</div>
          {domainList.map(d => (
            <button
              key={d.name}
              onClick={() => handleDomainClick(d.name)}
              className={`w-full rounded px-2 py-1.5 text-left transition-colors ${
                activeDomain === d.name
                  ? 'bg-blue-50 ring-1 ring-blue-400/50 dark:bg-gray-800 dark:ring-blue-500/50'
                  : 'hover:bg-gray-100 dark:hover:bg-gray-800'
              }`}
            >
              <div className="flex items-center gap-2">
                <span className="flex-1 truncate text-gray-800 dark:text-gray-300">{d.name}</span>
                <span className="text-gray-500">{d.count}</span>
              </div>
            </button>
          ))}
        </div>

        <div className="flex-1 overflow-y-auto p-3">
          <div className="mb-2 font-medium text-gray-500">Communities</div>
          {communityColorList.slice(0, showAllCommunities ? communityColorList.length : 20).map(c => (
            <button
              key={c.id}
              onClick={() => handleCommunityClick(c.id)}
              className={`w-full rounded px-2 py-1.5 text-left transition-colors ${
                activeCommunity === c.id
                  ? 'bg-blue-50 ring-1 ring-gray-300 dark:bg-gray-800 dark:ring-gray-600'
                  : 'hover:bg-gray-100 dark:hover:bg-gray-800'
              }`}
            >
              <div className="flex items-center gap-2">
                <span
                  className="h-2.5 w-2.5 flex-shrink-0 rounded-full"
                  style={{ backgroundColor: c.color }}
                />
                <span className="truncate text-gray-800 dark:text-gray-300">{c.label}</span>
                <span className="ml-auto flex-shrink-0 text-gray-500">{c.count}</span>
              </div>
            </button>
          ))}
          {communityColorList.length > 20 && (
            <button
              onClick={() => setShowAllCommunities(!showAllCommunities)}
              className="mt-1 w-full rounded px-2 py-1.5 text-center text-xs text-blue-600 hover:bg-blue-50 dark:text-blue-400 dark:hover:bg-blue-900/20"
            >
              {showAllCommunities
                ? `접기 (상위 20개만)`
                : `+${communityColorList.length - 20}개 더 보기`}
            </button>
          )}
        </div>

        {selected && (
          <div className="border-t border-gray-200 p-3 dark:border-gray-800">
            <div className="mb-1 font-medium text-gray-500">Selected</div>
            <div className="truncate font-medium text-gray-900 dark:text-gray-200">{selected.label}</div>
            <div className="mt-0.5 text-gray-600 dark:text-gray-400">{selected.type}</div>
            <div className="mt-1 truncate text-[10px] text-gray-400" title={selected.meta}>
              {selected.meta}
            </div>
            <pre className="mt-2 max-h-24 overflow-y-auto whitespace-pre-wrap text-[10px] leading-relaxed text-gray-500">
              {selected.detail}
            </pre>
          </div>
        )}
      </div>

      <div ref={containerRef} className="flex-1 bg-white dark:bg-gray-950" />
    </div>
  );
}

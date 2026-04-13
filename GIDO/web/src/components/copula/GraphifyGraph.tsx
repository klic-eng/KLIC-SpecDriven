// Graphify-style knowledge graph using vis-network
// Ref: https://github.com/safishamsi/graphify

import { useEffect, useRef, useCallback, useState, useMemo } from 'react';
import { Network } from 'vis-network';
import { DataSet } from 'vis-data';
import type { CopulaNode, CopulaEdge, Community } from '../../api/copula';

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

function getColor(id: string, idx: number): string {
  return communityPalette[idx % communityPalette.length];
}

export function GraphifyGraph({ nodes, edges, communities }: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const networkRef = useRef<Network | null>(null);
  const visNodesRef = useRef<DataSet<any> | null>(null);
  const visEdgesRef = useRef<DataSet<any> | null>(null);
  const [selected, setSelected] = useState<{ id: string; label: string; type: string; detail: string } | null>(null);
  const [searchQuery, setSearchQuery] = useState('');
  const [activeCommunity, setActiveCommunity] = useState<string | null>(null);
  const [activeDomain, setActiveDomain] = useState<string | null>(null);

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
      const color = getColor(c.id, i);
      cColors.push({ id: c.id, label: c.label, color, count: c.node_count });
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
        return {
          id: n.id,
          label: n.label.length > 30 ? n.label.slice(0, 30) + '…' : n.label,
          title: `<b>${n.label}</b><br/>${n.node_type} · ${Math.round(n.confidence_score * 100)}%<br/><span style="color:#888">${n.summary.slice(0, 80)}</span>`,
          color: {
            background: nodeColorMap[n.id] || '#6b7280',
            border: nodeColorMap[n.id] || '#6b7280',
            highlight: { background: '#fff', border: '#fff' },
            hover: { border: '#fff' },
          },
          font: { color: '#ccc', size: 10, face: 'Inter, system-ui' },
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
        color: { color: 'rgba(255,255,255,0.4)', highlight: '#fff' },
        width: e.confidence_score >= 0.8 ? 2 : 1,
        smooth: { type: 'continuous' },
        arrows: { to: { enabled: true, scaleFactor: 0.3 } },
      }))
    );

    visNodesRef.current = visNodes;
    visEdgesRef.current = visEdges;

    const network = new Network(containerRef.current, { nodes: visNodes, edges: visEdges }, {
      nodes: { font: { color: '#aaa', size: 10 } },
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

    network.on('click', (params: any) => {
      if (params.nodes.length > 0) {
        const nodeId = params.nodes[0];
        const node = nodes.find(n => n.id === nodeId);
        if (node) {
          const deg = degreeMap[node.id] || 0;
          const com = communities.find(c => c.node_ids.includes(node.id));
          setSelected({
            id: node.id,
            label: node.label,
            type: node.node_type,
            detail: `Confidence: ${Math.round(node.confidence_score * 100)}% · Degree: ${deg}${com ? ` · Community: ${com.label}` : ''}\n\n${node.summary}`,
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
  }, [nodes, edges, communities, nodeColorMap]);

  // Search filter
  const handleSearch = useCallback((query: string) => {
    setSearchQuery(query);
    if (!networkRef.current) return;
    if (query.trim()) {
      const q = query.toLowerCase();
      const matchIds = nodes
        .filter(n => n.label.toLowerCase().includes(q) || n.id.toLowerCase().includes(q))
        .map(n => n.id);
      if (matchIds.length > 0) {
        networkRef.current.focus(matchIds[0], { scale: 1.5, animation: { duration: 500 } });
      }
      // Highlight matching nodes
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
        color: { color: 'rgba(255,255,255,0.4)', highlight: '#fff' },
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
        : { color: 'rgba(255,255,255,0.04)', highlight: 'rgba(255,255,255,0.04)' },
      width: edgeIds.has(e.id) ? 2 : 0.3,
      hidden: !edgeIds.has(e.id),
    })));

    if (com.node_ids.length > 0) {
      network.focus(com.node_ids, { scale: 1.2, animation: { duration: 500 } });
    }
  }, [nodes, edges, communities, activeCommunity]);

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
        color: { color: 'rgba(255,255,255,0.4)', highlight: '#fff' },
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
        : { color: 'rgba(255,255,255,0.04)', highlight: 'rgba(255,255,255,0.04)' },
      width: edgeIds.has(e.id) ? 2 : 0.3,
      hidden: !edgeIds.has(e.id),
    })));

    if (memberIds.size > 0) {
      network.focus(Array.from(memberIds), { scale: 1.2, animation: { duration: 500 } });
    }
  }, [nodes, edges, activeDomain]);

  return (
    <div className="w-full h-full flex">
      {/* Left panel: communities + search */}
      <div className="w-56 bg-gray-900/80 border-r border-gray-800 flex flex-col text-xs">
        {/* Search */}
        <div className="p-3 border-b border-gray-800">
          <input
            type="text"
            value={searchQuery}
            onChange={e => handleSearch(e.target.value)}
            placeholder="노드 검색..."
            className="w-full bg-gray-800 text-gray-200 rounded px-2 py-1.5 text-xs placeholder-gray-500 focus:outline-none focus:ring-1 focus:ring-blue-500"
          />
        </div>

        {/* Stats */}
        <div className="p-3 border-b border-gray-800 text-gray-500">
          <div className="flex justify-between">
            <span>Nodes</span>
            <span className="text-gray-300">{nodes.length}</span>
          </div>
          <div className="flex justify-between mt-1">
            <span>Edges</span>
            <span className="text-gray-300">{edges.length}</span>
          </div>
          <div className="flex justify-between mt-1">
            <span>Communities</span>
            <span className="text-gray-300">{communities.length}</span>
          </div>
        </div>

        {/* Domains */}
        <div className="p-3 border-b border-gray-800">
          <div className="text-gray-500 font-medium mb-2">Domains</div>
          {domainList.map(d => (
            <button
              key={d.name}
              onClick={() => handleDomainClick(d.name)}
              className={`w-full flex items-center gap-2 py-1.5 px-2 rounded text-left transition-colors ${
                activeDomain === d.name ? 'bg-gray-800 ring-1 ring-blue-500/50' : 'hover:bg-gray-800'
              }`}
            >
              <span className="text-gray-300 truncate flex-1">{d.name}</span>
              <span className="text-gray-600">{d.count}</span>
            </button>
          ))}
        </div>

        {/* Communities list */}
        <div className="flex-1 overflow-y-auto p-3">
          <div className="text-gray-500 font-medium mb-2">Communities</div>
          {communityColorList.map(c => (
            <button
              key={c.id}
              onClick={() => handleCommunityClick(c.id)}
              className={`w-full flex items-center gap-2 py-1.5 px-2 rounded text-left transition-colors ${
                activeCommunity === c.id ? 'bg-gray-800 ring-1 ring-gray-600' : 'hover:bg-gray-800'
              }`}
            >
              <span
                className="w-2.5 h-2.5 rounded-full flex-shrink-0"
                style={{ backgroundColor: c.color }}
              />
              <span className="text-gray-300 truncate">{c.label}</span>
              <span className="text-gray-600 ml-auto flex-shrink-0">{c.count}</span>
            </button>
          ))}
        </div>

        {/* Selected node detail */}
        {selected && (
          <div className="border-t border-gray-800 p-3">
            <div className="text-gray-500 font-medium mb-1">Selected</div>
            <div className="text-gray-200 font-medium truncate">{selected.label}</div>
            <div className="text-gray-400 mt-0.5">{selected.type}</div>
            <pre className="text-gray-500 mt-1 whitespace-pre-wrap text-[10px] leading-relaxed max-h-24 overflow-y-auto">
              {selected.detail}
            </pre>
          </div>
        )}
      </div>

      {/* Graph canvas */}
      <div ref={containerRef} className="flex-1 bg-gray-950" />
    </div>
  );
}

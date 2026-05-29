// Copula Graph — main React Flow canvas

import { useEffect, useMemo } from 'react';
import {
  ReactFlow, Background, Controls, MiniMap,
  useNodesState, useEdgesState,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { useCopulaStore } from '../../stores/copulaStore';
import { applyDagreLayout, typeColors } from './layout';
import { CopulaNode } from './CopulaNode';
import { CopulaEdge } from './CopulaEdge';

const nodeTypes = { copulaNode: CopulaNode };
const edgeTypes = { copulaEdge: CopulaEdge };

export function CopulaGraph() {
  const { filteredNodes, filteredEdges, isLoading, fetchGraph } = useCopulaStore();
  const [rfNodes, setRfNodes, onNodesChange] = useNodesState([]);
  const [rfEdges, setRfEdges, onEdgesChange] = useEdgesState([]);

  const nodes = useMemo(() => filteredNodes(), [filteredNodes]);
  const edges = useMemo(() => filteredEdges(), [filteredEdges]);

  useEffect(() => { fetchGraph(); }, [fetchGraph]);

  useEffect(() => {
    const layouted = applyDagreLayout(nodes, edges);
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    setRfNodes(layouted.nodes as any);
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    setRfEdges(layouted.edges as any);
  }, [nodes, edges, setRfNodes, setRfEdges]);

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-full text-gray-400">
        <div className="animate-pulse">Loading graph...</div>
      </div>
    );
  }

  if (nodes.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center h-full text-gray-400 gap-3">
        <div className="text-4xl">🕸️</div>
        <div>지식 그래프가 비어 있습니다</div>
        <div className="text-sm">인덱싱을 실행하세요</div>
      </div>
    );
  }

  return (
    <ReactFlow
      nodes={rfNodes}
      edges={rfEdges}
      onNodesChange={onNodesChange}
      onEdgesChange={onEdgesChange}
      nodeTypes={nodeTypes}
      edgeTypes={edgeTypes}
      fitView
      minZoom={0.1}
      maxZoom={2}
      proOptions={{ hideAttribution: true }}
    >
      <Background />
      <Controls position="bottom-right" />
      <MiniMap
        nodeColor={(n: { data?: { node_type?: string } }) => {
          const t = n.data?.node_type ?? "";
          return typeColors[t] || '#6b7280';
        }}
        maskColor="rgba(0,0,0,0.3)"
        position="bottom-left"
      />
    </ReactFlow>
  );
}

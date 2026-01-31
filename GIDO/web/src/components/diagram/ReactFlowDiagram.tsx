import { useCallback, useMemo } from 'react';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  type Node,
  type Edge,
  BackgroundVariant,
  type NodeTypes,
} from 'reactflow';
import 'reactflow/dist/style.css';

interface ReactFlowNode extends Node {
  data: {
    label: string;
    type: string;
  };
}

interface ReactFlowData {
  nodes: ReactFlowNode[];
  edges: Edge[];
}

interface ReactFlowDiagramProps {
  data: ReactFlowData;
  className?: string;
}

// 커스텀 노드 타입
const nodeTypes: NodeTypes = {};

const nodeStyles: Record<string, string> = {
  core: 'bg-blue-500 border-blue-600',
  feature: 'bg-green-500 border-green-600',
  tech: 'bg-amber-500 border-amber-600',
};

export function ReactFlowDiagram({ data, className = '' }: ReactFlowDiagramProps) {
  // 노드 스타일 적용
  const styledNodes = useMemo(() => {
    return data.nodes.map((node) => ({
      ...node,
      style: {
        background: nodeStyles[node.data.type] || '#6b7280',
        color: 'white',
        border: '2px solid',
        borderRadius: '8px',
        padding: '10px 15px',
        fontSize: '12px',
        fontWeight: '500',
        minWidth: '80px',
      } as const,
      className: 'transition-all duration-200 hover:scale-105',
    }));
  }, [data.nodes]);

  const edges = useMemo(() => {
    return data.edges.map((edge) => ({
      ...edge,
      animated: true,
      style: { stroke: '#9ca3af', strokeWidth: 2 } as const,
      type: 'smoothstep' as const,
    }));
  }, [data.edges]);

  const onNodesChange = useCallback(() => {}, []);
  const onEdgesChange = useCallback(() => {}, []);

  return (
    <div className={`reactflow-container bg-gray-50 dark:bg-gray-900 rounded-lg overflow-hidden ${className}`}>
      <ReactFlow
        nodes={styledNodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        nodeTypes={nodeTypes}
        fitView
        attributionPosition="bottom-left"
        minZoom={0.5}
        maxZoom={2}
        defaultEdgeOptions={{
          animated: true,
          style: { stroke: '#9ca3af', strokeWidth: 2 },
        }}
      >
        <Background variant={BackgroundVariant.Dots} gap={12} size={1} />
        <Controls />
        <MiniMap
          nodeColor={(node) => {
            return nodeStyles[node.data.type] || '#6b7280';
          }}
          className="!bg-white dark:!bg-gray-800"
        />
      </ReactFlow>
      <div className="p-3 bg-white dark:bg-gray-800 border-t border-gray-200 dark:border-gray-700">
        <div className="flex items-center gap-4 text-xs text-gray-600 dark:text-gray-400">
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded bg-blue-500"></div>
            <span>Core</span>
          </div>
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded bg-green-500"></div>
            <span>Feature</span>
          </div>
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded bg-amber-500"></div>
            <span>Tech</span>
          </div>
          <div className="ml-auto">React Flow - 드래그, 줌, 미니맵 지원</div>
        </div>
      </div>
    </div>
  );
}

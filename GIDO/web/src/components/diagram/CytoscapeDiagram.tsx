import { useEffect, useRef } from 'react';
import cytoscape from 'cytoscape';
import type { Core, ElementDefinition } from 'cytoscape';

interface CytoscapeData {
  nodes: Array<{ data: { id: string; label: string; type: string } }>;
  edges: Array<{ data: { source: string; target: string } }>;
}

interface CytoscapeDiagramProps {
  data: CytoscapeData;
  className?: string;
}

const nodeColors: Record<string, string> = {
  core: '#3b82f6',
  feature: '#10b981',
  tech: '#f59e0b',
};

export function CytoscapeDiagram({ data, className = '' }: CytoscapeDiagramProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const cyRef = useRef<Core | null>(null);

  useEffect(() => {
    if (!containerRef.current) return;

    // 이전 인스턴스 정리
    if (cyRef.current) {
      cyRef.current.destroy();
    }

    // 요소 변환
    const elements: ElementDefinition[] = [
      ...data.nodes.map((node) => ({
        data: {
          id: node.data.id,
          label: node.data.label,
          type: node.data.type,
        },
      })),
      ...data.edges.map((edge) => ({
        data: {
          id: `${edge.data.source}-${edge.data.target}`,
          source: edge.data.source,
          target: edge.data.target,
        },
      })),
    ];

    // Cytoscape 인스턴스 생성
    const cy = cytoscape({
      container: containerRef.current,
      elements,
      style: [
        {
          selector: 'node',
          style: {
            'background-color': (ele: any) => nodeColors[ele.data('type')] || '#6b7280',
            'label': 'data(label)',
            'text-valign': 'center',
            'text-halign': 'center',
            'width': '60px',
            'height': '60px',
            'font-size': '12px',
            'color': '#ffffff',
            'text-outline-color': '#000000',
            'text-outline-width': '2px',
            'border-width': 2,
            'border-color': '#ffffff',
          },
        },
        {
          selector: 'edge',
          style: {
            'width': 2,
            'line-color': '#9ca3af',
            'target-arrow-color': '#9ca3af',
            'target-arrow-shape': 'triangle',
            'curve-style': 'bezier',
            'arrow-scale': 1,
          },
        },
        {
          selector: 'node:active',
          style: {
            'overlay-color': '#000000',
            'overlay-padding': 10,
          },
        },
      ],
      layout: {
        name: 'breadthfirst',
        directed: true,
        spacingFactor: 1.2,
      },
      minZoom: 0.5,
      maxZoom: 2,
      wheelSensitivity: 0.2,
    });

    cyRef.current = cy;

    // 클린업
    return () => {
      if (cyRef.current) {
        cyRef.current.destroy();
        cyRef.current = null;
      }
    };
  }, [data]);

  return (
    <div className={`cytoscape-container bg-gray-50 dark:bg-gray-900 rounded-lg overflow-hidden ${className}`}>
      <div
        ref={containerRef}
        className="w-full"
        style={{ height: '400px' }}
      />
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
          <div className="ml-auto">마우스 휠로 줌, 드래그로 이동</div>
        </div>
      </div>
    </div>
  );
}

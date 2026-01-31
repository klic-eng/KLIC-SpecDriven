import { useEffect, useRef } from 'react';
import { select } from 'd3';

interface D3Node {
  id: string;
  label: string;
  type: string;
  children?: D3Node[];
}

interface D3DiagramProps {
  data: D3Node;
  className?: string;
}

const nodeColors: Record<string, string> = {
  core: '#3b82f6',
  feature: '#10b981',
  tech: '#f59e0b',
};

export function D3Diagram({ data, className = '' }: D3DiagramProps) {
  const svgRef = useRef<SVGSVGElement>(null);

  useEffect(() => {
    if (!svgRef.current) return;

    const svg = select(svgRef.current);
    svg.selectAll('*').remove();

    const width = 600;
    const height = 400;

    svg.attr('width', width).attr('height', height).attr('viewBox', `0 0 ${width} ${height}`);

    const g = svg.append('g').attr('transform', 'translate(100, 50)');

    // 간단한 트리 레이아웃
    const renderNode = (node: D3Node, x: number, y: number) => {
      const nodeGroup = g.append('g').attr('transform', `translate(${x},${y})`);

      // 노드 원
      nodeGroup
        .append('circle')
        .attr('r', 30)
        .attr('fill', nodeColors[node.type] || '#6b7280')
        .attr('stroke', '#ffffff')
        .attr('stroke-width', 2);

      // 라벨
      nodeGroup
        .append('text')
        .attr('dy', '0.3em')
        .attr('text-anchor', 'middle')
        .attr('fill', 'white')
        .attr('font-size', '11px')
        .attr('font-weight', '500')
        .text(node.label.length > 6 ? node.label.substring(0, 5) + '..' : node.label);

      // 자식 노드 재귀 렌더링
      if (node.children && node.children.length > 0) {
        const childY = y + 100;
        const startX = x - ((node.children.length - 1) * 80) / 2;

        node.children.forEach((child, index) => {
          const childX = startX + index * 80;

          // 링크
          g.append('line')
            .attr('x1', x)
            .attr('y1', y + 30)
            .attr('x2', childX)
            .attr('y2', childY - 30)
            .attr('stroke', '#9ca3af')
            .attr('stroke-width', 2);

          renderNode(child, childX, childY);
        });
      }
    };

    renderNode(data, 250, 50);

  }, [data]);

  return (
    <div className={`d3-container bg-gray-50 dark:bg-gray-900 rounded-lg overflow-hidden ${className}`}>
      <svg ref={svgRef} className="w-full"></svg>
      <div className="p-3 bg-white dark:bg-gray-800 border-t border-gray-200 dark:border-gray-700">
        <div className="flex items-center gap-4 text-xs text-gray-600 dark:text-gray-400">
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded-full bg-blue-500"></div>
            <span>Core</span>
          </div>
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded-full bg-green-500"></div>
            <span>Feature</span>
          </div>
          <div className="flex items-center gap-1">
            <div className="w-3 h-3 rounded-full bg-amber-500"></div>
            <span>Tech</span>
          </div>
          <div className="ml-auto">D3.js Tree Layout</div>
        </div>
      </div>
    </div>
  );
}

// Copula Graph — custom edge

import { BaseEdge, getSmoothStepPath, type EdgeProps } from '@xyflow/react';
import type { CopulaEdge as CopulaEdgeType } from '../../api/copula';
import { edgeColors, edgeWidth, edgeStyle } from './layout';

export function CopulaEdge({
  id, sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition, data,
}: EdgeProps) {
  const edge = data as unknown as CopulaEdgeType;
  const color = edge ? (edgeColors[edge.edge_type] || '#6b7280') : '#6b7280';
  const width = edge ? edgeWidth(edge.confidence_score) : 2;
  const style = edge ? edgeStyle(edge.edge_type) : 'solid';

  const [edgePath] = getSmoothStepPath({
    sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition,
  });

  return (
    <BaseEdge
      id={id}
      path={edgePath}
      style={{
        stroke: color,
        strokeWidth: width,
        strokeDasharray: style === 'dashed' ? '5 5' : undefined,
      }}
    />
  );
}

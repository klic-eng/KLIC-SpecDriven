// Dagre layout for Copula graph

import dagre from '@dagrejs/dagre';
import type { Node, Edge } from '@xyflow/react';
import type { CopulaNode, CopulaEdge } from '../../api/copula';

const NODE_WIDTH: Record<string, number> = {
  Spec: 200, Decision: 180, Experiment: 160, Pattern: 160,
  Rule: 160, Bug: 160, Metric: 160, Concept: 160, Code: 200,
};
const DEFAULT_WIDTH = 180;
const NODE_HEIGHT = 60;

export function applyDagreLayout(
  nodes: CopulaNode[],
  edges: CopulaEdge[],
  direction: 'TB' | 'LR' = 'TB',
): { nodes: Node[]; edges: Edge[] } {
  const g = new dagre.graphlib.Graph();
  g.setDefaultEdgeLabel(() => ({}));
  g.setGraph({ rankdir: direction, nodesep: 50, ranksep: 80 });

  for (const node of nodes) {
    g.setNode(node.id, {
      width: NODE_WIDTH[node.node_type] || DEFAULT_WIDTH,
      height: NODE_HEIGHT,
    });
  }
  for (const edge of edges) {
    g.setEdge(edge.source, edge.target);
  }
  dagre.layout(g);

  const rfNodes: Node[] = nodes.map(node => ({
    id: node.id,
    type: 'copulaNode',
    position: { x: g.node(node.id).x, y: g.node(node.id).y },
    data: node,
  }));

  const rfEdges: Edge[] = edges.map(edge => ({
    id: edge.id,
    source: edge.source,
    target: edge.target,
    type: 'copulaEdge',
    data: edge,
    animated: edge.edge_type === 'ValidatedBy',
  }));

  return { nodes: rfNodes, edges: rfEdges };
}

// Node type colors
export const typeColors: Record<string, string> = {
  Spec: '#3b82f6', Decision: '#8b5cf6', Experiment: '#22c55e',
  Pattern: '#eab308', Rule: '#ef4444', Bug: '#f97316',
  Metric: '#06b6d4', Concept: '#6b7280', Code: '#374151',
};

export const tierColors: Record<string, string> = {
  mvp: '#22c55e', core: '#3b82f6', product: '#eab308', rfp: '#ef4444',
};

// Edge styles by type
export const edgeColors: Record<string, string> = {
  DependsOn: '#a855f7', Implements: '#22c55e', DerivedFrom: '#6b7280',
  Contradicts: '#ef4444', Supersedes: '#f97316', ValidatedBy: '#22c55e',
  InvalidatedBy: '#ef4444', RelatedTo: '#6b7280',
};

export function edgeWidth(confidenceScore: number): number {
  if (confidenceScore >= 0.9) return 3;
  if (confidenceScore >= 0.4) return 2;
  return 1;
}

export function edgeStyle(edgeType: string): string {
  if (['DependsOn', 'InvalidatedBy', 'RelatedTo'].includes(edgeType)) return 'dashed';
  return 'solid';
}

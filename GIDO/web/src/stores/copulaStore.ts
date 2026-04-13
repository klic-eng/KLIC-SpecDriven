// Copula Zustand Store

import { create } from 'zustand';
import { copulaApi, type CopulaNode, type CopulaEdge, type Community } from '../api/copula';

interface CopulaFilters {
  nodeTypes: Set<string>;
  confidenceMin: number;
}

interface CopulaState {
  nodes: CopulaNode[];
  edges: CopulaEdge[];
  communities: Community[];
  healthScore: number;
  isLoading: boolean;
  error: string | null;
  filters: CopulaFilters;

  fetchGraph: () => Promise<void>;
  triggerIndex: () => Promise<void>;
  setFilter: <K extends keyof CopulaFilters>(key: K, value: CopulaFilters[K]) => void;
  toggleNodeType: (type: string) => void;
  filteredNodes: () => CopulaNode[];
  filteredEdges: () => CopulaEdge[];
}

export const useCopulaStore = create<CopulaState>((set, get) => ({
  nodes: [],
  edges: [],
  communities: [],
  healthScore: 0,
  isLoading: false,
  error: null,
  filters: {
    nodeTypes: new Set(),
    confidenceMin: 0,
  },

  fetchGraph: async () => {
    set({ isLoading: true, error: null });
    try {
      const data = await copulaApi.graph();
      // Initialize filters with all node types active
      const allTypes = new Set(data.nodes.map(n => n.node_type));
      set({
        nodes: data.nodes,
        edges: data.edges,
        communities: data.communities,
        healthScore: data.health_score,
        filters: { ...get().filters, nodeTypes: allTypes },
        isLoading: false,
      });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  triggerIndex: async () => {
    set({ isLoading: true, error: null });
    try {
      await copulaApi.index();
      await get().fetchGraph();
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  setFilter: (key, value) => {
    set({ filters: { ...get().filters, [key]: value } });
  },

  toggleNodeType: (type: string) => {
    const current = new Set(get().filters.nodeTypes);
    if (current.has(type)) current.delete(type); else current.add(type);
    set({ filters: { ...get().filters, nodeTypes: current } });
  },

  filteredNodes: () => {
    const { nodes, filters } = get();
    return nodes.filter(n =>
      filters.nodeTypes.has(n.node_type) && n.confidence_score >= filters.confidenceMin
    );
  },

  filteredEdges: () => {
    const { edges, filters } = get();
    const nodeIds = new Set(get().filteredNodes().map(n => n.id));
    return edges.filter(e =>
      nodeIds.has(e.source) && nodeIds.has(e.target)
    );
  },
}));

// Copula Zustand Store

import { create } from 'zustand';
import {
  copulaApi,
  type CopulaNode,
  type CopulaEdge,
  type Community,
  type CopulaConfig,
  type DirEntry,
} from '../api/copula';

interface CopulaFilters {
  nodeTypes: Set<string>;
  confidenceMin: number;
}

interface CopulaState {
  // Graph data
  nodes: CopulaNode[];
  edges: CopulaEdge[];
  communities: Community[];
  healthScore: number;
  isLoading: boolean;
  isIndexing: boolean;
  isExporting: boolean;
  isSavingSnapshot: boolean;
  error: string | null;
  actionMessage: string | null;
  filters: CopulaFilters;

  // Config data
  config: CopulaConfig | null;
  browseEntries: DirEntry[];
  showConfig: boolean;
  showBrowser: boolean;
  browsePath: string;

  // Graph actions
  fetchGraph: () => Promise<void>;
  triggerIndex: () => Promise<void>;
  exportGraph: (format: 'json' | 'html' | 'obsidian') => Promise<void>;
  saveSnapshot: () => Promise<void>;
  clearActionMessage: () => void;
  setFilter: <K extends keyof CopulaFilters>(key: K, value: CopulaFilters[K]) => void;
  toggleNodeType: (type: string) => void;
  filteredNodes: () => CopulaNode[];
  filteredEdges: () => CopulaEdge[];

  // Config actions
  fetchConfig: () => Promise<void>;
  toggleAutoIndex: () => Promise<void>;
  addSource: (source: { name: string; path: string; language: string }) => Promise<void>;
  removeSource: (name: string) => Promise<void>;
  browseDirectory: (path?: string) => Promise<void>;
  setShowConfig: (show: boolean) => void;
  setShowBrowser: (show: boolean) => void;
}

export const useCopulaStore = create<CopulaState>((set, get) => ({
  nodes: [],
  edges: [],
  communities: [],
  healthScore: 0,
  isLoading: false,
  isIndexing: false,
  isExporting: false,
  isSavingSnapshot: false,
  error: null,
  actionMessage: null,
  filters: {
    nodeTypes: new Set(),
    confidenceMin: 0,
  },

  // Config
  config: null,
  browseEntries: [],
  showConfig: false,
  showBrowser: false,
  browsePath: '.',

  fetchGraph: async () => {
    set({ isLoading: true, error: null });
    try {
      const data = await copulaApi.graph();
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
    set({ isIndexing: true, error: null, actionMessage: null });
    try {
      const result = await copulaApi.index();
      if (result.success) {
        await get().fetchGraph();
        await get().fetchConfig();
        set({ actionMessage: result.message, isIndexing: false });
        return;
      }
      set({ error: result.message, isIndexing: false });
    } catch (e) {
      set({ error: String(e), isIndexing: false });
    }
  },

  exportGraph: async (format) => {
    set({ isExporting: true, error: null, actionMessage: null });
    try {
      const result = await copulaApi.exportGraph(format);
      set({ actionMessage: result.message, isExporting: false });
    } catch (e) {
      set({ error: String(e), isExporting: false });
    }
  },

  saveSnapshot: async () => {
    set({ isSavingSnapshot: true, error: null, actionMessage: null });
    try {
      const result = await copulaApi.saveSnapshot();
      set({ actionMessage: result.message, isSavingSnapshot: false });
    } catch (e) {
      set({ error: String(e), isSavingSnapshot: false });
    }
  },

  clearActionMessage: () => set({ actionMessage: null }),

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
    const { edges } = get();
    const nodeIds = new Set(get().filteredNodes().map(n => n.id));
    return edges.filter(e =>
      nodeIds.has(e.source) && nodeIds.has(e.target)
    );
  },

  // Config actions
  fetchConfig: async () => {
    try {
      const config = await copulaApi.getConfig();
      set({ config });
    } catch (e) {
      // Non-critical — don't set error
    }
  },

  toggleAutoIndex: async () => {
    const { config } = get();
    if (!config) return;
    try {
      const updated = await copulaApi.updateConfig({
        auto_index_on_start: !config.auto_index_on_start,
      });
      set({ config: updated });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  addSource: async (source) => {
    try {
      const updated = await copulaApi.addSource(source);
      set({ config: updated });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  removeSource: async (name) => {
    try {
      const updated = await copulaApi.removeSource(name);
      set({ config: updated });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  browseDirectory: async (path) => {
    try {
      const entries = await copulaApi.browseDirectory(path);
      set({ browseEntries: entries, browsePath: path || '.' });
    } catch (e) {
      set({ error: String(e) });
    }
  },

  setShowConfig: (show) => set({ showConfig: show }),
  setShowBrowser: (show) => set({ showBrowser: show }),
}));

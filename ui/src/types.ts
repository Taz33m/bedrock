export interface GraphNode {
  id: string;
  name: string;
  kind: string;
  visibility: string;
  file_path: string;
  line: number;
  x?: number;
  y?: number;
  fx?: number | null;
  fy?: number | null;
}

export interface GraphEdge {
  source: GraphNode | string;
  target: GraphNode | string;
  kind: string;
}

export interface GraphData {
  nodes: GraphNode[];
  edges: GraphEdge[];
}

export interface QueryResult {
  type: 'symbol' | 'count' | 'other';
  data: any;
}

export interface GraphStats {
  entity_count: number;
  file_count: number;
  symbol_count: number;
  edge_count: number;
}

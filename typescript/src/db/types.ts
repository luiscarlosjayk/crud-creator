export interface NodeRecord {
  id: number;
  kind: string;
  body: Record<string, unknown>;
}

export interface EdgeRecord {
  kind: string;
  source_id: number;
  target_id: number;
  properties: Record<string, unknown>;
}

export interface SimpleGraph {
  insertNode(kind: string, body: Record<string, unknown>): Promise<number>;
  getNodeById<T>(id: number): Promise<T | null>;
  listNodes<T>(kind: string): Promise<T[]>;
  countNodes(kind: string): Promise<number>;
  updateNodeBody(id: number, body: Record<string, unknown>): Promise<void>;
  deleteNodeById(id: number): Promise<void>;
  insertEdge(
    kind: string,
    sourceId: number,
    targetId: number,
    properties?: Record<string, unknown>
  ): Promise<void>;
  deleteEdge(kind: string, sourceId: number, targetId: number): Promise<void>;
  getTargets<T>(
    sourceId: number,
    edgeKind: string,
    nodeKind: string
  ): Promise<T[]>;
  getTarget<T>(
    sourceId: number,
    edgeKind: string,
    nodeKind: string
  ): Promise<T | null>;
}

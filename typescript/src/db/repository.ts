import { createClient, type Client } from '@libsql/client';
import { SimpleGraph, NodeRecord, EdgeRecord } from './types';
import { DatabaseError, NotFoundError, ValidationError } from './errors';

export class Repository implements SimpleGraph {
  private client: Client;

  constructor(connectionUrl?: string, authToken?: string) {
    const url = connectionUrl || process.env.TURSO_CONNECTION_URL || 'file:./app.db';
    const token = authToken || process.env.TURSO_AUTH_TOKEN;

    this.client = createClient({
      url,
      ...(token && { authToken: token }),
    });
  }

  async initialize(): Promise<void> {
    await this.client.execute(`
      CREATE TABLE IF NOT EXISTS nodes (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        kind TEXT NOT NULL,
        body TEXT NOT NULL,
        created_at TEXT DEFAULT CURRENT_TIMESTAMP,
        updated_at TEXT DEFAULT CURRENT_TIMESTAMP
      )
    `);

    await this.client.execute(`
      CREATE TABLE IF NOT EXISTS edges (
        kind TEXT NOT NULL,
        source_id INTEGER NOT NULL,
        target_id INTEGER NOT NULL,
        properties TEXT,
        created_at TEXT DEFAULT CURRENT_TIMESTAMP,
        PRIMARY KEY (kind, source_id, target_id),
        FOREIGN KEY (source_id) REFERENCES nodes(id) ON DELETE CASCADE,
        FOREIGN KEY (target_id) REFERENCES nodes(id) ON DELETE CASCADE
      )
    `);

    await this.client.execute(`
      CREATE INDEX IF NOT EXISTS idx_nodes_kind ON nodes(kind)
    `);

    await this.client.execute(`
      CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id)
    `);

    await this.client.execute(`
      CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id)
    `);
  }

  async insertNode(kind: string, body: Record<string, unknown>): Promise<number> {
    if (!kind) {
      throw new ValidationError('Node kind is required');
    }

    const bodyStr = JSON.stringify(body || {});
    const result = await this.client.execute({
      sql: `INSERT INTO nodes (kind, body) VALUES (?, ?)`,
      args: [kind, bodyStr],
    });

    if (!result.lastInsertRowid) {
      throw new DatabaseError('Failed to insert node');
    }

    return Number(result.lastInsertRowid);
  }

  async getNodeById<T>(id: number): Promise<T | null> {
    if (!Number.isInteger(id) || id <= 0) {
      throw new ValidationError('Invalid node ID');
    }

    const result = await this.client.execute({
      sql: `SELECT id, kind, body FROM nodes WHERE id = ?`,
      args: [id],
    });

    if (result.rows.length === 0) {
      return null;
    }

    const row = result.rows[0];
    const body = JSON.parse(String(row.body));

    return { id: row.id, ...body } as T;
  }

  async listNodes<T>(kind: string): Promise<T[]> {
    if (!kind) {
      throw new ValidationError('Node kind is required');
    }

    const result = await this.client.execute({
      sql: `SELECT id, body FROM nodes WHERE kind = ? ORDER BY created_at DESC`,
      args: [kind],
    });

    return result.rows.map((row) => {
      const body = JSON.parse(String(row.body));
      return { id: row.id, ...body } as T;
    });
  }

  async countNodes(kind: string): Promise<number> {
    if (!kind) {
      throw new ValidationError('Node kind is required');
    }

    const result = await this.client.execute({
      sql: `SELECT COUNT(*) as count FROM nodes WHERE kind = ?`,
      args: [kind],
    });

    return Number(result.rows[0]?.count || 0);
  }

  async updateNodeBody(id: number, body: Record<string, unknown>): Promise<void> {
    if (!Number.isInteger(id) || id <= 0) {
      throw new ValidationError('Invalid node ID');
    }

    const bodyStr = JSON.stringify(body || {});
    const result = await this.client.execute({
      sql: `UPDATE nodes SET body = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?`,
      args: [bodyStr, id],
    });

    if (result.rowsAffected === 0) {
      throw new NotFoundError('Node not found');
    }
  }

  async deleteNodeById(id: number): Promise<void> {
    if (!Number.isInteger(id) || id <= 0) {
      throw new ValidationError('Invalid node ID');
    }

    const result = await this.client.execute({
      sql: `DELETE FROM nodes WHERE id = ?`,
      args: [id],
    });

    if (result.rowsAffected === 0) {
      throw new NotFoundError('Node not found');
    }
  }

  async insertEdge(
    kind: string,
    sourceId: number,
    targetId: number,
    properties?: Record<string, unknown>
  ): Promise<void> {
    if (!kind || !Number.isInteger(sourceId) || !Number.isInteger(targetId)) {
      throw new ValidationError('Invalid edge parameters');
    }

    const propertiesStr = properties ? JSON.stringify(properties) : null;

    try {
      await this.client.execute({
        sql: `
          INSERT INTO edges (kind, source_id, target_id, properties)
          VALUES (?, ?, ?, ?)
        `,
        args: [kind, sourceId, targetId, propertiesStr],
      });
    } catch (error) {
      if (String(error).includes('UNIQUE constraint failed')) {
        throw new DatabaseError('Edge already exists');
      }
      throw error;
    }
  }

  async deleteEdge(kind: string, sourceId: number, targetId: number): Promise<void> {
    if (!kind || !Number.isInteger(sourceId) || !Number.isInteger(targetId)) {
      throw new ValidationError('Invalid edge parameters');
    }

    const result = await this.client.execute({
      sql: `
        DELETE FROM edges
        WHERE kind = ? AND source_id = ? AND target_id = ?
      `,
      args: [kind, sourceId, targetId],
    });

    if (result.rowsAffected === 0) {
      throw new NotFoundError('Edge not found');
    }
  }

  async getTargets<T>(
    sourceId: number,
    edgeKind: string,
    nodeKind: string
  ): Promise<T[]> {
    if (!Number.isInteger(sourceId) || !edgeKind || !nodeKind) {
      throw new ValidationError('Invalid parameters');
    }

    const result = await this.client.execute({
      sql: `
        SELECT n.id, n.body FROM nodes n
        INNER JOIN edges e ON e.target_id = n.id
        WHERE e.source_id = ? AND e.kind = ? AND n.kind = ?
        ORDER BY n.created_at DESC
      `,
      args: [sourceId, edgeKind, nodeKind],
    });

    return result.rows.map((row) => {
      const body = JSON.parse(String(row.body));
      return { id: row.id, ...body } as T;
    });
  }

  async getTarget<T>(
    sourceId: number,
    edgeKind: string,
    nodeKind: string
  ): Promise<T | null> {
    const targets = await this.getTargets<T>(sourceId, edgeKind, nodeKind);
    return targets[0] || null;
  }
}

import { drizzle } from 'drizzle-orm/node-postgres';
import type { Client } from 'pg';
import { record } from '../sent.ts';
import * as schema from './schema.ts';

/** Takes every statement and finds nothing. */
const client = {
  async query(query: string | { text: string }) {
    record(typeof query === 'string' ? query : query.text);
    return { rows: [], rowCount: 0 };
  },
} as unknown as Client;

export const db = drizzle(client, { schema });

export const snakeDb = drizzle(client, { schema, casing: 'snake_case' });

export type Db = typeof db;

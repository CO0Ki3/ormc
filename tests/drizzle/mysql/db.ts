import { drizzle } from 'drizzle-orm/mysql2';
import type { Connection } from 'mysql2/promise';
import { record } from '../sent.ts';
import * as schema from './schema.ts';

/** Takes every statement and finds nothing. */
const client = {
  async query(query: string | { sql: string }) {
    record(typeof query === 'string' ? query : query.sql);
    return [[], []];
  },
} as unknown as Connection;

export const db = drizzle(client, { schema, mode: 'default' });

export const snakeDb = drizzle(client, { schema, mode: 'default', casing: 'snake_case' });

export type Db = typeof db;

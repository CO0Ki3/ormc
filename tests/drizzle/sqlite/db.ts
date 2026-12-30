import type { SQL } from 'drizzle-orm';
import { drizzle } from 'drizzle-orm/sqlite-proxy';
import { record } from '../sent.ts';
import * as schema from './schema.ts';

/** Takes every statement and finds nothing. */
async function client(query: string) {
  record(query);
  return { rows: [] };
}

const plain = drizzle(client, { schema });

/** What the others call `execute` is `run` here. */
export const db = Object.assign(plain, { execute: (query: SQL) => plain.run(query) });

export const snakeDb = drizzle(client, undefined, { schema, casing: 'snake_case' });

export type Db = typeof db;

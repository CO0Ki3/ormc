/** Queries that depend on what ran before them: rounds of a loop, failures, and what was added later. */
import { and, between, desc, eq, gt, gte, inArray, isNull, lte, ne, sql, type SQL } from 'drizzle-orm';
import { db, type Db } from '#db';
import { customers, orders, reviews } from '#schema';
import { failNext } from '../sent.ts';

export async function firstRound(ids: number[]) {
  let first = true;
  for (const id of ids) {
    if (first) {
      await db.delete(orders).where(isNull(orders.note));
      first = false;
    } else {
      await db.update(orders).set({ note: 'later' }).where(eq(orders.id, id));
    }
  }
}

export async function pagesByCursor() {
  let cursor: number | undefined;
  let round = 0;
  while (round < 3) {
    const conditions: SQL[] = [isNull(orders.deletedAt)];
    if (cursor) conditions.push(gt(orders.id, cursor));
    await db.select({ id: orders.id }).from(orders).where(and(...conditions)).orderBy(orders.id).limit(10);
    cursor = 5;
    round += 1;
  }
}

export async function pagesFromNull() {
  let last: number | null = null;
  for (;;) {
    await db.select({ id: orders.id }).from(orders).where(last === null ? undefined : gt(orders.id, last)).limit(10);
    if (last !== null) break;
    last = 7;
  }
}

export async function offsets() {
  let offset = 0;
  do {
    await db.select({ id: orders.id }).from(orders).orderBy(orders.id).limit(10).offset(offset);
    offset += 10;
  } while (offset < 30);
}

export async function lastBefore(ids: number[]) {
  let previous: number | undefined;
  for (const id of ids) {
    if (previous !== undefined) await db.update(orders).set({ buyerId: previous }).where(eq(orders.id, id));
    previous = id;
  }
}

export async function memberOfState(ids: number[]) {
  const state = { started: false };
  for (const id of ids) {
    if (state.started) await db.delete(orders).where(eq(orders.id, id));
    state.started = true;
  }
}

export async function stateOfCallback(ids: number[]) {
  let first = true;
  const all: Promise<unknown>[] = [];
  ids.forEach((id) => {
    all.push(first ? db.delete(orders).where(isNull(orders.note)).execute() : db.delete(orders).where(eq(orders.id, id)).execute());
    first = false;
  });
  await Promise.all(all);
}

export async function caught(id: number, active?: boolean) {
  if (active) failNext();
  await db.delete(orders).where(eq(orders.id, id)).catch(() => db.update(orders).set({ note: 'kept' }).where(eq(orders.id, id)));
}

export async function rejected(id: number, active?: boolean) {
  if (active) failNext();
  await db.delete(orders).where(eq(orders.id, id)).then(
    () => db.delete(customers).where(eq(customers.id, id)),
    () => db.update(orders).set({ note: 'kept' }).where(eq(orders.id, id)),
  );
}

export async function appended(name?: string | null, active?: boolean) {
  const query = sql`select ${customers.id} from ${customers} where true`;
  if (active) query.append(sql` and ${customers.active}`);
  if (name) query.append(sql` and ${customers.name} = ${name}`);
  await db.execute(query);
}

export async function appendedLater(name?: string | null) {
  const query = sql`select count(*) from ${customers}`;
  await db.execute(query);
  if (name) query.append(sql` where ${customers.name} = ${name}`);
  await db.execute(query);
}

const byName = {
  from: (value: number) => gte(orders.id, value),
  to: (value: number) => lte(orders.id, value),
  stars: (value: number) => inArray(orders.id, db.select({ id: reviews.orderId }).from(reviews).where(eq(reviews.stars, value))),
};

export async function filtersByName({ from, to, stars }: { from?: number; to?: number; stars?: number }) {
  const given = { from, to, stars };
  const conditions: SQL[] = [isNull(orders.deletedAt)];
  for (const key in byName) {
    const value = given[key as keyof typeof given];
    if (value !== undefined) conditions.push(byName[key as keyof typeof byName](value));
  }
  return db.select({ id: orders.id }).from(orders).where(and(...conditions));
}

async function inTransaction<T>(work: (tx: Db) => Promise<T>) {
  return db.transaction((tx) => work(tx as unknown as Db));
}

export async function transactionInTransaction(id: number) {
  return inTransaction(async (tx) => {
    await tx.delete(reviews).where(eq(reviews.orderId, id));
    return inTransaction((inner) => inner.delete(orders).where(eq(orders.id, id)));
  });
}

export async function methodByName(id: number, active?: boolean) {
  const method = active ? 'findFirst' : 'findMany';
  // The types of the two do not fit together.
  return (db.query.orders as any)[method]({ columns: { id: true }, where: eq(orders.id, id) });
}

export async function questionsAboutOneList(ids: number[]) {
  if (ids.some((id) => id > 5)) return;
  if (ids.some((id) => id > 1)) await db.delete(orders).where(eq(orders.id, 1));
  await db.select({ id: orders.id }).from(orders).orderBy(desc(orders.id));
}

// Other than in a text or for `like`, where Drizzle leaves out the parameter and no database takes the rest.
export async function undefinedForAnOperator(name?: string) {
  await db.select({ id: customers.id }).from(customers).where(eq(customers.name, name as string));
  await db.select({ id: customers.id }).from(customers).where(and(ne(customers.name, name as string), eq(customers.id, 1)));
  await db.select({ id: customers.id }).from(customers).where(between(customers.name, name as string, 'z'));
  await db.select({ id: customers.id }).from(customers).where(inArray(customers.name, [name as string, 'b']));
}

export async function undefinedOfAMissingRow() {
  const rows = await db.select({ id: orders.id }).from(orders);
  await db.delete(reviews).where(eq(reviews.orderId, rows[0]?.id as number));
}

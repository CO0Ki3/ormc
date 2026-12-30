/** Queries that depend on their arguments. */
import { and, asc, count, desc, eq, exists, gt, gte, inArray, isNull, like, lt, lte, or, sql, type SQL } from 'drizzle-orm';
import { db } from '#db';
import { customers, orderLines, orders, reviews } from '#schema';
import { hasStatus, nameContains, notDeleted, type Status } from './conditions.ts';

export async function pushed(name?: string | null, status?: Status) {
  const conditions = [];
  if (name) {
    conditions.push(like(customers.name, `%${name}%`));
  }
  if (status) {
    conditions.push(eq(orders.status, status));
  }
  return db
    .select({ id: orders.id })
    .from(orders)
    .innerJoin(customers, eq(orders.buyerId, customers.id))
    .where(and(...conditions));
}

export async function pushedAfterFirst(status?: Status, minimum?: number) {
  const conditions: SQL[] = [isNull(orders.deletedAt)];
  if (status !== undefined) conditions.push(eq(orders.status, status));
  if (minimum !== undefined) conditions.push(gte(orders.id, minimum));
  return db.select({ id: orders.id }).from(orders).where(and(...conditions)).orderBy(desc(orders.id));
}

export async function pushedOrNothing(name?: string | null, email?: string | null) {
  const conditions: SQL[] = [];
  if (name != null) conditions.push(eq(customers.name, name));
  if (email !== null) conditions.push(eq(customers.email, email ?? 'none'));
  const where = conditions.length > 0 ? and(...conditions) : undefined;
  return db.select({ id: customers.id }).from(customers).where(where);
}

export async function oneOrMore(status?: Status, minimum?: number) {
  const filters = [];
  if (status) filters.push(eq(orders.status, status));
  if (minimum) filters.push(gt(orders.id, minimum));
  let query = db.select({ id: orders.id }).from(orders).$dynamic();
  if (filters.length === 1) query = query.where(filters[0]);
  else if (filters.length > 1) query = query.where(or(...filters));
  return query;
}

export async function ternaries(name?: string | null, status?: Status) {
  return db
    .select({ id: orders.id })
    .from(orders)
    .innerJoin(customers, eq(orders.buyerId, customers.id))
    .where(
      and(
        name ? like(customers.name, `%${name}%`) : undefined,
        status ? eq(orders.status, status) : undefined,
      ),
    );
}

export async function shortCircuit(status?: Status, active?: boolean) {
  return db
    .select({ id: orders.id })
    .from(orders)
    .innerJoin(customers, eq(orders.buyerId, customers.id))
    .where(and(isNull(orders.deletedAt), status && eq(orders.status, status), active === undefined ? undefined : eq(customers.active, active)));
}

export async function wholeWhere(status?: Status) {
  return db.select({ id: orders.id }).from(orders).where(status ? eq(orders.status, status) : undefined);
}

export async function reassigned(name?: string | null, email?: string | null) {
  let where: SQL | undefined = eq(customers.active, true);
  if (name) where = and(where, eq(customers.name, name));
  if (email) where = or(where, eq(customers.email, email));
  return db.select({ id: customers.id }).from(customers).where(where);
}

export async function filtered(name?: string | null, email?: string | null) {
  const conditions = [
    name && eq(customers.name, name),
    email ? eq(customers.email, email) : null,
    eq(customers.active, true),
  ].filter(Boolean) as SQL[];
  return db.select({ id: customers.id }).from(customers).where(and(...conditions));
}

export async function helpers(name?: string | null, status?: Status, includeDeleted = false) {
  return db
    .select({ id: orders.id })
    .from(orders)
    .innerJoin(customers, eq(orders.buyerId, customers.id))
    .where(and(nameContains(name), hasStatus(status), includeDeleted ? undefined : notDeleted));
}

export async function anyColumn(search?: string | null) {
  const pattern = search?.trim() ? `%${search.trim()}%` : null;
  return db
    .select({ id: customers.id })
    .from(customers)
    .where(pattern ? or(like(customers.name, pattern), like(customers.email, pattern)) : undefined)
    .limit(10);
}

export async function anyOf(name?: string | null, email?: string | null) {
  const any = or(name ? eq(customers.name, name) : undefined, email ? eq(customers.email, email) : undefined);
  return db.select({ id: customers.id }).from(customers).where(and(eq(customers.active, true), any));
}

export async function words(texts: string[]) {
  const conditions = texts.map((text) => like(customers.name, `%${text}%`));
  return db.select({ id: customers.id }).from(customers).where(and(eq(customers.active, true), ...conditions));
}

export async function loop(texts: string[]) {
  const conditions: SQL[] = [];
  for (const text of texts) {
    conditions.push(or(like(customers.name, text), like(customers.email, text))!);
  }
  return db.select({ id: customers.id }).from(customers).where(or(...conditions));
}

export async function list(ids: number[]) {
  return db.select({ id: orders.id }).from(orders).where(inArray(orders.id, ids));
}

export async function listIfAny(ids: number[]) {
  if (ids.length === 0) {
    return [];
  }
  return db.select({ id: orders.id }).from(orders).where(inArray(orders.id, ids));
}

export async function sqlList(ids: number[]) {
  return db.select({ id: orders.id }).from(orders).where(sql`${orders.id} in ${ids}`);
}

export async function range({ from, to }: { from?: number; to?: number }) {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(and(from !== undefined ? gte(orders.id, from) : undefined, to !== undefined ? lte(orders.id, to) : undefined));
}

export async function byKind(status?: Status) {
  let where: SQL | undefined;
  switch (status) {
    case 'placed':
    case 'paid':
      where = isNull(orders.deletedAt);
      break;
    case 'shipped':
      where = eq(orders.status, status);
      break;
    default:
      where = undefined;
  }
  return db.select({ id: orders.id }).from(orders).where(where);
}

export async function dynamicJoin(name?: string | null, minimum?: number) {
  let query = db.select({ id: orders.id }).from(orders).$dynamic();
  if (name) {
    query = query.innerJoin(customers, eq(orders.buyerId, customers.id)).where(eq(customers.name, name));
  }
  // It takes the place of the one before.
  if (minimum !== undefined) {
    query = query.where(gte(orders.id, minimum));
  }
  return query;
}

export async function changedInPlace(status?: Status, limit?: number) {
  const query = db.select({ id: orders.id }).from(orders).$dynamic();
  if (status) query.where(eq(orders.status, status));
  if (limit !== undefined) query.limit(limit);
  return await query;
}

export async function existsIf(sku?: string | null) {
  const lines = db.select({ id: orderLines.id }).from(orderLines);
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(sku ? exists(lines.where(and(eq(orderLines.orderId, orders.id), eq(orderLines.sku, sku)))) : undefined);
}

export async function sortedBy(sort?: 'name' | 'date', direction: 'asc' | 'desc' = 'asc') {
  const column = sort === 'name' ? customers.name : customers.createdAt;
  return db
    .select({ id: customers.id })
    .from(customers)
    .orderBy(direction === 'desc' ? desc(column) : asc(column));
}

const sortColumns = { name: customers.name, date: customers.createdAt } as const;

export async function sortedByMap(sort?: 'name' | 'date', direction?: 'asc' | 'desc') {
  const order = direction === 'asc' ? asc : desc;
  return db
    .select({ id: customers.id })
    .from(customers)
    .orderBy(order(sortColumns[sort ?? 'date']), asc(customers.id));
}

export async function sortedByMany(sort?: 'name' | 'date') {
  const order: SQL[] = [];
  if (sort === 'name') order.push(asc(customers.name));
  if (sort) order.push(desc(customers.id));
  return db.select({ id: customers.id }).from(customers).orderBy(...order);
}

export async function pages(status?: Status, page = 1, size = 20) {
  const where = status ? eq(orders.status, status) : undefined;
  const [rows, [{ total }]] = await Promise.all([
    db.select({ id: orders.id }).from(orders).where(where).orderBy(asc(orders.id)).limit(size).offset((page - 1) * size),
    db.select({ total: count() }).from(orders).where(where),
  ]);
  return { rows, total };
}

export async function after(cursor?: number | null) {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(and(isNull(orders.deletedAt), cursor ? lt(orders.id, cursor) : undefined))
    .orderBy(desc(orders.id))
    .limit(21);
}

export async function columnsIf(withNote: boolean) {
  return db.select({ id: orders.id, ...(withNote ? { note: orders.note } : {}) }).from(orders);
}

export async function sqlPiece(status?: Status) {
  const only = status ? sql`where ${orders.status} = ${status}` : sql``;
  return db.execute(sql`select count(*) from ${orders} ${only}`);
}

export async function sqlJoined(name?: string | null, email?: string | null) {
  const parts: SQL[] = [];
  if (name) parts.push(sql`${customers.name} = ${name}`);
  if (email) parts.push(sql`${customers.email} = ${email}`);
  const where = parts.length ? sql`where ${sql.join(parts, sql` and `)}` : sql.empty();
  return db.execute(sql`select 1 from ${customers} ${where}`);
}

export async function relationsIf(status?: Status, withLines = false) {
  return db.query.orders.findMany({
    columns: { id: true },
    where: status ? eq(orders.status, status) : undefined,
    with: withLines ? { lines: { columns: { sku: true } } } : undefined,
  });
}

export async function relationsWhere(status?: Status, minimum?: number) {
  return db.query.orders.findMany({
    columns: { id: true },
    where: (table, { and, eq, gte }) => {
      const conditions = [];
      if (status) conditions.push(eq(table.status, status));
      if (minimum) conditions.push(gte(table.id, minimum));
      return and(...conditions);
    },
  });
}

export async function insertOptional(note?: string | null) {
  await db.insert(orders).values({ buyerId: 1, note });
}

export async function insertAll(texts: string[]) {
  await db.insert(orderLines).values(texts.map((sku) => ({ orderId: 1, sku, quantity: 1, unitPrice: 1 })));
}

export async function removeEach(ids: number[]) {
  for (const id of ids) {
    await db.delete(orders).where(eq(orders.id, id));
  }
}

const sizes = [5, 20] as const;

export async function kindOfSize(rows: number) {
  const word = rows > sizes[0] ? 'desc' : 'asc';
  return db.select({ id: orders.id }).from(orders).orderBy(sql.raw(`id ${word}`)).limit(rows);
}

export async function updateGiven(id: number, name?: string, email?: string) {
  await db.update(customers).set({ name, email }).where(eq(customers.id, id));
}

export async function updateSpread(id: number, name?: string, active?: boolean) {
  await db
    .update(customers)
    .set({ ...(name && { name }), ...(active !== undefined ? { active } : {}), email: 'a' })
    .where(eq(customers.id, id));
}

export async function updateChanges(id: number, stars?: number, hidden?: boolean) {
  const changes: Partial<typeof reviews.$inferInsert> = {};
  if (stars !== undefined) changes.stars = stars;
  if (hidden !== undefined) changes.hidden = hidden;
  await db.update(reviews).set(changes).where(eq(reviews.id, id));
}

export async function removeIf(id: number, soft: boolean) {
  if (soft) {
    await db.update(orders).set({ deletedAt: new Date(0) }).where(eq(orders.id, id));
    return;
  }
  await db.delete(orders).where(eq(orders.id, id));
}

export async function steps(id: number, note?: string | null) {
  await db.transaction(async (tx) => {
    await tx.update(orders).set({ status: 'cancelled' }).where(eq(orders.id, id));
    if (note) {
      await tx.update(orders).set({ note }).where(eq(orders.id, id));
    }
  });
}

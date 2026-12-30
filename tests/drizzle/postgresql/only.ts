/** What only PostgreSQL has. */
import { and, desc, eq, gt, ilike, inArray, sql } from 'drizzle-orm';
import { intersect } from 'drizzle-orm/pg-core';
import { db } from './db.ts';
import { customers, orderLines, orders, orderTags, reviews } from './schema.ts';

export async function anyCase(search?: string | null) {
  return db.select({ id: customers.id }).from(customers).where(search ? ilike(customers.name, `%${search}%`) : undefined);
}

export async function insertReturning() {
  const [customer] = await db.insert(customers).values({ name: 'a', email: 'b' }).returning();
  return customer;
}

export async function insertReturningId() {
  return db.insert(orders).values({ buyerId: 1 }).returning({ id: orders.id });
}

export async function insertOrNothing() {
  await db.insert(orderTags).values({ orderId: 1, tagId: 2 }).onConflictDoNothing();
}

export async function insertOrNothingFor() {
  await db.insert(customers).values({ name: 'a', email: 'b' }).onConflictDoNothing({ target: customers.email });
}

export async function insertOrUpdate(newName: string) {
  await db
    .insert(customers)
    .values({ name: newName, email: 'b' })
    .onConflictDoUpdate({ target: customers.email, set: { name: newName, active: sql`excluded.active` } });
}

export async function insertOrUpdateIf() {
  await db
    .insert(orderTags)
    .values({ orderId: 1, tagId: 2 })
    .onConflictDoUpdate({
      target: [orderTags.orderId, orderTags.tagId],
      set: { tagId: 3 },
      setWhere: gt(orderTags.tagId, 1),
    })
    .returning();
}

export async function updateReturning(id: number, name?: string) {
  const [customer] = await db.update(customers).set({ name, active: true }).where(eq(customers.id, id)).returning();
  return customer;
}

export async function updateFrom() {
  await db
    .update(orders)
    .set({ note: customers.name })
    .from(customers)
    .where(and(eq(orders.buyerId, customers.id), eq(customers.active, false)));
}

export async function removeReturning(id: number) {
  return db.delete(reviews).where(eq(reviews.id, id)).returning({ id: reviews.id });
}

export async function distinctOn() {
  return db.selectDistinctOn([orders.buyerId]).from(orders).orderBy(orders.buyerId, desc(orders.placedAt));
}

export async function fullJoin() {
  return db.select({ id: orders.id }).from(orders).fullJoin(customers, eq(orders.buyerId, customers.id));
}

export async function lateral() {
  const last = db.select().from(orders).where(eq(orders.buyerId, customers.id)).orderBy(desc(orders.id)).limit(1).as('last');
  return db.select({ id: customers.id, last: last.id }).from(customers).leftJoinLateral(last, sql`true`);
}

export async function lockedNext() {
  return db.select({ id: orders.id }).from(orders).where(eq(orders.status, 'placed')).limit(1).for('update', { skipLocked: true });
}

export async function casts() {
  return db
    .select({ rows: sql<number>`count(*)::int`, paid: sql<number>`count(*) filter (where ${orders.status} = 'paid')::int` })
    .from(orders);
}

export async function nullsLast() {
  return db.select({ id: orders.id }).from(orders).orderBy(sql`${orders.note} desc nulls last`);
}

export async function anyInList(ids: number[]) {
  return db.select({ id: orders.id }).from(orders).where(sql`${orders.id} = any(${ids})`);
}

export async function withChanges() {
  const removed = db.$with('removed').as(
    db.delete(orderLines).where(eq(orderLines.quantity, 0)).returning({ orderId: orderLines.orderId }),
  );
  return db.with(removed).update(orders).set({ note: 'x' }).where(inArray(orders.id, db.select().from(removed)));
}

export async function intersected() {
  return intersect(db.select({ id: orders.id }).from(orders), db.select({ id: customers.id }).from(customers));
}

export async function prepared() {
  const query = db.select({ id: orders.id }).from(orders).where(eq(orders.id, sql.placeholder('id'))).prepare('one');
  return query.execute({ id: 1 });
}

export async function locked(id: number) {
  return db.select({ id: orders.id }).from(orders).where(eq(orders.id, id)).for('update');
}

export async function lockedOf(id: number) {
  return db
    .select({ id: orders.id })
    .from(orders)
    .innerJoin(customers, eq(orders.buyerId, customers.id))
    .where(eq(orders.id, id))
    .for('update', { of: orders, noWait: true });
}

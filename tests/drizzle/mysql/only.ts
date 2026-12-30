/** What only MySQL has. */
import { desc, eq, sql } from 'drizzle-orm';
import { db } from './db.ts';
import { customers, orders, orderTags, reviews } from './schema.ts';

export async function insertOrUpdate(newName: string) {
  await db.insert(customers).values({ name: newName, email: 'b' }).onDuplicateKeyUpdate({ set: { name: newName } });
}

export async function insertOrUpdateWithValues() {
  await db
    .insert(reviews)
    .values({ orderId: 1, stars: 5 })
    .onDuplicateKeyUpdate({ set: { stars: sql`values(${reviews.stars})` } });
}

export async function insertIgnore() {
  await db.insert(orderTags).ignore().values({ orderId: 1, tagId: 2 });
}

export async function insertReturningId() {
  return db.insert(orders).values({ buyerId: 1 }).$returningId();
}

export async function updateSome() {
  await db.update(orders).set({ note: 'x' }).orderBy(desc(orders.id)).limit(5);
}

export async function removeSome() {
  await db.delete(orders).where(eq(orders.status, 'cancelled')).orderBy(orders.id).limit(5);
}

export async function lockedShared() {
  return db.select({ id: orders.id }).from(orders).for('share', { noWait: true });
}

export async function indexHint() {
  return db.select({ id: orders.id }).from(orders, { useIndex: 'orders_buyer' });
}

export async function prepared() {
  const query = db.select({ id: orders.id }).from(orders).where(eq(orders.id, sql.placeholder('id'))).prepare();
  return query.execute({ id: 1 });
}

export async function locked(id: number) {
  return db.select({ id: orders.id }).from(orders).where(eq(orders.id, id)).for('update');
}

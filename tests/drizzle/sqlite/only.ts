/** What only SQLite has, or writes in its own way. */
import { and, desc, eq, sql } from 'drizzle-orm';
import { db } from './db.ts';
import { customers, orders, orderTags, reviews } from './schema.ts';

export async function insertReturning() {
  return db.insert(customers).values({ name: 'a', email: 'b' }).returning().get();
}

export async function insertOrNothing() {
  await db.insert(orderTags).values({ orderId: 1, tagId: 2 }).onConflictDoNothing();
}

export async function insertOrNothingFor() {
  await db.insert(customers).values({ name: 'a', email: 'b' }).onConflictDoNothing({ target: customers.email }).run();
}

export async function insertOrUpdate(newName: string) {
  await db
    .insert(customers)
    .values({ name: newName, email: 'b' })
    .onConflictDoUpdate({ target: customers.email, set: { name: newName, active: sql`excluded.active` } });
}

export async function updateSome() {
  await db.update(orders).set({ note: 'x' }).where(eq(orders.id, 1)).orderBy(desc(orders.id)).limit(5).returning({ id: orders.id });
}

export async function updateFrom() {
  await db
    .update(orders)
    .set({ note: customers.name })
    .from(customers)
    .where(and(eq(orders.buyerId, customers.id), eq(customers.active, false)));
}

export async function removeSome(id: number) {
  return db.delete(reviews).where(eq(reviews.id, id)).returning().all();
}

export async function first(id: number) {
  return db.select({ id: orders.id }).from(orders).where(eq(orders.id, id)).get();
}

export async function rows() {
  return db.all(sql`select ${orders.id} from ${orders}`);
}

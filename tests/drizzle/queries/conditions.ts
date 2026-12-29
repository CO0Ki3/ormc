/** Parts of queries that several of them share. */
import { eq, isNull, like } from 'drizzle-orm';
import { customers, orders } from '#schema';

export type Status = (typeof orders.$inferSelect)['status'];

export const notDeleted = isNull(orders.deletedAt);

export function nameContains(name?: string | null) {
  if (!name) {
    return undefined;
  }
  return like(customers.name, `%${name}%`);
}

export const hasStatus = (status?: Status) => (status ? eq(orders.status, status) : undefined);

import { and, desc, eq } from "drizzle-orm";
import { db } from "./db";
import { customers, orders } from "./schema";

export function find(email?: string, limit = 20) {
  return db
    .select({ id: orders.id, status: orders.status })
    .from(orders)
    .innerJoin(customers, eq(orders.customerId, customers.id))
    .where(and(eq(orders.status, "paid"), email ? eq(customers.email, email) : undefined))
    .orderBy(desc(orders.id))
    .limit(limit);
}

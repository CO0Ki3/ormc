import { eq, isNull, relations, sql } from 'drizzle-orm';
import { index, integer, numeric, primaryKey, sqliteTable, sqliteView, text, type AnySQLiteColumn } from 'drizzle-orm/sqlite-core';

export const customers = sqliteTable('customers', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  name: text('full_name').notNull(),
  email: text('email').notNull().unique(),
  active: integer('active', { mode: 'boolean' }).notNull().default(true),
  referredById: integer('referred_by_id').references((): AnySQLiteColumn => customers.id),
  createdAt: integer('created_at', { mode: 'timestamp' }).notNull().default(sql`(unixepoch())`),
});

export const orders = sqliteTable('orders', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  buyerId: integer('buyer_id').notNull().references(() => customers.id),
  status: text('status', { enum: ['placed', 'paid', 'shipped', 'cancelled'] }).notNull().default('placed'),
  total: numeric('total').notNull().default('0'),
  note: text('note'),
  placedAt: integer('placed_at', { mode: 'timestamp' }).notNull().default(sql`(unixepoch())`),
  deletedAt: integer('deleted_at', { mode: 'timestamp' }),
}, (table) => [index('orders_buyer').on(table.buyerId)]);

export const orderLines = sqliteTable('order_lines', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  orderId: integer('order_id').notNull().references(() => orders.id, { onDelete: 'cascade' }),
  sku: text('sku').notNull(),
  quantity: integer('quantity').notNull(),
  unitPrice: integer('unit_price').notNull(),
});

// Its columns have the names of the keys.
export const tags = sqliteTable('tags', {
  id: integer().primaryKey(),
  label: text().notNull(),
  sortKey: integer().notNull().default(0),
});

export const orderTags = sqliteTable('order_tags', {
  orderId: integer('order_id').notNull().references(() => orders.id),
  tagId: integer('tag_id').notNull().references(() => tags.id),
}, (table) => [primaryKey({ columns: [table.orderId, table.tagId] })]);

export const reviews = sqliteTable('reviews', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  orderId: integer('order_id').notNull().references(() => orders.id),
  stars: integer('stars').notNull(),
  hidden: integer('hidden', { mode: 'boolean' }).notNull().default(false),
  slug: text('slug').notNull().$defaultFn(() => 'new'),
  updatedAt: integer('updated_at', { mode: 'timestamp' }).notNull().default(sql`(unixepoch())`).$onUpdate(() => new Date(0)),
});

export const oldOrders = sqliteTable('old_orders', {
  id: integer('id').primaryKey({ autoIncrement: true }),
  status: text('status').notNull(),
});

export const liveOrders = sqliteView('live_orders').as((query) => query.select().from(orders).where(isNull(orders.deletedAt)));

export const buyers = sqliteView('buyers').as((query) =>
  query
    .select({ id: customers.id, title: customers.name, spent: sql<number>`sum(${orders.total})`.as('spent') })
    .from(customers)
    .innerJoin(orders, eq(orders.buyerId, customers.id))
    .groupBy(customers.id, customers.name),
);

export const customersRelations = relations(customers, ({ one, many }) => ({
  orders: many(orders),
  referredBy: one(customers, { fields: [customers.referredById], references: [customers.id] }),
}));

export const ordersRelations = relations(orders, ({ one, many }) => ({
  buyer: one(customers, { fields: [orders.buyerId], references: [customers.id] }),
  lines: many(orderLines),
  tags: many(orderTags),
  reviews: many(reviews),
}));

export const orderLinesRelations = relations(orderLines, ({ one }) => ({
  order: one(orders, { fields: [orderLines.orderId], references: [orders.id] }),
}));

export const orderTagsRelations = relations(orderTags, ({ one }) => ({
  order: one(orders, { fields: [orderTags.orderId], references: [orders.id] }),
  tag: one(tags, { fields: [orderTags.tagId], references: [tags.id] }),
}));

export const reviewsRelations = relations(reviews, ({ one }) => ({
  order: one(orders, { fields: [reviews.orderId], references: [orders.id] }),
}));

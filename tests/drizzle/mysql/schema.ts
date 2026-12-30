import { eq, isNull, relations, sql } from 'drizzle-orm';
import {
  boolean, datetime, decimal, index, int, mysqlEnum, mysqlSchema, mysqlTable, mysqlView, primaryKey, serial, text, timestamp,
  varchar, type AnyMySqlColumn,
} from 'drizzle-orm/mysql-core';

export const customers = mysqlTable('customers', {
  id: serial('id').primaryKey(),
  name: varchar('full_name', { length: 100 }).notNull(),
  email: varchar('email', { length: 200 }).notNull().unique(),
  active: boolean('active').notNull().default(true),
  referredById: int('referred_by_id').references((): AnyMySqlColumn => customers.id),
  createdAt: timestamp('created_at').notNull().defaultNow(),
});

export const orders = mysqlTable('orders', {
  id: serial('id').primaryKey(),
  buyerId: int('buyer_id').notNull().references(() => customers.id),
  status: mysqlEnum('status', ['placed', 'paid', 'shipped', 'cancelled']).notNull().default('placed'),
  total: decimal('total', { precision: 10, scale: 2 }).notNull().default('0'),
  note: text('note'),
  placedAt: timestamp('placed_at').notNull().defaultNow(),
  deletedAt: datetime('deleted_at'),
}, (table) => [index('orders_buyer').on(table.buyerId)]);

export const orderLines = mysqlTable('order_lines', {
  id: serial('id').primaryKey(),
  orderId: int('order_id').notNull().references(() => orders.id, { onDelete: 'cascade' }),
  sku: varchar('sku', { length: 40 }).notNull(),
  quantity: int('quantity').notNull(),
  unitPrice: int('unit_price').notNull(),
});

// Its columns have the names of the keys.
export const tags = mysqlTable('tags', {
  id: serial().primaryKey(),
  label: text().notNull(),
  sortKey: int().notNull().default(0),
});

export const orderTags = mysqlTable('order_tags', {
  orderId: int('order_id').notNull().references(() => orders.id),
  tagId: int('tag_id').notNull().references(() => tags.id),
}, (table) => [primaryKey({ columns: [table.orderId, table.tagId] })]);

export const reviews = mysqlTable('reviews', {
  id: serial('id').primaryKey(),
  orderId: int('order_id').notNull().references(() => orders.id),
  stars: int('stars').notNull(),
  hidden: boolean('hidden').notNull().default(false),
  slug: text('slug').notNull().$defaultFn(() => 'new'),
  updatedAt: timestamp('updated_at').notNull().defaultNow().$onUpdate(() => new Date(0)),
});

export const archive = mysqlSchema('archive');

export const oldOrders = archive.table('orders', {
  id: serial('id').primaryKey(),
  status: text('status').notNull(),
});

export const liveOrders = mysqlView('live_orders').as((query) => query.select().from(orders).where(isNull(orders.deletedAt)));

export const buyers = mysqlView('buyers').as((query) =>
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

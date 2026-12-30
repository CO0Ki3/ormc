import { eq, isNull, relations, sql } from 'drizzle-orm';
import {
  boolean, index, integer, numeric, pgEnum, pgSchema, pgTable, pgView, primaryKey, serial, text, timestamp, varchar,
  type AnyPgColumn,
} from 'drizzle-orm/pg-core';

export const orderStatus = pgEnum('order_status', ['placed', 'paid', 'shipped', 'cancelled']);

export const customers = pgTable('customers', {
  id: serial('id').primaryKey(),
  name: varchar('full_name', { length: 100 }).notNull(),
  email: text('email').notNull().unique(),
  active: boolean('active').notNull().default(true),
  referredById: integer('referred_by_id').references((): AnyPgColumn => customers.id),
  createdAt: timestamp('created_at').notNull().defaultNow(),
});

export const orders = pgTable('orders', {
  id: serial('id').primaryKey(),
  buyerId: integer('buyer_id').notNull().references(() => customers.id),
  status: orderStatus('status').notNull().default('placed'),
  total: numeric('total', { precision: 10, scale: 2 }).notNull().default('0'),
  note: text('note'),
  placedAt: timestamp('placed_at').notNull().defaultNow(),
  deletedAt: timestamp('deleted_at'),
}, (table) => [index('orders_buyer').on(table.buyerId)]);

export const orderLines = pgTable('order_lines', {
  id: serial('id').primaryKey(),
  orderId: integer('order_id').notNull().references(() => orders.id, { onDelete: 'cascade' }),
  sku: varchar('sku', { length: 40 }).notNull(),
  quantity: integer('quantity').notNull(),
  unitPrice: integer('unit_price').notNull(),
});

// Its columns have the names of the keys.
export const tags = pgTable('tags', {
  id: serial().primaryKey(),
  label: text().notNull(),
  sortKey: integer().notNull().default(0),
});

export const orderTags = pgTable('order_tags', {
  orderId: integer('order_id').notNull().references(() => orders.id),
  tagId: integer('tag_id').notNull().references(() => tags.id),
}, (table) => [primaryKey({ columns: [table.orderId, table.tagId] })]);

export const reviews = pgTable('reviews', {
  id: serial('id').primaryKey(),
  orderId: integer('order_id').notNull().references(() => orders.id),
  stars: integer('stars').notNull(),
  hidden: boolean('hidden').notNull().default(false),
  slug: text('slug').notNull().$defaultFn(() => 'new'),
  updatedAt: timestamp('updated_at').notNull().defaultNow().$onUpdate(() => new Date(0)),
});

export const archive = pgSchema('archive');

export const oldOrders = archive.table('orders', {
  id: serial('id').primaryKey(),
  status: text('status').notNull(),
});

export const liveOrders = pgView('live_orders').as((query) => query.select().from(orders).where(isNull(orders.deletedAt)));

export const buyers = pgView('buyers').as((query) =>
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

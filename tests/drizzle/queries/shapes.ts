/** Queries that are always the same. */
import {
  aliasedTable, and, asc, avg, between, count, countDistinct, desc, eq, exists, getTableColumns, gt, gte, inArray,
  isNotNull, isNull, like, lt, lte, max, min, ne, not, notBetween, notExists, notInArray, notLike, or, sql, sum,
} from 'drizzle-orm';
import { db, snakeDb } from '#db';
import { buyers, customers, liveOrders, oldOrders, orderLines, orders, orderTags, reviews, tags } from '#schema';

export async function all() {
  return db.select().from(orders);
}

export async function byId(id: number) {
  const [order] = await db.select().from(orders).where(eq(orders.id, id)).limit(1);
  return order ?? null;
}

export async function columns() {
  return db.select({ id: customers.id, title: customers.name }).from(customers);
}

export async function columnsWithoutOne() {
  const { email, ...rest } = getTableColumns(customers);
  return db.select(rest).from(customers);
}

export async function namesFromKeys() {
  return db.select().from(tags).orderBy(tags.sortKey);
}

export async function namesInSnakeCase() {
  return snakeDb.select().from(tags).orderBy(tags.sortKey);
}

export async function otherSchema() {
  return db.select().from(oldOrders).where(eq(oldOrders.status, 'paid'));
}

export async function view() {
  return db.select().from(liveOrders).where(eq(liveOrders.status, 'paid'));
}

export async function viewWithNames() {
  return db.select().from(buyers).where(gt(buyers.spent, 5)).orderBy(buyers.title);
}

export async function viewJoined() {
  return db
    .select({ id: liveOrders.id, buyer: buyers.title, spent: buyers.spent })
    .from(liveOrders)
    .innerJoin(buyers, eq(buyers.id, liveOrders.buyerId));
}

export async function innerJoin() {
  return db
    .select({ id: orders.id, buyer: customers.name })
    .from(orders)
    .innerJoin(customers, eq(orders.buyerId, customers.id))
    .where(eq(customers.active, true));
}

export async function leftJoinAllColumns() {
  return db.select().from(orders).leftJoin(customers, eq(orders.buyerId, customers.id));
}

export async function rightJoin() {
  return db.select({ id: orders.id }).from(orders).rightJoin(customers, eq(orders.buyerId, customers.id));
}

export async function joinWithTwoConditions() {
  return db
    .select({ order: orders, line: { sku: orderLines.sku, quantity: orderLines.quantity } })
    .from(orders)
    .leftJoin(orderLines, and(eq(orderLines.orderId, orders.id), gt(orderLines.quantity, 1)));
}

export async function manyToMany() {
  return db
    .select({ id: orders.id, label: tags.label })
    .from(orders)
    .innerJoin(orderTags, eq(orderTags.orderId, orders.id))
    .innerJoin(tags, eq(orderTags.tagId, tags.id))
    .where(eq(tags.label, 'gift'));
}

export async function selfJoin() {
  const referrer = aliasedTable(customers, 'referrer');
  return db
    .select({ name: customers.name, referrer: referrer.name })
    .from(customers)
    .leftJoin(referrer, eq(customers.referredById, referrer.id));
}

export async function comparisons() {
  return db
    .select({ id: orderLines.id })
    .from(orderLines)
    .where(
      and(
        ne(orderLines.sku, 'x'),
        gt(orderLines.quantity, 1),
        gte(orderLines.quantity, 2),
        lt(orderLines.unitPrice, 9),
        lte(orderLines.unitPrice, 8),
      ),
    );
}

export async function andInOr() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(or(and(eq(orders.status, 'paid'), isNull(orders.deletedAt)), eq(orders.id, 1)));
}

export async function orInAnd() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(and(or(eq(orders.status, 'paid'), eq(orders.status, 'shipped')), isNotNull(orders.note)));
}

export async function oneConditionInAndOr() {
  return db.select({ id: orders.id }).from(orders).where(and(or(eq(orders.id, 1)), undefined));
}

export async function negations() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(and(not(eq(orders.id, 1)), not(and(eq(orders.id, 2), isNull(orders.note))!), not(isNull(orders.note))));
}

export async function emptyAnd() {
  return db.select({ id: orders.id }).from(orders).where(and());
}

export async function lists() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(and(inArray(orders.status, ['paid', 'shipped']), notInArray(orders.id, [1, 2])));
}

export async function ranges() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(and(between(orders.id, 1, 9), notBetween(orders.id, 3, 4)));
}

export async function texts() {
  return db
    .select({ id: customers.id })
    .from(customers)
    .where(and(like(customers.name, '%a%'), notLike(customers.email, '%b')));
}

export async function twoColumns() {
  return db.select({ id: orderLines.id }).from(orderLines).where(eq(orderLines.quantity, orderLines.unitPrice));
}

export async function dates() {
  return db.select({ id: orders.id }).from(orders).where(gte(orders.placedAt, new Date(0)));
}

export async function sorted() {
  return db.select({ id: orders.id }).from(orders).orderBy(desc(orders.placedAt), asc(orders.id), orders.status);
}

export async function page() {
  return db.select({ id: orders.id }).from(orders).orderBy(desc(orders.id)).limit(20).offset(40);
}

export async function firstPage() {
  return db.select({ id: orders.id }).from(orders).limit(20).offset(0);
}

export async function distinct() {
  return db.selectDistinct({ sku: orderLines.sku }).from(orderLines);
}

export async function aggregates() {
  return db
    .select({
      rows: count(),
      notes: count(orders.note),
      buyers: countDistinct(orders.buyerId),
      sum: sum(orders.total),
      average: avg(orders.total),
      first: min(orders.placedAt),
      last: max(orders.placedAt),
    })
    .from(orders);
}

export async function grouped() {
  return db
    .select({ buyerId: orders.buyerId, orders: count() })
    .from(orders)
    .groupBy(orders.buyerId)
    .having(({ orders }) => gt(orders, 2))
    .orderBy(desc(count()));
}

export async function groupedByTwo() {
  const total = sql<number>`sum(${orderLines.quantity} * ${orderLines.unitPrice})`.mapWith(Number);
  return db
    .select({ sku: orderLines.sku, orderId: orderLines.orderId, total })
    .from(orderLines)
    .groupBy(orderLines.sku, orderLines.orderId)
    .having(sql`${total} > ${100}`)
    .orderBy(sql`${total} desc`);
}

export async function countedRows() {
  return db.$count(orders, eq(orders.status, 'paid'));
}

export async function countInColumns() {
  return db
    .select({ id: customers.id, orders: db.$count(orders, eq(orders.buyerId, customers.id)) })
    .from(customers);
}

export async function sqlInColumns() {
  return db
    .select({
      name: sql<string>`upper(${customers.name})`,
      kind: sql<string>`case when ${customers.active} then ${'a'} else 'b' end`.as('kind'),
    })
    .from(customers)
    .orderBy(sql`kind`);
}

export async function sqlInWhere(email: string) {
  return db
    .select({ id: customers.id })
    .from(customers)
    .where(and(sql`lower(${customers.email}) = ${email.toLowerCase()}`, eq(customers.active, true)));
}

export async function sqlWithOr() {
  return db
    .select({ id: customers.id })
    .from(customers)
    .where(and(eq(customers.active, true), sql`${customers.id} = 1 or ${customers.id} = 2`));
}

export async function sqlParts() {
  const column = sql.identifier('full_name');
  const list = sql.join([sql`${1}`, sql`${2}`], sql`, `);
  return db.select({ id: customers.id }).from(customers).where(sql`${column} <> ${sql.raw("'x'")} and id in (${list})`);
}

export async function existing() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(
      and(
        exists(db.select({ one: sql`1` }).from(orderLines).where(eq(orderLines.orderId, orders.id))),
        notExists(db.select().from(orderTags).where(eq(orderTags.orderId, orders.id))),
      ),
    );
}

export async function inSubquery() {
  const active = db.select({ id: customers.id }).from(customers).where(eq(customers.active, true));
  return db.select({ id: orders.id }).from(orders).where(inArray(orders.buyerId, active));
}

export async function compareWithSubquery() {
  const dearest = db.select({ value: max(orders.total) }).from(orders);
  return db.select({ id: orders.id }).from(orders).where(eq(orders.total, sql`(${dearest})`));
}

export async function fromSubquery() {
  const spent = db
    .select({ buyerId: orders.buyerId, total: sum(orders.total).as('total') })
    .from(orders)
    .groupBy(orders.buyerId)
    .as('spent');
  return db
    .select({ name: customers.name, total: spent.total })
    .from(customers)
    .innerJoin(spent, eq(spent.buyerId, customers.id))
    .where(isNotNull(spent.total));
}

export async function withQuery() {
  const paid = db.$with('paid').as(db.select().from(orders).where(eq(orders.status, 'paid')));
  return db.with(paid).select({ id: paid.id, buyerId: paid.buyerId }).from(paid).where(gt(paid.id, 5));
}

export async function unions() {
  return db
    .select({ id: orders.id })
    .from(orders)
    .where(eq(orders.id, 1))
    .union(db.select({ id: customers.id }).from(customers))
    .orderBy(asc(sql`id`))
    .limit(5);
}

export async function unionAll() {
  return db.select({ id: orders.id }).from(orders).unionAll(db.select({ id: tags.id }).from(tags));
}

export async function insertOne() {
  await db.insert(customers).values({ name: 'a', email: 'b' });
}

export async function insertMany() {
  await db.insert(orderLines).values([
    { orderId: 1, sku: 'a', quantity: 1, unitPrice: 2 },
    { orderId: 1, sku: 'b', quantity: 3, unitPrice: 4 },
  ]);
}

export async function insertGenerated() {
  await db.insert(reviews).values({ orderId: 1, stars: 5 });
}

export async function insertSelect() {
  await db.insert(orderTags).select(db.select({ orderId: orders.id, tagId: sql`1`.as('tag_id') }).from(orders));
}

export async function update(id: number) {
  await db.update(orders).set({ status: 'shipped', note: null }).where(eq(orders.id, id));
}

export async function updateGenerated(id: number) {
  await db.update(reviews).set({ hidden: true }).where(eq(reviews.id, id));
}

export async function updateWithSql(id: number) {
  await db
    .update(orderLines)
    .set({ quantity: sql`${orderLines.quantity} + 1`, unitPrice: 3 })
    .where(eq(orderLines.id, id));
}

export async function updateAll() {
  await db.update(customers).set({ active: false });
}

export async function remove(id: number) {
  await db.delete(orderLines).where(and(eq(orderLines.orderId, id), eq(orderLines.sku, 'a')));
}

export async function removeAll() {
  await db.delete(orderTags);
}

export async function transaction(id: number) {
  await db.transaction(async (tx) => {
    await tx.delete(orderLines).where(eq(orderLines.orderId, id));
    await tx.delete(orders).where(eq(orders.id, id));
  });
}

export async function plainSql(id: number) {
  await db.execute(sql`select ${orders.id}, count(*) from ${orders} where ${orders.id} = ${id} group by 1`);
}

export async function relationsAll() {
  return db.query.customers.findMany();
}

export async function relationsFirst(id: number) {
  return db.query.customers.findFirst({ where: eq(customers.id, id) });
}

export async function relationsColumns() {
  return db.query.customers.findMany({
    columns: { id: true, name: true },
    where: (table, { eq }) => eq(table.active, true),
    orderBy: (table, { desc }) => [desc(table.createdAt)],
    limit: 10,
    offset: 5,
  });
}

export async function relationsWithoutColumns() {
  return db.query.customers.findMany({
    columns: { email: false, createdAt: false },
    extras: { shout: sql<string>`upper(${customers.name})`.as('shout') },
  });
}

export async function relationsOne() {
  return db.query.orders.findMany({ columns: { id: true }, with: { buyer: { columns: { name: true } } } });
}

export async function relationsMany(id: number) {
  return db.query.orders.findFirst({
    where: eq(orders.id, id),
    columns: { id: true, status: true },
    with: {
      lines: { columns: { sku: true }, where: gt(orderLines.quantity, 1), orderBy: asc(orderLines.id), limit: 3 },
    },
  });
}

export async function relationsNested() {
  return db.query.customers.findMany({
    columns: { id: true },
    with: { orders: { columns: { id: true }, with: { tags: { columns: {}, with: { tag: true } } } } },
  });
}

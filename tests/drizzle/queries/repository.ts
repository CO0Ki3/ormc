/** Queries in a class, as in applications with dependency injection. */
import { and, desc, eq, type SQL } from 'drizzle-orm';
import type { Db } from '#db';
import { customers, orders } from '#schema';
import type { Status } from './conditions.ts';

interface Filter {
  name?: string | null;
  status?: Status;
}

abstract class Repository {
  protected readonly db: Db;

  constructor(db: Db) {
    this.db = db;
  }

  protected newest(where?: SQL) {
    return this.db.select({ id: orders.id }).from(orders).where(where).orderBy(desc(orders.id));
  }
}

export class OrderRepository extends Repository {
  async search(filter: Filter) {
    const { name, status } = filter;
    return this.db
      .select({ id: orders.id })
      .from(orders)
      .leftJoin(customers, eq(customers.id, orders.buyerId))
      .where(and(this.hasName(name), status ? eq(orders.status, status) : undefined));
  }

  async newestOf(status?: Status) {
    return this.newest(status && eq(orders.status, status));
  }

  findOne = async (id: number) => {
    const rows = await this.newest(eq(orders.id, id)).limit(1);
    return rows[0];
  };

  private hasName(name?: string | null) {
    return name ? eq(customers.name, name) : undefined;
  }
}

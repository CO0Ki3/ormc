# drizzle

## The code

`schema.ts`

```ts
import { integer, pgTable, serial, text } from "drizzle-orm/pg-core";

export const customers = pgTable("customers", {
  id: serial("id").primaryKey(),
  email: text("email").notNull(),
});

export const orders = pgTable("orders", {
  id: serial("id").primaryKey(),
  customerId: integer("customer_id").references(() => customers.id),
  status: text("status").notNull(),
});
```

`search.ts`

```ts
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
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file schema = "examples/drizzle/schema.ts"
file search = "examples/drizzle/search.ts"

@schema:1 prog.file {
  import `drizzle-orm/pg-core#integer`
  import `drizzle-orm/pg-core#pgTable`
  import `drizzle-orm/pg-core#serial`
  import `drizzle-orm/pg-core#text`
  @3 field customers = pgTable("customers", new Object(id = @4 serial("id").primaryKey(), email = @5 text("email").notNull())) {
    static
  }
  @8 field orders = pgTable("orders", new Object(id = @9 serial("id").primaryKey(), customerId = @10 integer("customer_id").references(fn() { return customers.id }), status = @11 text("status").notNull())) {
    static
  }
}

@search:1 prog.file {
  import `drizzle-orm#and`
  import `drizzle-orm#desc`
  import `drizzle-orm#eq`
  import `./db#db`
  import `./schema#customers`
  import `./schema#orders`
  @5 fn find(email: string? = undefined, limit = 20) {
    @6 return db
      @7 .select(new Object(id = orders.id, status = orders.status))
      @8 .from(orders)
      @9 .innerJoin(customers, eq(orders.customerId, customers.id))
      @10 .where(`and`(eq(orders.status, "paid"), if email then eq(customers.email, email) else undefined))
      @11 .orderBy(desc(orders.id))
      @12 .limit(limit)
  }
}
```

## `find`, line 7

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Query {
  verb: Select
  clauses: [
    Clause {
      guard: always
      kind: Select(
        Fields { all: [("id", Sql(orders.id)), ("status", Sql(orders.status))] }
      )
    }
    Clause { guard: always, kind: From(Table(orders)) }
    Clause {
      guard: always
      kind: Join {
        kind: "inner"
        source: Table(customers)
        on: Seq([orders.customer_id, Raw(" = "), customers.id])
      }
    }
    Clause {
      guard: always
      kind: Where(
        And(
          [
            Seq([orders.status, Raw(" = "), Param("paid")])
            Choice(
              [
                (email, Seq([customers.email, Raw(" = "), Param(email)]))
                (always, Nothing)
              ]
            )
          ]
        )
      )
    }
    Clause { guard: always, kind: OrderBy([Seq([orders.id, Raw(" desc")])]) }
    Clause { guard: always, kind: Limit(Param(limit)) }
  ]
  database: PostgreSql
}
```

### 3. SQL tree of one case

One answer for every condition, here `email`, leaves one tree. Entities have become tables.

```
Query {
  verb: Select
  clauses: [
    Clause {
      guard: always
      kind: Select(
        Fields { all: [("id", Sql(orders.id)), ("status", Sql(orders.status))] }
      )
    }
    Clause { guard: always, kind: From(Table(orders)) }
    Clause {
      guard: always
      kind: Join {
        kind: "inner"
        source: Table(customers)
        on: Seq([orders.customer_id, Raw(" = "), customers.id])
      }
    }
    Clause {
      guard: always
      kind: Where(
        And(
          [
            Seq([orders.status, Raw(" = "), Param("paid")])
            Seq([customers.email, Raw(" = "), Param(email)])
          ]
        )
      )
    }
    Clause { guard: always, kind: OrderBy([Seq([orders.id, Raw(" desc")])]) }
    Clause { guard: always, kind: Limit(Param(limit)) }
  ]
  database: PostgreSql
}
```

### 4. SQL

PostgreSQL:

```sql
-- if !email
select "orders"."id", "orders"."status" from "orders" inner join "customers" on "orders"."customer_id" = "customers"."id" where "orders"."status" = $1 order by "orders"."id" desc limit $2;
-- if email
select "orders"."id", "orders"."status" from "orders" inner join "customers" on "orders"."customer_id" = "customers"."id" where ("orders"."status" = $1 and "customers"."email" = $2) order by "orders"."id" desc limit $3;
```

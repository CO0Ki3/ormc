# ormc

Reads ORM code and prints the SQL it sends, without running it.

Most ORMs leave no SQL in the source. It shows up in a log once the code runs,
so a review or a CI job without a database never sees it. ormc is a compiler
from ORM code to SQL: it needs the source files, and no build, database or test.

From this method:

```java
List<Order> find(String email, OrderStatus status) {
    BooleanBuilder where = new BooleanBuilder();
    if (email != null) {
        where.and(order.customer.email.eq(email));
    }
    if (status != null) {
        where.and(order.status.eq(status));
    }
    return query.selectFrom(order).where(where).orderBy(order.placedAt.desc()).fetch();
}
```

it makes every statement that the method can send, each with its condition:

```
examples/querydsl/Search.java:20 Search.find
  if email != null && status != null
  select o1_0.id,... from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email=? and o1_0.status=? order by o1_0.placed_at desc
  if email == null && status != null
  select o1_0.id,... from orders o1_0 where o1_0.status=? order by o1_0.placed_at desc
  if email != null && status == null
  select o1_0.id,... from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email=? order by o1_0.placed_at desc
  if email == null && status == null
  select o1_0.id,... from orders o1_0 order by o1_0.placed_at desc
```

With more than four forms it prints one statement, and each part that is not always there has
the number of its condition:

```
ItemSearch.java:31 ItemSearch.find
  select i1_0.id,... from items i1_0 where i1_0.shop_id=? and [1: i1_0.name like ? escape '!'] and [2: i1_0.price>=?] and [3: i1_0.price<=?] order by i1_0.id
    [1] if name != null
    [2] if min != null
    [3] if max != null
```

It also finds what an ORM sends when nobody asked for a query, such as the statement for each row
of a loop (N+1):

```
OrderService.java:31 OrderService.names
  for each distinct orders.buyer_id that is not null and not loaded yet
  select c1_0.id,... from customers c1_0 where c1_0.id=?
```

## Quick start

There is no release yet. To build ormc you need [Rust](https://rustup.rs) and a C compiler.

```
git clone https://github.com/CO0Ki3/ormc.git
cd ormc
cargo build --release
target/release/ormc examples/querydsl
```

That prints the statements above. For your own code, give it the folder with the source files.
The entities have to be in there as well.

```
ormc src/main                           # for MySQL
ormc --database postgresql src/main     # for PostgreSQL
ormc --order src/main                   # what each method sends, in order
ormc steps src/main                     # every step from the code to the SQL
ormc --format json src/main             # for other programs, or `sql` for a file with statements
```

[docs/formats.md](docs/formats.md) has the fields of the JSON and what is in the file.

## Status

ormc is early: it works on real projects, but it does not understand everything yet.

| Language | ORM | Writes what this version sends | |
| --- | --- | --- | --- |
| Java, Kotlin | Hibernate, with Spring Data, QueryDSL, JPQL, criteria and native SQL | 6.6 | works |
| Java, Kotlin | jOOQ, also with tables from migrations | 3.19 | works |
| Kotlin | Exposed, both with queries and with objects (the DAO) | 0.41 to 1.6 | works |
| Python | SQLAlchemy, also with SQLModel and Flask-SQLAlchemy | 2.0 | works |
| Go | GORM | 1.31 | works |
| TypeScript, JavaScript | Drizzle | 0.45 | works |

All of them are for MySQL and PostgreSQL, and Drizzle for SQLite too.

## How far to trust it

ormc is compared with what the real ORMs send, and was run on public repositories:

| | Hibernate 6.6 | SQLAlchemy 2.0 | GORM 1.31 | Drizzle 0.45 | jOOQ 3.19 | Exposed 1.6 |
| --- | --- | --- | --- | --- | --- | --- |
| Recorded from the real ORM, and predicted | 1,760 of 1,764 queries, 1,382 of 1,489 calls such as `save` | 445 of 459 | 326 of 333 | 135 of 135 | 497 of 505 | 566 of 574 |
| Queries in public repositories | 26,000 in 522 | 74,500 in 288 | 85,800 in 248 | 309,000 in 293 | 55,400 in 252 | 39,400 in 368 |
| Understood in full | 86% | 90% | 89% | 91% | 78% | 89% |
| Random ones that were right | 135 of 148 queries, 52 of 65 calls | 39 of 44 | 41 of 46 | 49 of 50 | 115 of 120 | 272 of 280 |

The recorded numbers are for MySQL. What was not predicted there is reported as not understood.
The mistakes in the random ones are fixed, but there will be others. Of the queries in Python, 40%
are in one repository. Without it, 85% are understood. With jOOQ it is 38% in one, and 76%
without it. With Exposed it is 19% in one, and 87% without it. More than half of the repositories
with jOOQ do not have the classes that it generates, and 33 of 267 have no other file with the
tables.

- **What ormc does not understand, it says**: the statement has a part like
  `/* unknown: ... */`, with the reason below it.
- **Some statements are missing without a word**, above all what Hibernate loads for a
  library that reads objects, and what listeners, callbacks and triggers do.
- **Expect less from your own code.** ormc was improved with these repositories.

[docs/coverage.md](docs/coverage.md) has the details for each ORM: what ormc reports, what it
assumes, everything it leaves out, and how it was checked. Please open an issue for a statement
that differs from what your application sends.

## How it works

```
source ─ frontend ─▶ program IR ─ ORM interpreter ─▶ query IR ─ renderer ─▶ SQL
         (language)               (ORM)                         (database)
```

[examples](examples) shows every step for a few small programs. Two rules hold throughout:

- What ormc does not understand becomes a visible hole with a reason. It is
  never dropped, since a query without its filter is a different query.
- A condition that is only sometimes there keeps the reason it depends on.

### Design

Most of the design comes from compilers. Languages, ORMs and databases are kept apart, so that a
new one of them does not change the others.

| Idea | In ormc |
| --- | --- |
| [Frontends and one IR](docs/decisions.md#two-small-irs-of-our-own) | Every language becomes the same program IR. A new language is a new frontend. |
| [Symbolic execution](docs/decisions.md#what-only-running-can-tell) | `src/eval.rs` follows both sides of every branch, with symbols instead of values. The conditions are binary decision diagrams (`src/guard.rs`), so equal ones and contradictions are seen at once. |
| [Strategy](docs/decisions.md#one-interpreter-for-all-orms) | The interpreter knows no ORM. It asks a `Library` what a call means, and each ORM implements that trait. |
| [Passes](docs/decisions.md#passes-inside-of-hibernate) | A query becomes SQL in small steps: entities, then a tree of tables and joins, then text in the dialect of the database. |

[docs/decisions.md](docs/decisions.md) has the measurements behind the design.

### Files between the steps: `.oir`

A compiler such as gcc can stop after a step and write a file, and go on from that file later.
ormc does the same with `.oir`:

```
ormc --emit prog src/main -o shop.oir     # stop once the code is read
ormc --emit sql src/main -o shop.oir      # or once there are statements
ormc shop.oir                             # go on from the file
```

Formats for programs do not know what a query is, and formats for queries describe one that is
finished. ormc needs what lies between: a query whose parts are only there under a condition.

```oir
oir 1
use sql = 1

file Orders = "Shop/OrderQueries.cs"

@Orders:42 sql.statement OrderQueries.Search {
  text "SELECT o.id, o.total FROM orders AS o"
  list " WHERE ", " AND " {
    text "o.email = ?", ?email when email != null
    text "o.status = ?", ?status when status != null
  }
}
```

From this ormc prints one statement, with both conditions below it. Every
[example](examples) has both files for real code, such as
[prog.oir](examples/querydsl/prog.oir) and [sql.oir](examples/querydsl/sql.oir).

- **Every part can have a condition**, and what nobody understood is written down as
  `hole "reason"`.
- **It has dialects, like MLIR**: `prog` for programs and `sql` for statements. Neither has to fit
  into the other.
- **It is open to other tools.** The example is from C#, which ormc cannot read. A tool for
  another language only has to write `prog`, and one for another ORM `sql`.

[docs/oir.md](docs/oir.md) is the reference.

## Roadmap

| | |
| --- | --- |
| Next | [MyBatis-Plus](https://github.com/CO0Ki3/ormc/issues/24) and [MyBatis](https://github.com/CO0Ki3/ormc/issues/25) |

## Related projects

- [p6spy](https://github.com/p6spy/p6spy) and
  [datasource-proxy](https://github.com/jdbc-observations/datasource-proxy) show the SQL of a Java
  application while it runs. That is what was really sent, but only for the code that did run.
- [PredLock](https://arxiv.org/abs/2612.07643) also gets the SQL of Spring and JPA projects from
  the source. It looks for deadlocks with it.
- [sqlc](https://github.com/sqlc-dev/sqlc) goes the other way: you write SQL, and it makes the code.
- [SQLGlot](https://github.com/tobymao/sqlglot) parses and translates SQL, so it can go on with
  what ormc prints.

## License

MIT

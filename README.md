# ormc

Reads ORM code and prints the SQL it sends, without running it.

Most ORMs leave no SQL in the source. It shows up in a log once the code runs,
so a review or a CI job without a database never sees it. ormc is a compiler
from ORM code to SQL: it needs the source files, and no build, database or test.

```
ormc src/main
```

```
src/main/java/shop/Search.java:50 Search.builder
  if email != null && status != null
  select o1_0.id,... from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=? and o1_0.status=?
  if email == null && status != null
  select o1_0.id,... from orders o1_0 where o1_0.status=?
  if email != null && status == null
  select o1_0.id,... from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=?
  if email == null && status == null
  select o1_0.id,... from orders o1_0
```

That is every statement this method can send:

```java
BooleanBuilder where = new BooleanBuilder();
if (email != null) {
    where.and(order.customer.email.eq(email));
}
if (status != null) {
    where.and(order.status.eq(status));
}
return queryFactory.selectFrom(order).where(where).fetch();
```

**Status:** early. It reads QueryDSL (JPA), the repositories and specifications of
Spring Data, and JPQL, SQL and criteria given to an entity manager in Java and Kotlin and writes what
Hibernate 6 sends. In Python it reads SQLAlchemy and writes what version 2.0 sends:
`select()`, `session.query()` and `Model.query` of Flask-SQLAlchemy, with models in any
of the usual styles and SQLModel. In Go it reads GORM and writes what version 1.31 sends.
All of it is for MySQL, or for PostgreSQL with `--database postgresql`. ORMs for
JavaScript are meant to follow. There is no release yet: build it with
`cargo build --release`.

## How far to trust it

Hibernate:

- Only version 6.6.4 is recorded. If a project uses 5 or 7, ormc says at the top of the report
  that aliases, joins and loads can differ.
- [tests/hibernate](tests/hibernate) calls 396 queries with all combinations of
  arguments on a real Hibernate. For MySQL, ormc predicts the same statements for all
  of them, and for PostgreSQL for all but two, which it reports as not understood.
- 163 more queries run on tables with rows, since only then Hibernate loads what a query
  leaves out. ormc predicts 159 of them and what follows, for both databases and with batches
  on or off. It reports the other four as not understood.
- A table of 1,205 queries has 15 kinds of associations in every clause, with JPQL,
  QueryDSL, criteria and names of methods. ormc predicts all of them.
- For `save`, `findById`, `delete` and the others without a query, 47 kinds of entities get
  each of 31 calls, with the object in up to 14 states. Together with some flows these are
  1,489 functions. ormc predicts 1,382 of them, and reports the other 107 as not understood.
  A service with 49 more functions is recorded too. An independent reader wrote 44 of them.
- In 522 public repositories it finds about 26,900 such calls outside of tests, and understands
  93% of them in full. Of the calls in the source that go to a repository of entities, it
  finds about 95%.
- Of 30 such calls drawn at random, that reader found 24 right, before the mistakes were fixed.
  After that, a second reader took 35 others and found 28 right. Those mistakes are fixed as well.
- In the same repositories it finds about 26,000 queries and understands 86% of
  them in full. The rest have a part marked `/* unknown: ... */` in the statement,
  with the reason below it.
- Understood does not have to mean right. Of 120 such queries drawn at random and
  compared with their source, 10 were wrong. Those are fixed, others will be there. A
  separate check of 28 random queries with what they load found 25 right, before the
  mistakes were fixed.

SQLAlchemy:

- [tests/sqlalchemy](tests/sqlalchemy) calls 172 functions of a small shop and 287 single
  queries on a real SQLAlchemy 2.0.59. ormc predicts the same statements for 445 of the
  459 on MySQL and for 442 on PostgreSQL. It reports the others as not understood. For 66
  more functions, which change objects, it also predicts when each statement is sent.
- In 288 public repositories it finds about 47,500 queries and understands 86% of them in
  full, or 80% if every repository counts the same. Three large repositories have 44% of
  the queries. The work was based on these repositories, so expect less from others.
- Of 20 understood queries drawn at random and compared with their source, 3 were wrong:
  two statements and one condition. A separate check of 24 others found 22 right. That
  sample had no `UPDATE`, no joins and no eager loading, and next to it an `UPDATE` was
  missing without a word. These are fixed, except for code that fails before it sends the
  statement, which ormc does not notice. Others will be there.

GORM:

- [tests/gorm](tests/gorm) calls 331 functions with all combinations of arguments on a
  real GORM 1.31.2, also with queries that find nothing and statements that fail. For
  both databases ormc predicts the same statements for 324 of them, and for 8 of these
  also some for rows that the test never finds. It reports the other 7 as not understood.
- In 248 public repositories it finds about 85,600 queries and understands 87% of them in
  full, or 81% if every repository counts the same. Three large repositories have 26% of
  the queries. The work was based on these repositories, so expect less from others.
- Of 20 understood queries drawn at random and compared with their source, 1 was wrong. A
  separate check of 26 others found 22 right: in the 4 others, statements were missing
  without a word, such as an `UPDATE` after a `Create`. These are fixed. Of ten queries
  that the fixes had changed, 3 had a mistake in one of their cases, and these are fixed
  as well. Others will be there.
- A script with regular expressions found about 22,200 functions in these repositories that
  send something. For 2% of them ormc reports nothing.

Please open an issue for a statement that differs from what your application sends.

The order that a `Pageable` or a `Sort` asks for comes from its callers in the given
files, without those in tests. Callers elsewhere are not known. If a build file names
Spring Data REST, which answers requests with the methods of any repository, the order
stays unknown.

For Java and Kotlin it assumes the naming strategy of Spring Boot. A value
that is computed in the database is written without the casts that Hibernate puts
around some parameters.

An association with `FetchType.EAGER` that a query does not fetch is loaded right after
it, and that is the default of `@ManyToOne` and `@OneToOne`. ormc prints these statements
below the query, with a count in words since it depends on the rows:

```
src/main/java/shop/OrderRepository.java:12 OrderRepository.findByStatus
  select o1_0.id,... from orders o1_0 where o1_0.status=?
  then for each distinct orders.buyer_id that is not null and not loaded yet
  select c1_0.id,... from customers c1_0 where c1_0.id=?
```

If a page fetches a list with its rows, Hibernate sends no limit. It takes all rows and cuts
the page in memory, which ormc says in a note.

Some associations are loaded at once although they are `LAZY`: the side of a `@OneToOne`
with `mappedBy`, and any that leads to a final class. The classes of Kotlin are final
unless a plugin opens them, so ormc looks for that in the build files. It reads
`default_batch_fetch_size` from `application.yml` and the like, if they are in the given
folders or in `resources` next to them, and keeps nothing else of these files. It does not
look above the root of the project. If no such file is found, it takes the setting for not
there. Settings that are made in code, `hibernate.max_fetch_depth` and entities
that are enhanced when the project is built are not noticed.

Calls such as `save`, `findById` and `delete` have no query. ormc shows what they send after the
queries, and equal ones only once, with the places of the calls below:

```
Carts.findById
  select c1_0.id,c1_0.owner from cart c1_0 where c1_0.id=?
  called in src/main/java/shop/CartService.java:30, 45

Carts.save
  if cart is not new
  select c1_0.id,... from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
  then for each new one of cart.items
  insert into cart_item (amount,cart_id) values (?,?)
  then if something in cart changed
  update cart set owner=? where id=?
  ...
  if cart is new
  insert into cart (owner) values (?)
  then for each new one of cart.items
  insert into cart_item (amount,cart_id) values (?,?)
  called in src/main/java/shop/CartService.java:37
```

If the code says that the object is new, or that it comes from the same transaction, there is
no such condition. [examples/calls](examples/calls) has one of each. A call that depends on a
condition in the code stands on its own. Calls in tests are left out, unless the tests are all
that ormc was asked for. What gets one object by its id is not sent if the session has that
object already, which the report says once at the top.

If a function changes an object of the session and nobody saves it, the end of the transaction
writes that. ormc does not print these statements yet, but says so in a note:

```
src/main/java/shop/CartService.java:49 CartService.rename
  note: it changes owner of cart, which the session has, and that is written at the end of the transaction
```

For Hibernate, ormc does not report, and gives no hole for:

- an association that is loaded later, when the code reads it,
- in which order one flush writes what several calls have changed,
- new objects in one that is deleted, which are stored for a moment,
- what `@PrePersist` and listeners change, and that nothing is written in a transaction that
  only reads,
- calls of a repository whose entity is a type parameter, as in a base class for services.

For SQLAlchemy it also reports what a session sends when it stores, changes or deletes
an object, and what it loads for a relationship or reads again after a commit. A change
stands where it is written, which is the next query or the commit and can be in a function
that calls the one with the change. It does not follow `merge()`, what a delete does to
other objects, a list that replaces what is stored, `subqueryload()`, and models that are
only read from the database when the code runs. They give a hole.

It does not report, and gives no hole for:

- what a context manager writes at its end if its source is not among the files,
- what a template or a serializer loads when it reads an object,
- what event listeners and triggers do, and the statements of a transaction.

It assumes that a new value differs from the old one, and that an object is not in the
session yet when `get()` asks for it. If neither is so, SQLAlchemy sends less.

For GORM it reads models with their tags and associations, chains that are built step by
step or in scopes, preloads, joins, subqueries, transactions, associations that are
saved with a row, soft delete and raw SQL. A `*gorm.DB` that is used twice keeps the
conditions of the first query, like in GORM.

It assumes that a `*gorm.DB` from outside of the code has no conditions, that a limit
from outside is not negative, and that a function without source does not change a
structure that has values already, unless its name says so. Of a structure from
outside it shows what its associations save, and has a hole for what is below those. It
does not report, and gives no hole for:

- what `AutoMigrate` and the `Migrator` send, and what plugins and callbacks do,
- queries of the code that `gorm.io/gen` makes, and those in tests,
- what is only sent if two goroutines run in another order than they are written.

## How it works

```
source ─ frontend ─▶ program IR ─ ORM interpreter ─▶ query IR ─ renderer ─▶ SQL
         (language)               (ORM)                         (database)
```

[examples](examples) shows every step for a few small programs, and `ormc steps PATH`
does it for your own code.

### Files between the steps: `.oir`

A compiler such as gcc can stop after a step and write a file, and go on from that file later.
ormc does the same with `.oir`:

```
ormc --emit prog src/main -o shop.oir     # stop once the code is read
ormc --emit sql src/main -o shop.oir      # or once there are statements
ormc shop.oir                             # go on from the file
```

Formats for programs do not know what a query is, and formats for queries describe one that is
finished. ormc needs what lies between: a query whose parts are only there under a condition. So
that is what the language is about:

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

From this ormc prints four statements, one for each combination of the two conditions.

- **Every part can have a condition** (`when`) and a place in the source (`@Orders:42`).
- **What nobody understood is written down** as `hole "reason"`.
- **It has dialects, like MLIR.** `prog` is for programs and `sql` for statements. They share the
  syntax and the conditions, and neither has to fit into the other.
- **It is open to other tools.** The example is from C#, which ormc cannot read. A tool for
  another language only has to write `prog`, and one for another ORM `sql`.

[docs/oir.md](docs/oir.md) is the reference, and says
[why it looks like this](docs/oir.md#why-it-looks-like-this).

### Design

Most of the design comes from compilers. Languages, ORMs and databases are kept apart, so that a
new one of them does not change the others.

| Idea | In ormc | More |
| --- | --- | --- |
| Frontends and one IR | Every language becomes the same program IR. A new language is a new frontend. | [Two small IRs](docs/decisions.md#two-small-irs-of-our-own) |
| Symbolic execution | `src/eval.rs` follows both sides of every branch, with symbols instead of values. It runs nothing. | [What only running can tell](docs/decisions.md#what-only-running-can-tell) |
| Strategy | The interpreter knows no ORM. It asks a `Library` what a call means, and each ORM implements that trait. | [One interpreter for all ORMs](docs/decisions.md#one-interpreter-for-all-orms) |
| Passes | A query becomes SQL in small steps: entities, then a tree of tables and joins, then text. | [Passes inside of Hibernate](docs/decisions.md#passes-inside-of-hibernate) |
| A dialect for each database | What MySQL and PostgreSQL spell differently is in one place for each ORM. | [Passes inside of Hibernate](docs/decisions.md#passes-inside-of-hibernate) |
| Binary decision diagrams | Conditions are kept in `src/guard.rs` so that equal ones are the same node, and a contradiction is seen at once. | |
| The real ORM as the reference | The rules for the SQL are recorded from the real ORM, and CI compares them again. | [How far to trust it](#how-far-to-trust-it) |

Two rules hold throughout:

- What ormc does not understand becomes a visible hole with a reason. It is
  never dropped, since a query without its filter is a different query.
- A condition that is only sometimes there keeps the reason it depends on.

[docs/decisions.md](docs/decisions.md) has the measurements behind the design.

## License

MIT

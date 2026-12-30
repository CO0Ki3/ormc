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

ormc is compared with what the real ORMs send, and was run on public repositories:

| | Hibernate 6.6 | SQLAlchemy 2.0 | GORM 1.31 |
| --- | --- | --- | --- |
| Recorded from the real ORM, and predicted | 1,760 of 1,764 queries, 1,382 of 1,489 calls such as `save` | 445 of 459 | 324 of 331 |
| Queries in public repositories | 26,000 in 522 | 47,500 in 288 | 85,600 in 248 |
| Understood in full | 86% | 86% | 87% |
| Random ones that were right | 135 of 148 queries, 52 of 65 calls | 39 of 44 | 41 of 46 |

The recorded numbers are for MySQL. What was not predicted there is reported as not understood.
The mistakes in the random ones are fixed, but there will be others.

- **What ormc does not understand, it says**: the statement has a part like
  `/* unknown: ... */`, with the reason below it.
- **Some statements are missing without a word**, above all what Hibernate loads later, when the
  code reads an association, and what listeners, callbacks and triggers do. What Hibernate writes at the end
  of a transaction, because an object has changed, is only a note.
- **Expect less from your own code.** ormc was improved with these repositories.

[docs/coverage.md](docs/coverage.md) has the details for each ORM: what ormc reports, what it
assumes, everything it leaves out, and how it was checked. Please open an issue for a statement
that differs from what your application sends.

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

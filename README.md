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
Spring Data, and JPQL, SQL and criteria given to an entity manager in Java and Kotlin and writes what Hibernate 6 sends to MySQL, or to PostgreSQL with `--database postgresql`. Go,
Python and JavaScript ORMs are meant to follow. There is no release yet: build it
with `cargo build --release`.

## How far to trust it

- [tests/hibernate](tests/hibernate) calls 386 queries with all combinations of
  arguments on a real Hibernate. For MySQL, ormc predicts the same statements for all
  of them, and for PostgreSQL for all but two, which it reports as not understood.
- In 522 public repositories it finds about 26,000 queries and understands 87% of
  them in full. The rest have a part marked `/* unknown: ... */` in the statement,
  with the reason below it.
- Understood does not have to mean right. Of 120 such queries drawn at random and
  compared with their source, 10 were wrong. Those are fixed, others will be there.
  Please open an issue for a statement that differs from what your application sends.

The order that a `Pageable` or a `Sort` asks for comes from its callers in the given
files, without those in tests. Callers elsewhere are not known. If a build file names
Spring Data REST, which answers requests with the methods of any repository, the order
stays unknown.

It assumes the naming strategy of Spring Boot. Statements that Hibernate sends on its
own are not covered: those of `save` and `findById`, and what loads an association later. A value
that is computed in the database is written without the casts that Hibernate puts
around some parameters.

## How it works

```
source ─ frontend ─▶ program IR ─ ORM interpreter ─▶ query IR ─ renderer ─▶ SQL
         (language)               (ORM)                         (database)
```

A new language needs a frontend, a new ORM an implementation of `Library` in
`src/eval.rs`, a new database a renderer. Two rules hold throughout:

- What ormc does not understand becomes a visible hole with a reason. It is
  never dropped, since a query without its filter is a different query.
- A condition that is only sometimes there keeps the reason it depends on.

[docs/decisions.md](docs/decisions.md) has the measurements behind the design.

## License

MIT

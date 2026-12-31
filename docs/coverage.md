# What ormc covers

What it reports for each ORM, what it assumes, what it leaves out, and how that was checked.
The [README](../README.md#how-far-to-trust-it) has the short version.

- [Hibernate and Spring Data](#hibernate-and-spring-data)
- [SQLAlchemy](#sqlalchemy)
- [GORM](#gorm)
- [Drizzle](#drizzle)
- [jOOQ](#jooq)
- [Exposed](#exposed)

A **hole** is a part of a statement that ormc did not understand. It looks like
`/* unknown: ... */`, with the reason below the statement. A query is **understood in full** if
it has none. That does not have to mean that it is right, so random ones were compared with
their source as well.

If a part of a file cannot be read, the report names the file at its top. The queries in that
part may be missing, and those around it can have a wrong function. In the public repositories
that ormc was tested with, this is so for 296 of 149,000 files in Java and Kotlin, and for about
150 of 350,000 in TypeScript and JavaScript.

## Hibernate and Spring Data

### What is loaded after a query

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

### What is loaded when the code reads it

A `LAZY` association that the query did not fetch is only a stand-in. Reading more of it than
its id sends a statement, and in a loop over the rows that is one for each of them (N+1). ormc
follows the objects of a transaction and prints it at the line that reads:

```
src/main/java/shop/OrderService.java:31 OrderService.names
  for each distinct orders.buyer_id that is not null and not loaded yet
  select c1_0.id,... from customers c1_0 where c1_0.id=?
```

- A collection is loaded when the code looks into it, also with `size()` and `isEmpty()`. Adding
  to a list with `mappedBy` does not load it, and adding to a set does.
- What came along with `join fetch`, `fetchJoin()` or `@EntityGraph` is not loaded again. If a
  method of the program makes the query, ormc looks into that. Where it cannot tell, it says
  `unless it came with the query`.
- How often is said in words, since it depends on the rows.
- After the transaction there is only a session if a web request keeps it. Spring Boot does
  that unless `spring.jpa.open-in-view` is false. If the program has a controller and no
  config file says so, ormc adds `in a web request`. Anywhere else, reading the association is
  an error, and nothing is sent.

### Calls without a query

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
no such condition. [examples/calls](../examples/calls) has one of each. A call that depends on a
condition in the code stands on its own. Calls in tests are left out, unless the tests are all
that ormc was asked for. What gets one object by its id is not sent if the session has that
object already, which the report says once at the top.

### What a flush writes

If a function changes an object of the session and nobody saves it, Hibernate writes that all
the same: at the end of the transaction, or before a query that needs the table. ormc prints the
statements where they are sent, with new children, orphans, collections and versions:

```
src/main/java/shop/CartService.java:49 CartService.rename
  at the end of the transaction
  if owner of cart changed
  update cart set owner=? where id=?
```

The other places are `before this query` and `with this flush`, which is a `flush()` or
`saveAndFlush` in the code. ormc assumes that a new value differs from the old one when it says
which query makes Hibernate write. If it cannot tell, there is a note.

A helper without a transaction of its own takes part in the one of its caller, so its changes
stand at the caller. A function with a transaction of its own has them itself.

In a transaction that only reads, `save` has what is still sent, such as an insert that gives
the id, and a note that the rest is not written. A function that only reads and calls another one
whose changes get lost like that has a note as well.

### The order

```
ormc --order src/main
```

This prints another report. It has a list for each function that has a transaction or that
nobody in the code calls, with everything that it sends in the order in which it is sent. What
it calls is in there as well, and each line has the place in the code that causes it:

```
src/main/java/shop/Checkout.java:35 Checkout.order
  in one transaction
  Checkout.java:36  select c1_0.id,c1_0.status from cart c1_0 where c1_0.id=?
  in a transaction of its own, Journal.write
    Checkout.java:18  insert into entry (text)
  before this query
    if checksStock
      Checkout.java:37  update cart set status=? where id=?  -- if status of cart changed
      Checkout.java:39  update product set stock=?,version=? where id=? and version=?  -- for each of products whose stock changed
  if checksStock
    Checkout.java:43  select ... from product p1_0 where p1_0.stock<?
  at the end of the transaction
    if !checksStock
      ...
```

[examples/order](../examples/order) has the code for it. The order is only known for Hibernate. A
list leaves out what an association loads when the code reads it, and what does not go through
Hibernate, such as a `JdbcTemplate`. If a function has too much to follow, its list says where it
ends.

If several objects are changed, the updates stand in the order of the mapping when a merge has
brought them. Hibernate takes the order in which the code has read them, if they were loaded
later than their owner.

### Orders from outside

The order that a `Pageable` or a `Sort` asks for comes from its callers in the given
files, without those in tests. Callers elsewhere are not known. If a build file names
Spring Data REST, which answers requests with the methods of any repository, the order
stays unknown.

### Names and casts

For Java and Kotlin it assumes the naming strategy of Spring Boot. A value
that is computed in the database is written without the casts that Hibernate puts
around some parameters.

### Left out

ormc does not report, and gives no hole for:

- what a library reads of an object, such as one that writes JSON or copies it into another,
- new objects in one that is deleted, which are stored for a moment,
- what `@PrePersist` and listeners change,
- what a web application writes of an object that was changed without a transaction. Spring Boot
  keeps the session for the whole request, unless `spring.jpa.open-in-view` is false,
- transactions that the code starts itself, other than with a `TransactionTemplate`,
- code that only a framework calls for a method, such as `loadUserByUsername` of a
  `UserDetailsService` behind `authenticationManager.authenticate`. It has a list of its own,
- a change that code without source makes in an object. ormc only knows `BeanUtils.copyProperties`,
  `modelMapper.map` and the `@MappingTarget` of MapStruct,
- calls of a repository whose entity is a type parameter, as in a base class for services, or in
  a `default` method of an interface that other repositories extend. Kotlin functions such as
  `fun <T, ID> CrudRepository<T, ID>.orThrow(id: ID)` are followed.

### How it was checked

- [tests/hibernate/flushes](../tests/hibernate/flushes) has 43 cases of code that reads
  associations, in loops, streams, helpers and constructors, and 16 with and without the
  session of a web request, next to those about flushes. On a real Hibernate, ormc predicts
  every statement that is loaded then and its place, on both databases, except for two that it
  does not say: one after `refresh()`, which is a hole, and one that a merge needs when it
  deletes. It also reports none that never happens there.
- In 522 public repositories it finds about 4,800 places where that happens, 2,000 of them in a
  loop. Of 70 drawn at random and compared with their source by the model that wrote the code,
  66 were right. The four mistakes are fixed: an id with its annotation at the getter, and
  three times something that a query had fetched already. Of 14 more, all from programs that
  fetch the same association somewhere, all were right.
- Only version 6.6.4 is recorded. If a project uses 5 or 7, ormc says at the top of the report
  that aliases, joins and loads can differ.
- [tests/hibernate](../tests/hibernate) calls 440 queries with all combinations of
  arguments on a real Hibernate. For MySQL, ormc predicts the same statements for all
  of them, and for PostgreSQL for all but two, which it reports as not understood.
- 163 more queries run on tables with rows, since only then Hibernate loads what a query
  leaves out. ormc predicts 159 of them and what follows, for both databases and with batches
  on or off. It reports the other four as not understood.
- 17 shapes of loops that add conditions are recorded with none to three rounds.
- A table of 1,205 queries has 15 kinds of associations in every clause, with JPQL,
  QueryDSL, criteria and names of methods. ormc predicts all of them.
- For `save`, `findById`, `delete` and the others without a query, 47 kinds of entities get
  each of 31 calls, with the object in up to 14 states. Together with some flows these are
  1,489 functions. ormc predicts 1,382 of them, and reports the other 107 as not understood.
  A service with 49 more functions is recorded too. An independent reader wrote 44 of them.
- 229 more functions are about when something is sent. The recording has the line of the code that
  sends each statement, or the function whose end does. In 241 of 247 cases ormc has the same
  statements in the same order. It leaves out what an association loads when the code reads it.
- In 522 public repositories it finds about 27,600 such calls outside of tests, and understands
  93% of them in full. Of the calls in the source that go to a repository of entities, it
  finds about 95%.
- Of 30 such calls drawn at random, that reader found 24 right, before the mistakes were fixed.
  After that, a second reader took 35 others and found 28 right. Those mistakes are fixed as well.
- In the same repositories 3,710 functions change something that nobody saves. Of 36 places with
  such statements drawn at random, 35 were right, and 36 of 46 lists of `ormc --order`. The one who
  wrote the code compared these. An independent reader took 36 other lists and found 31 right. In
  most of the others something was missing without a word. All of these are fixed.
- In the same repositories it finds about 26,000 queries and understands 86% of
  them in full. The rest have a part marked `/* unknown: ... */` in the statement,
  with the reason below it.
- Understood does not have to mean right. Of 120 such queries drawn at random and
  compared with their source, 10 were wrong. Those are fixed, others will be there. A
  separate check of 28 random queries with what they load found 25 right, before the
  mistakes were fixed.

## SQLAlchemy

### What it reports

Next to queries, ormc reports what a session sends when it stores, changes or deletes
an object, and what it loads for a relationship or reads again after a commit. A change
stands where it is written, which is the next query or the commit and can be in a function
that calls the one with the change. It does not follow `merge()`, what a delete does to
other objects, a list that replaces what is stored, `subqueryload()`, and models that are
only read from the database when the code runs. They give a hole.

### What it assumes

It assumes that a new value differs from the old one, and that an object is not in the
session yet when `get()` asks for it. If neither is so, SQLAlchemy sends less.

### Left out

It does not report, and gives no hole for:

- what a context manager writes at its end if its source is not among the files,
- what a template or a serializer loads when it reads an object,
- what event listeners and triggers do, and the statements of a transaction.

### How it was checked

- [tests/sqlalchemy](../tests/sqlalchemy) calls 172 functions of a small shop and 287 single
  queries on a real SQLAlchemy 2.0.59. ormc predicts the same statements for 445 of the
  459 on MySQL and for 442 on PostgreSQL. It reports the others as not understood. For 68
  more functions, which change objects, it also predicts when each statement is sent.
- In 288 public repositories it finds about 74,500 queries and understands 90% of them in
  full, or 80% if every repository counts the same. 29,600 of them are in one repository, where
  a few functions that send something are called from very many places. Without it, 85% are
  understood. The work was based on these repositories, so expect less from others.
- Of 20 understood queries drawn at random and compared with their source, 3 were wrong:
  two statements and one condition. A separate check of 24 others found 22 right. That
  sample had no `UPDATE`, no joins and no eager loading, and next to it an `UPDATE` was
  missing without a word. These are fixed, except for code that fails before it sends the
  statement, which ormc does not notice. Others will be there.

## GORM

### What it reads

ormc reads models with their tags and associations, chains that are built step by
step or in scopes, preloads, joins, subqueries, transactions, associations that are
saved with a row, soft delete and raw SQL. A `*gorm.DB` that is used twice keeps the
conditions of the first query, like in GORM.

### What it assumes and leaves out

It assumes that a `*gorm.DB` from outside of the code has no conditions, that a limit
from outside is not negative, and that a function without source does not change a
structure that has values already, unless its name says so. Of a structure from
outside it shows what its associations save, and has a hole for what is below those. It
does not report, and gives no hole for:

- what `AutoMigrate` and the `Migrator` send, and what plugins and callbacks do,
- queries of the code that `gorm.io/gen` makes, and those in tests,
- what is only sent if two goroutines run in another order than they are written.

### How it was checked

- [tests/gorm](../tests/gorm) calls 333 functions with all combinations of arguments on a
  real GORM 1.31.2, also with queries that find nothing and statements that fail. For
  both databases ormc predicts the same statements for 326 of them, and for 8 of these
  also some for rows that the test never finds. It reports the other 7 as not understood.
- In 248 public repositories it finds about 85,800 queries and understands 89% of them in
  full, or 82% if every repository counts the same. Three large repositories have 26% of
  the queries. The work was based on these repositories, so expect less from others.
- Of 20 understood queries drawn at random and compared with their source, 1 was wrong. A
  separate check of 26 others found 22 right: in the 4 others, statements were missing
  without a word, such as an `UPDATE` after a `Create`. These are fixed. Of ten queries
  that the fixes had changed, 3 had a mistake in one of their cases, and these are fixed
  as well. Others will be there.
- A script with regular expressions found about 22,200 functions in these repositories that
  send something. For 2% of them ormc reports nothing.

## Drizzle

### What it reports

The queries of Drizzle 0.45 in TypeScript and JavaScript, for PostgreSQL, MySQL and SQLite:
`select`, `insert`, `update`, `delete`, `db.query`, `sql` and what is in a transaction. A table
says itself which database it is for, whatever `--database` says.

If the `package.json` asks for a version before 0.33 or for 1.0, the report says so at the top.

### What it assumes

- A list whose length is not known is written as `$1, ...`.
- A value without a type is there when a row is inserted or updated.
- An object that is made outside of functions can have changed when a function uses it.

### Left out

- A statement that no database takes. If a value in a text of `sql` or for `like` is `undefined`,
  Drizzle leaves out the parameter and sends the rest.
- `defineRelations` and the `where` as an object, which came with 1.0.
- What `` sql`${f(x)}` `` puts into the text if `f` comes from a file that ormc does not see. It can
  be more SQL, so that is reported as unknown.
- That a part of a list has an element. For `ids.slice(i, i + 100)` in a loop it also shows what
  is sent for an empty one, which cannot be.
- The condition of a function that throws where it is called. After `checkRights(user)` ormc
  does not say that the user had the rights.

### How it was checked

- [tests/drizzle](../tests/drizzle) calls functions of a small shop on a real Drizzle 0.45.
  ormc predicts the same statements for all of them: 147 on PostgreSQL, 135 on MySQL and
  134 on SQLite.
- Another reader wrote 191 functions to break it. ormc is right about 175 of them and reports
  the other 16 as not understood.
- In 293 of 296 public repositories it finishes within four minutes of processor time each. There
  it finds about 309,000 queries outside of tests and understands 91% of them in full, or
  90% if every repository counts the same. The work was based on these repositories, so expect
  less from others.
- Of 50 understood queries drawn at random and compared with their source by the model that wrote
  the code, 49 were right. The other one had a case that no input can cause. Of ten queries that
  only the last changes had found, all statements were right, but 5 had such a case. Four of these
  are fixed.
- About one query in a hundred is missing without a word. A search with regular expressions
  finds 159,000 calls such as `db.select(` in the same files, and ormc reports a query at
  94.9% of them. Another 3.7% are in files with a function that it reports as too large
  to follow. Of 15 others, 5 were parts of another query and 10 were missing.
- 282 of the repositories take less than a minute and a gigabyte. Those that take longer have
  up to 5 GB, and most of them more than 100 MB of code.

## jOOQ

### What it reports

The queries of jOOQ 3.19 in Java and Kotlin, for MySQL and PostgreSQL: `select`, `insert`, `update`
and `delete` with their clauses, texts of SQL, what `store()`, `insert()`, `update()`, `delete()` and
`refresh()` of a record send, batches, and what is in a transaction. A program can have JPA next to
it, and gets both reports.

The tables are those of the generated classes. If these are not in the repository, ormc takes the
tables from `create table` and `alter table` in the `.sql` files, in the order of their names, and a
constant such as `ORDERS.BUYER_ID` by its name. It keeps names, types and keys from these files, and
nothing else. Of 267 public repositories 119 have the classes, 115 only files with SQL, and 33
neither.

### What it assumes

- **A table without a class has no schema.** jOOQ usually writes one in front of it. The report says
  so at its top.
- **A type that nobody says needs no cast.** PostgreSQL gets `cast(? as uuid)` for some types. If
  neither a class nor a file with SQL has the type of a column, the cast is not there.
- **The database is the one in the code** if that only names MySQL or only PostgreSQL, whatever
  `--database` says. For another one, such as H2, the report has a line at its top.
- **The settings of the closest file count**: those for schemas, quotes and the case of names.
- **A list whose length is not known** is written as `?, ...`, and the name that jOOQ makes up for a
  subquery, such as `alias_30260683`, as `alias_1`.
- **Rounds of a loop can differ.** If a loop adds `a = ?` for some elements and `b is null` for
  others, the report shows each of them alone, with a note that one statement can have both.
- **A batch has `?` for its values.** jOOQ writes some of these into the text.
- **`insert`, `update` and `store` of a record** write the columns that the code has set.
- **A query that goes to code without source** is sent there. The statement has a hole at its end,
  since that code can change it.
- **Comments and line breaks** of a text of SQL are not shown.

### Left out

As a hole, with its reason:

- `merge into`, and `on duplicate key update` with more than one key in PostgreSQL,
- `multiset`, joins along `ORDERS.customers()`, `ORDERS.where(...)` as a table, and
  `distinct on` in MySQL,
- `create table` and all else that changes tables, and the methods of generated DAOs,
- the columns of `selectFrom(ORDERS)` if neither a class nor a file with SQL has the table,
- a text of SQL that more than six conditions decide, unless its pieces have their own values,
- a query or a record that a function gets from outside and sends.

With a line at the top of the report: a `VisitListener` or `RecordListener`, `withRenderMapping`,
`withStatementType`, optimistic locking and the other settings that change statements.

Without a word:

- a query of which the code takes the text with `getSQL()`, to send it on its own,
- classes without a name that have more than one method,
- what a converter or a binding of a column writes instead of `?`,
- queries behind jOOQ, such as those of a trigger.

### How it was checked

- [tests/jooq](../tests/jooq) calls 168 functions on a real jOOQ 3.19 for MySQL and 172 for
  PostgreSQL. For 162 and 167 of them ormc predicts the same statements, to the last character:
  497 of 505 and 508 of 515 statements. It reports the others as not understood. The functions
  of the shop are compared a second time without the generated classes, with tables from migrations.
- In 267 public repositories it finds about 55,400 queries outside of tests, in 252 of them, and
  understands 78% in full, or 72% if every repository counts the same. One repository has 38% of the
  queries, and without it 76% are understood. The work was based on these repositories, so expect
  less from others. What is left are mostly tables whose columns
  nobody knows, functions with too many conditions, and texts of SQL that many conditions decide.
- Of 40 understood queries drawn at random and compared with their source by the model that wrote
  the code, 38 were right. After the fixes, 39 of 40 others were, and 11 of 12 that only the last
  changes had made understood. All of these mistakes are fixed, and the two in the first sample had one
  cause, which was in hundreds of other statements as well. There will be others.
- A second reader, who had not written the code, compared 40 more, 16 of them only with loops. 38
  were right. One had the wrong condition and one had no cast. The first led to queries that were
  missing without a word, about which [the decisions](decisions.md#jooq) have more. The report now has
  615 more places, most of them in tests.
- A script with regular expressions finds 21,300 calls such as `dsl.select(` in functions outside of
  tests. 94.6% are in a function with a query in the report, and another 2.0% in a file of which ormc
  says that it could not read or follow all of it, or are only asked for their text. Of 24 of the
  others, 3 were missing without a word, and one of them is found now. The rest were in files that
  could not be read, which the report names, or parts of a query that is sent elsewhere or never.
- A SQL parser reads what ormc understands in full, for both databases and without the four largest
  repositories. Of 50,900 statements it cannot read 125: texts of SQL for another database than the
  one that was asked for, and a few that jOOQ writes in the same way.
- The report for 522 repositories with Hibernate is the same as before in 517. The other 5 use jOOQ as
  well, and got its queries in addition.
- All repositories together take 7 minutes of processor time, and the slowest one 126 seconds.

## Exposed

### What it reports

What Exposed sends in Kotlin, for MySQL and PostgreSQL:

- queries of tables, with joins, subqueries, functions, aggregates, unions and conditions that several
  lines put together, as in `andWhere`, `adjustWhere` and `compoundAnd`,
- `insert`, `batchInsert`, `insertIgnore`, `upsert`, `replace`, `update`, `deleteWhere` and
  `exec("...")`,
- the DAO: `findById`, `find`, `all`, `new` and `delete`, what a reference or a list of an object loads
  when the code reads it, what `with()` and `load()` load at once, and the `INSERT` and `UPDATE` that
  nobody calls for, with the time when they are sent.

Both forms of the library are known: `org.jetbrains.exposed.sql` with `slice` and `select { }`, and
`org.jetbrains.exposed.v1`. The version comes from the build file closest to the code, since a new
row before 0.57 has all defaults and empty columns in it.

### What it assumes

- **The version is 1.6, or 0.61 with the old packages,** if no build file says it.
- **A list with one element** gets `= ?` instead of `IN (?)`. The report shows the form for several,
  and says so at its top.
- **An object is written at the end of the transaction,** or before a query that needs its table, or
  when the code reads the id of a new one. That is for one transaction in the code, not for one that
  a framework starts.
- **What a property sends has the name of the property,** as `Reports.count` for
  `val count by lazy { transaction { ... } }`, and is not in every function that reads it.
- **A function that nobody is seen to run** runs an unknown number of times. That goes for all code
  that a function without source gets, and for wrappers such as `retry { ... }`.
- **`find(id).getOrElse { return }` may go on.** The statements behind it have that as their
  condition: `if !(find(id).getOrElse() of line 7 runs its function)`.
- **A file does not have to import Exposed.** It is read if it names a table or an object of one.
- **Something that is not understood can be null** if the code asks for it. So what comes after `?:`
  is in the report with that question as its condition.
- **Rounds of a loop can differ**, for conditions and for the columns of an `UPDATE`. The statement has
  a note then.

### Left out

As a hole, with its reason:

- a table that comes from the caller, as in `abstract class Repository(val table: IdTable<Int>)`,
- a table in a variable, as in `val seats = object : Table("seats") { ... }`, where other code uses it,
- ids with several columns where their value is given at once, also in the `INSERT` of a new object,
  `explain { }`, and what a class with a `toQueryBuilder` of more than one step writes,
- a query or a condition that starts as `null` and that a loop makes, and a list or a query that a
  loop replaces with another one,
- what a function that is not in the program sets, as in `Orders.insert { it.fill(order) }`,
- what code without source does with a query, and what a function from the caller does with a
  new row or an object,
- what a database does not have, such as `replace` for PostgreSQL, where Exposed throws an error.

With a line at the top of the report: `SchemaUtils` and `MigrationUtils`, interceptors, and settings
for the case of names.

Without a word:

- a function that only gives a query back, if nobody in the program sends it,
- what the receiver of a function decides in Kotlin, if two functions with the same name only differ
  in the type of the function that they get,
- cache settings of the DAO, `EntityHook`, and what triggers do.

`ormc --order` does not know Exposed.

### How it was checked

- [tests/exposed](../tests/exposed) calls 433 functions on a real Exposed 1.6.2 for MySQL and 435 for
  PostgreSQL. No database is needed, since the driver only says which one it is and writes down
  what it gets. For 428 and 430 of them ormc predicts the same statements, to the last character,
  which are 566 of 574 and 568 of 576. It reports four of the others as not understood, and one is a
  loop whose rounds differ, which has a note.
- [tests/exposed/old](../tests/exposed/old) does the same for 19 functions on Exposed 0.41, 0.56 and 0.61.
  All of them match.
- In 378 public repositories it finds about 39,400 places outside of tests that send something, in 368
  of them, and understands 89% in full, also if every repository counts the same. One repository has
  19% of the places, and without it 87% are understood. The work was based on these repositories, so
  expect less from others. What is left are mostly tables and conditions that come from the caller,
  and functions without source that change a query.
- Of 280 understood queries, drawn at random and compared with their source by the model that wrote
  the code, 272 were right. They were seven times 40 others, with 38, 39, 38, 40, 37, 40 and 40 right,
  and the mistakes were fixed after each time. Among them: an object as `it` where Exposed gives none,
  so half of a row was written too early, `insert { ... } get Orders.id`, which the grammar takes for
  the getter of a property, a property with a setter of its own, an id that is a `reference(...)`, which
  the `INSERT` did not have, and two changes of one object that were two updates.
- What only the last changes had found was drawn apart, since it is where new mistakes are. The first
  time 9 of 30 were wrong, all because an object got a new relation and the report had a query for
  the old one. Then 2 of 30 were, and then none of 30. There will be others.
- A script finds 20,900 calls such as `Orders.insert {` in functions outside of tests. 96.7% of them
  have a statement of the report within six lines or in the same function, and another 1.6% are in files
  that could not be read. It was 85% at first, and [the decisions](decisions.md#exposed) say what was
  missing. The other 351, sorted by a second script and not one by one:

  | Calls | What they are |
  | --- | --- |
  | 109 | in the report, further down in the same function, where a long chain ends |
  | 48 | in functions whose name is in the report for another line, mostly of a helper |
  | 64 | a part of another query, such as a subquery or an alias |
  | 52 | a function of the program with the same name, such as its own `insert(order)` |
  | 14 | a query that nothing there sends |
  | 22 | in a property, an enum or a test that is written as texts |
  | 3 | their table is in a file that could not be read |
  | 39 | not explained: 13 in the tests of one repository, 17 in two of the three largest, 9 elsewhere |

- A SQL parser reads what ormc understands in full, for both databases. Of 57,800 statements it cannot
  read 50. Those are texts of SQL for another database than the one that was asked for, `delete ignore`,
  which MySQL knows, and one text whose last quote is lost: `"""rename to "state""""`.
- The report for 522 repositories with Hibernate is the same as before in 515, and for 267 with jOOQ in
  266. The other 8 use Exposed as well, and got its statements in addition. For 249 with GORM, 288 with
  SQLAlchemy and 281 with Drizzle nothing changed. 15 more with Drizzle take over a minute each and
  were not compared.
- 1,377 of the 80,600 files in Kotlin could not be read in full, and about 200 of 10,100 that use
  Exposed. The report names each of those that import Exposed, and the first five of all others. One
  such place can take all queries of its file with it.
- The report is the same each time for all 378, and so it is after a way through both kinds of `.oir`.
- All repositories together take 5 to 6 minutes of processor time, and the slowest one 70 seconds.

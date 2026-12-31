# From code to SQL

Small programs with every step that ormc takes from their code to the SQL. Open the
`steps.md` of one of them, which has the code at the top. Next to it are the two files that
ormc can stop at and go on from, in the language [.oir](../docs/oir.md): `prog.oir` once the
code is read, and `sql.oir` once there are statements.

| Example | Files | What it shows |
| --- | --- | --- |
| [querydsl](querydsl/steps.md) | [prog](querydsl/prog.oir), [sql](querydsl/sql.oir) | Java. Two conditions that are only there with a filter, so four statements. |
| [spring-data](spring-data/steps.md) | [prog](spring-data/prog.oir), [sql](spring-data/sql.oir) | Java. A query from the name of a method, and one in JPQL. An association that both leave out is loaded right after them. |
| [kotlin](kotlin/steps.md) | [prog](kotlin/prog.oir), [sql](kotlin/sql.oir) | Kotlin. `?.let` and `takeIf` as conditions, a page, and only some columns. |
| [calls](calls/steps.md) | [prog](calls/prog.oir), [sql](calls/sql.oir) | Java. What `save`, `findById` and `deleteById` send, which depends on where the object comes from. |
| [order](order/steps.md) | [prog](order/prog.oir), [sql](order/sql.oir) | Java. Changes that nobody saves, a query that has them written first, and a transaction inside of another one. |
| [drizzle](drizzle/steps.md) | [prog](drizzle/prog.oir), [sql](drizzle/sql.oir) | TypeScript. A condition that `undefined` takes away, and a table that knows its database. |
| [sqlalchemy](sqlalchemy/steps.md) | [prog](sqlalchemy/prog.oir), [sql](sqlalchemy/sql.oir) | Python. A join under a condition, and an `UPDATE` that nobody calls for. |
| [gorm](gorm/steps.md) | [prog](gorm/prog.oir), [sql](gorm/sql.oir) | Go. One query that is used twice, and an `UPDATE` that needs a key. |
| [exposed](exposed/steps.md) | [prog](exposed/prog.oir), [sql](exposed/sql.oir) | Kotlin. A query that gets its conditions one by one, an object that loads another one in a loop, and an `UPDATE` at the end of the transaction. |
| [jooq](jooq/steps.md) | [prog](jooq/prog.oir), [sql](jooq/sql.oir) | Java. Tables from migrations, a condition that is put together, and a record that is stored. |

## The steps

```
source ─▶ 1. program IR ─▶ 2. query IR ─▶ 3. SQL tree ─▶ 4. SQL
```

1. **Program IR.** The code itself, without what is special about its language: types,
   functions, conditions, calls. It knows nothing about databases. Java, Kotlin, Python,
   Go and TypeScript all become this. The pages show it as [.oir](../docs/oir.md), which
   ormc can read back.
2. **Query IR.** ormc follows the program IR, into both sides of every branch, and writes
   down what the code does to a query. It still speaks of entities and their properties.
   What is only sometimes there keeps its condition. Each ORM has a query IR of its own,
   since they differ in what a query is.
3. **SQL tree.** For one answer to every condition. Entities have become tables and
   columns, and paths such as `order.customer.email` have become joins.
4. **SQL.** The tree in the words of one database, for every combination of answers.

## Your own code

```
ormc steps src/main/java/shop
ormc --emit prog src/main/java/shop      # only the program IR
ormc --emit sql src/main/java/shop       # the statements in a form that ormc can read
ormc examples/querydsl/sql.oir           # go on from such a file
```

A test compares the pages and the `.oir` files with what ormc does today, so they do not get
old, and checks that going on from each file gives the same report as the code. After a change
on purpose, write them again with `UPDATE_EXAMPLES=1 cargo test examples`.

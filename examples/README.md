# From code to SQL

Small programs with every step that ormc takes from their code to the SQL. Open the
`steps.md` of one of them, which has the code at the top.

| Example | What it shows |
| --- | --- |
| [querydsl](querydsl/steps.md) | Java. Two conditions that are only there with a filter, so four statements. |
| [spring-data](spring-data/steps.md) | Java. A query from the name of a method, and one in JPQL. An association that both leave out is loaded right after them. |
| [kotlin](kotlin/steps.md) | Kotlin. `?.let` and `takeIf` as conditions, a page, and only some columns. |
| [order](order/steps.md) | Java. Changes that nobody saves, a query that has them written first, and a transaction inside of another one. |
| [drizzle](drizzle/steps.md) | TypeScript. A condition that `undefined` takes away, and a table that knows its database. |
| [sqlalchemy](sqlalchemy/steps.md) | Python. A join under a condition, and an `UPDATE` that nobody calls for. |
| [gorm](gorm/steps.md) | Go. One query that is used twice, and an `UPDATE` that needs a key. |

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
```

A test compares the pages with what ormc does today, so they do not get old. After a
change on purpose, write them again with `UPDATE_EXAMPLES=1 cargo test examples`.

# .oir

A language for what ormc knows about a program on its way from code to SQL. It is used
like the intermediate files of a compiler: stop after a step and write it, read it again,
and go on from there.

```
ormc --emit prog src/main/java -o shop.oir     # stop once the code is read
ormc --emit sql src/main/java -o shop.oir      # or once there are statements
ormc shop.oir --database postgresql            # go on from a file
```

**Status:** `prog` and `sql` work, in both directions. The rest is the design. The table of
dialects says what is built.

| I have | I write | I get |
| --- | --- | --- |
| another language for an ORM that ormc knows | `prog` | its SQL |
| another ORM, such as Entity Framework | `sql`, with conditions on its pieces | every statement it can send |
| a bug in ormc | nothing, `--emit` shows which step is wrong | a small file for a test |

## An example

A tool that reads C# could write this. ormc knows nothing of C#, and still prints the
statement for every combination of the two conditions, with `WHERE` and `AND` where they
belong.

```
oir 1
use sql = 1

file Orders = "Shop/OrderQueries.cs"

@Orders:42 sql.statement OrderQueries.Search {
  text "SELECT o.id, o.total FROM orders AS o"
  text " INNER JOIN customers AS c ON c.id = o.customer_id" when email != null
  list " WHERE ", " AND " {
    text "c.email = ?", ?email when email != null
    text "o.status = ?", ?status when status != null
  }
  text " ORDER BY o.id DESC"
}
```

## One syntax

Everything is an operation:

```
[ @line ] name [ operands ] [ when condition ] [ { operations } ]
```

- **The name belongs to a dialect**, as in `sql.statement`. Inside of its braces the
  dialect goes without saying.
- **`@Orders:42`** is the line in the source, `@43` one in the same file. It stands in front
  of what it is about, and can be left out if it is the same as around it.
- **`when`** makes an operation, or one item in a list, depend on a condition. This is part
  of the core, since every step from the query on needs it.
- **`:` starts a type, and `=` gives a value.**
- **`?email`** is a value that the code computes, with the code that does it.
- **`hole "reason"`** is what nobody understood. It is never left out.

A condition asks about code: `email != null`, `status == PAID`, or any question in full,
`` `name.isBlank()` ``. Which of them exclude each other depends on what they are about, so
a question in full can name that: ``holds(name, `name.isBlank()`)``. Without it ormc would
list a statement for a `name` that is null and blank.

## Dialects

As in MLIR, a dialect is a set of operations with a name of its own. Nothing forces two of
them to look alike. A file can have several, and says the version of each.

| Dialect | What it holds | Status |
| --- | --- | --- |
| `sql` | statements as text in pieces, what follows them, and holes | works |
| `prog` | the program: types, functions, branches, loops, calls | works |
| `schema` | tables with columns, keys and references | third, with a check that uses it |
| `hibernate` | entities, and queries over them | later |
| `sqlalchemy` | tables, classes, and queries of a session | later |
| `gorm` | models, and chains of calls with conditions as text | later |
| `drizzle` | tables, and queries close to SQL | later |

- **Each ORM has its own.** Hibernate asks for the property of an entity, and GORM has a
  condition as text. A form for both would lose something of one of them.
- **`sql` is one for all of them, and it is text.** A tree would be nicer to read, but
  Hibernate and SQLAlchemy write the same tree in different ways, and GORM and Drizzle have
  none. Text keeps every character.
- **`schema` says what it does not know.** A table is `complete`, or what is missing in it
  is not known. The mapping of an ORM alone never makes a table complete.

## Steps

| Step | From | To |
| --- | --- | --- |
| read | source code | `prog` |
| follow | `prog` | the dialect of the ORM |
| lower | the dialect of the ORM | `sql`, for one database |
| report | `sql` | what `ormc` prints |

`sql` without a database in it is good for all of them. A page of a native query needs the
database, so it stays in the dialect of its ORM until then.

## Rules

- **Going on from a file gives what going on in memory gives**, to the last character. This
  is tested for every recorded query, and measured on public repositories.
- **Nothing is written that cannot be read back.** What has no dialect yet is shown by
  `ormc steps`, and `--emit` says so.
- **Text of config and build files is not in it.** They often have passwords. ormc writes
  the facts that it took from them.
- **The types in Rust stay what they are.** A dialect reads and writes them. There is no
  second IR next to them, no plugins, and nothing generated.
- **It can change.** Another version is an error with a message, and not a wrong result.

## Why it looks like this

Three designs were worked out, one from the side of the database, one of the compiler and
one of somebody who writes a tool. Two of them were built far enough to run. One took
89,000 queries of 540 public repositories through files, and one was simple enough that a
file for C# worked the first time. The syntax is that of the second, and what it holds is
that of the first. `schema` comes from the third.

The other two also showed what not to do. A tree for SQL that all ORMs share turned out to
be one tree for each of them under one name. And a condition without the value it is about
gives statements that are never sent.

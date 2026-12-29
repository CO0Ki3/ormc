# ormc

Reads ORM code and prints the SQL it sends, without running it.

Most ORMs leave no SQL in the source. It shows up in a log once the code runs,
so a review or a CI job without a database never sees it. ormc is a compiler
from ORM code to SQL: it needs the source files, and no build, database or test.

**Status:** just started. It reads Java and Kotlin, but writes no SQL yet:
`ormc ir src/` prints what it read. The first ORM is QueryDSL (JPA). Go, Python
and JavaScript ORMs are meant to follow.

## How it works

```
source ─ frontend ─▶ program IR ─ ORM interpreter ─▶ query IR ─ renderer ─▶ SQL
         (language)               (ORM)                         (database)
```

A new language needs a frontend, a new ORM an interpreter, a new database a
renderer. Two rules hold throughout:

- What ormc does not understand becomes a visible hole with a reason. It is
  never dropped, since a query without its filter is a different query.
- A condition that is only sometimes there keeps the reason it depends on.

[docs/decisions.md](docs/decisions.md) has the measurements behind the design.

## License

MIT

# .oir

A language for what ormc knows about a program on its way from code to SQL. It is used
like the intermediate files of a compiler: stop after a step and write it, read it again,
and go on from there.

```
ormc --emit prog src/main/java -o shop.oir     # stop once the code is read
ormc --emit sql src/main/java -o shop.oir      # or once there are statements
ormc shop.oir                                  # go on from a file
```

| I have | I write | I get |
| --- | --- | --- |
| another language for an ORM that ormc knows | `prog` | its SQL |
| another ORM, such as Entity Framework | `sql`, with conditions on its pieces | every statement it can send |
| a bug in ormc | nothing, `--emit` shows which step is wrong | a small file for a test |

This page is the reference. A test reads every example on it, and looks for every
operation that ormc writes. The [examples](../examples) have both kinds of file for small
programs in each language.

- [An example](#an-example)
- [Syntax](#syntax), with [the grammar](#the-grammar), [lines](#lines) and
  [conditions](#conditions)
- [Dialects](#dialects): [sql](#sql) and [prog](#prog)
- [Going on from a file](#going-on-from-a-file)
- [Why it looks like this](#why-it-looks-like-this)

## An example

A tool that reads C# could write this. ormc knows nothing of C#, and still prints the
statement for every combination of the two conditions, with `WHERE` and `AND` where they
belong.

```oir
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

## Syntax

Everything is an operation:

```
[ @line ] name [ operands ] [ when condition ] [ { operations } ]
```

- **The name belongs to a dialect**, as in `sql.statement`. Inside of its braces the
  dialect goes without saying.
- **`:` starts a type, and `=` gives a value.**
- **`?email`** is a value that the code computes, with the code that does it.
- **`hole "reason"`** is what nobody understood. It is never left out.
- **Backticks** are for names that are not plain, and for those that are a word of the
  language. `` `order by` `` and `` `if` `` are names.
- **A line ends an operation**, except inside of `( )` and `[ ]`, and if the next one goes
  on with a dot, as in a chain of calls.
- A comment goes from `#` to the end of the line. ormc does not keep it.

A file starts with the version of the language and of each dialect in it, and with a short
name for each source file. Another version is an error and not a wrong result.

### The grammar

```
file       = "oir" NUMBER { "use" NAME "=" NUMBER | "file" name "=" TEXT } { operation }
operation  = [ line ] NAME { "." NAME } [ operand { "," operand } ] [ "when" condition ] [ body ]
body       = "{" { operation } "}"
line       = "@" ( "?" | [ name ":" ] NUMBER )

operand    = [ "..." ] [ value ] [ ":" type ] [ "=" value ]
items      = [ item { "," item } [ "," ] ]
item       = operand [ "when" condition ]
type       = name { "." name } [ "<" type { "," type } ">" ] [ "?" ]

condition  = both { "or" both }
both       = no { "and" no }
no         = "not" no | "(" condition ")" | question | "$" NUMBER | "true" | "false"
question   = code [ ( "==" | "!=" ) ( code | "null" | "undefined" ) ]
           | ( "holds" | "being" ) "(" code "," code ")"
code       = ( name | NUMBER | TEXT | "true" | "false" ) { "." name }

value      = and { "or" and }
and        = not { "and" not }
not        = "not" not | compare
compare    = either [ SIGN either | "as" [ "?" ] type | "is" [ name ":" ] type ]
either     = range { "??" range }
range      = sum { ( ".." | "..<" ) sum }
sum        = product { ( "+" | "-" ) product }
product    = minus { ( "*" | "/" | "%" ) minus }
minus      = "-" minus | chain
chain      = [ line ] start { [ line ] part }
part       = ( "." | "?." ) name [ "(" items ")" ] | "[" value "]" | "::" name
start      = name [ "(" items ")" ] | NUMBER | TEXT | "null" | "true" | "false"
           | "(" value ")" | "[" items "]" | body | "?" code | "$" NUMBER | "$" "(" items ")"
           | "::" name | "hole" "(" TEXT ")" | ( "this" | "super" ) [ "of" name ]
           | "new" type "(" items ")" | "type" type | "do" body
           | "if" value "then" value "else" value
           | ( "fn" | "lambda" ) [ name ] [ "(" [ name { "," name } ] ")" ] [ ":" type ] body

SIGN       = "==" | "!=" | "<" | "<=" | ">" | ">=" | "in" | "not" "in"
name       = NAME | anything in backticks
NAME       = a letter or _, then letters, digits, _ and $
TEXT       = "..." on one line, with \n \r \t \0 \\ \" \` and \u{1f}
NUMBER     = a digit, then what 0x1F, 1.5e-3 and 1_000 have; or n"..." for any other
```

The end of a line stands between two operations, and after each line at the top of the
file. In a value, a name from this list needs backticks unless it comes after a dot:
`and or not in is as new type this super null true false if then else do fn lambda hole
when`. In a condition only `and or not null undefined true false when` do, since there is
nothing but code. `type` and others can be functions, as in `super(1)`.

### Lines

`@42` is a line in the source, and stands in front of what it is about. `@Orders:42` is one
in another file than what is around it, and `@?` is none. Without it, an operation and a
value have the line of what is around them, and a part of a chain has that of the part
before.

```oir
@Search:20 prog.file {
  fn find() {
    @21 return query
      @22 .where(@23 order.id.eq(id), @24 rules)
      @25 .fetch()
  }
}
```

### Conditions

`when` makes an operation depend on a condition. It asks about code:

| Question | Meaning |
| --- | --- |
| `email == null` | whether a value is null |
| `email == undefined` | whether it is not there at all, in languages that tell this from null |
| `status == PAID` | whether it equals a constant |
| `` `name.isBlank()` `` | any other, as the code has it |
| ``holds(name, `name.isBlank()`)`` | the same, and that it is about `name` |
| `being(cart, new)` | whether it is in this state. The report says `cart is new`. |

ormc lists a statement for every combination of answers that can occur. To know which can,
it needs what a question is about. Without `holds` it would list a statement for a `name`
that is null and blank. These rules hold for every language and every statement, so none has
to say which of them it wants:

- What is null or undefined is only one of the two, equals nothing else and has no
  properties. As a question of its own, as in `when name`, it does not hold.
- A value equals only one constant.
- What equals a number or a text holds as a question of its own, and what equals `""`, `0` or
  `false` does not. Nothing is known about a constant with a name such as `PAID`. If a language sees that in another way, as Ruby does, its question is one about
  the value and not the value: ``holds(name, `name is truthy`)``.

A condition with many cases is written in steps. `$1` stands for the one with that number,
which has to be there before it. Its size depends on which question comes first. If the
next statement `asks` its questions, that is their order.

```oir
given $1 = paid and sent or not paid and not sent
sql.statement find when $1 or not $1 and total != null {
  text "SELECT o.id FROM orders AS o"
}
```

## Dialects

As in MLIR, a dialect is a set of operations with a name of its own. Nothing forces two of
them to look alike. A file can have several, and says the version of each.

| Dialect | What it holds | Status |
| --- | --- | --- |
| `sql` | statements as text in pieces, what follows them, and holes | written and read |
| `prog` | the program: types, functions, branches, loops, calls | written and read |
| `schema` | tables with columns, keys and references | later, with a check that uses it |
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

What has no dialect yet is shown by `ormc steps`, and `--emit` says so.

### sql

`sql.statement FUNCTION` is what a function sends, and its line is where. Several with the
same function and line are the cases of one place in the code. The statement is what its
pieces give, one behind the other and with nothing between them. It has at least one,
or `when false` if the place never sends anything.

| Operation | Meaning |
| --- | --- |
| `text "SQL", ?a, ?b` | a piece of it, with the values for its parameters in order |
| `hole "why"` | a part that is not understood. The statement gets a comment there. |
| `hole "why" = "SQL"` | the same with this text and not a comment |
| `list "START", "BETWEEN" { .. }` | pieces with `START` before the first one that is there, and `BETWEEN` before each other one. If none is there, it is nothing. |
| `then "for what" { .. }` | a statement that the ORM sends after this one, and for what |
| `note "what to know"` | for somebody who reads the statement. The report shows it. |
| `for mysql` | only for this database, or for `postgresql`. Without it, for all. |
| `call Carts.save` | nobody wrote a query for it: it is what this method sends. The report shows equal ones once, with their places. Without a name it stands for several calls. |
| `alone` | the code around such a call decides whether it is sent, so it stays at its place |
| `flush "at the end of the transaction"` | no line of the code sends it: it is what waits until then. The place is where that happens. |
| `times "for each of carts"` | how often the statement is sent, in words, if not once |
| `asks a, b == null` | the statement also depends on these questions, though no part says so |
| `partial 12` | there are more cases than the file has, since so many questions change the statement |
| `open` | it is also sent in other cases, which are too many to write down |

```oir
@Orders:12 sql.statement OrderRepository.findByStatus when status != null {
  for mysql
  text "select o.id, o.buyer_id from orders o where o.status=?", ?status
  text " order by "
  @14 hole "the order that a request asks for"
  then "for each distinct orders.buyer_id that is not null and not loaded yet" {
    text "select c.id, c.email from customers c where c.id=?", ?orders.buyer_id
  }
  note "a page takes all rows into memory, since lines is fetched with them"
}
```

```oir
@Orders:30 sql.statement Reports.run {
  asks filter.archived
  text "SELECT count(*) FROM orders"
  list " WHERE ", " OR " {
    text "status = ?", ?"open" when filter.open
    list "(", " AND " when filter.late {
      text "due < ?", ?`LocalDate.now()`
      text "paid_at IS NULL)"
    }
    hole "a filter from a plugin" = "1 = 1" when plugin != null
  }
}
```

```oir
@Orders:51 sql.statement CartService.add when being(cart, new) {
  call Carts.save
  text "insert into carts (name) values (?)"
  then "for each new one of cart.items" {
    text "insert into cart_items (cart_id) values (?)"
  }
}
```

`sql.note FUNCTION, "what to know"` is about a function and not about a statement, so the
report shows it on its own. `asks`, `partial`, `open` and `hole` can stand inside.

```oir
@Orders:60 sql.note CartService.rename, "nobody saves cart" when cart != null
```

`sql.order FUNCTION, "what it is in"` has everything that a function sends with all that it calls,
in the order in which it is sent. `ormc --order` prints it. ormc only writes it if it is asked for
both, as in `ormc --order --emit sql`.

| In an order | Meaning |
| --- | --- |
| `send { .. }`, `send "for each of carts" { .. }` | a statement in pieces, as above, and for what it is sent. Its line is the code that causes it. |
| `forms 4` | in a `send`: the query has this many forms, and this is one of them |
| `block "for each of ids" { .. }` | lines that belong together: a loop, a transaction, or a flush |
| `note "what to know"`, `hole "why"` | on a line of their own |

All of these can have a condition. `asks` at the start has every question of the list, since
their order can be seen in it. The conditions leave out what follows from an error: after one,
nothing more is sent.

```oir
@Orders:70 sql.order OrderService.close, "in one transaction" {
  for mysql
  asks sum == null
  @71 send {
    text "select o.id, o.status from orders o where o.id=?", ?id
  }
  @72 block "for each of order.lines" {
    @73 send when sum != null {
      forms 2
      text "select p.id from products p where p.id=?", ?line.product
    }
  }
  block "at the end of the transaction" {
    @75 send "if status of order changed" {
      text "update orders set status=? where id=?", ?status, ?id
    }
    note "nothing of this is written if the payment fails"
  }
  hole "what comes after this"
}
```

Two operations are about all statements. `sql.about "what to know"` is a line at the top of
the report, and `sql.tests_left_out` says in how many files with tests there are such calls
that are not in this file.

```oir
sql.about "bills uses Hibernate 5. The statements are those of Hibernate 6.6."
sql.tests_left_out 12
```

ormc writes one statement for each case if there are up to four, and cuts it in front of its
clauses so that it can be read. If there are more it writes one statement whose parts have
conditions. Where that is not possible and more than eight questions change the statement, it
tries two cases, as in its report, and says `partial`. `asks` is there if a question changes nothing, or if the report would show
the questions in another order. A file by hand needs neither.

### prog

The program, in the same form for every language. It says what the code says and nothing
about queries: those are found when ormc goes on from it.

`prog.file` has a source file, and its line says which. The end of the path decides whose
rules hold where languages differ, such as whether a type can be null: those of Kotlin for
`.kt`, of Java for `.java`, of Python for `.py`, of Go for `.go`, and of JavaScript for
`.ts`, `.tsx`, `.mts`, `.js`, `.jsx` and `.mjs`. What only JavaScript has is a function with
the name of the word for it, such as `await(a)` and `typeof(a)`.

| In a file | Meaning |
| --- | --- |
| `package a.b` | |
| `import a.b.C`, `import D = a.b.C` | a name, or another name for it |
| `import_all a.b` | everything in it |
| `unreadable` | a line that the parser could not read |
| `field`, `fn` | outside of any type |
| `class`, `interface`, `enum`, `object` | types |
| `derived`, `alias` | a type with the fields of another one, and another name for one |

```oir
@Search:1 prog.file {
  package shop
  import java.util.List
  import Shop = shop.internal.Shop
  import_all jakarta.persistence
  @3 unreadable
  @6 class Order {
    annotation Entity
    annotation Table(name = @7 "orders")
    @11 field id: Long {
      annotation Id
    }
  }
  derived Total {
    extends: BigDecimal
  }
  alias Orders {
    extends: List<Order>
  }
}
```

| In a type | Meaning |
| --- | --- |
| `annotation A`, `annotation A(x, name = y)` | also in a field and in a function |
| `type_params T, R` | |
| `extends: Base<T>` | a class or an interface, once for each |
| `super_args x, y` | what the constructor of the superclass gets |
| `final` | nothing can inherit from it |
| `init { .. }` | runs when an instance is made or the type is loaded |
| `constant A`, `constant A(x) { .. }` | of an enum, with what only it has |
| `constructor A(id: Long) { .. }` | the primary one comes first |
| `field name: Type = value { .. }` | with `static`, `receiver: Type`, `getter { .. }`, `setter { .. }` and `by value` for what answers for it inside |
| `fn name(a: Type, b = value, ...rest: Type): Type { .. }` | without braces it is only a signature |

Before its statements, a function can have `annotation`, `on PARAMETER, A` for the
annotation of a parameter, `private`, `receiver: Type` for the type that it extends, and
`no_body` if it has some of these and is still only a signature.

```oir
@Search:1 prog.file {
  @4 enum Status {
    @5 constant OPEN("o")
    @6 constant PAID("p") {
      fn next(): Status {
        return OPEN
      }
    }
    constructor Status(code: String) {
      do super(code)
    }
    field label: String {
      static
      getter {
        return this.code
      }
      setter {}
    }
  }
  @10 interface Orders {
    type_params T
    extends: JpaRepository<Order, Long>
    fn findByStatus(status: Status): List<Order>
    @12 fn search(email: String?, ...ids: Long): List<Order> {
      annotation Query("select o from Order o")
      on email, Param("email")
      no_body
    }
  }
  @20 object Tools {
    extends: Base
    super_args 1
    final
    init {
      do start()
    }
    @21 fn paid(limit: Int = 10): Boolean {
      private
      receiver: Order
      return this.total > limit
    }
  }
}
```

| Statement | Meaning |
| --- | --- |
| `let a: Type = x` | a new variable |
| `set a.b = x` | |
| `do x` | a value that nobody uses. As the last one it is the value of a block. |
| `if x { .. } elif y { .. } else { .. }` | |
| `each a in x { .. }` | a round for every element |
| `while x { .. }`, `do_while x { .. }` | the test comes before the body, or after it |
| `loop { .. }`, `do_loop { .. }` | the same without a test |
| `break`, `continue`, `break outer` | |
| `return x` | leaves the function |
| `yield x` | leaves the block that it is in, with this value |
| `leave label = x` | leaves the function with this label |
| `throw x` | |
| `try { .. } catch { .. } finally { .. }` | with any number of `catch` |
| `hole "why"` | code that is not understood |

```oir
@Search:12 prog.file {
  fn list(words: List<String>, sorting: Sorting?): List<Order> {
    @13 let where = new BooleanBuilder()
    @14 each word in words {
      if word.isBlank() {
        continue
      } elif word == "all" {
        break
      }
      @15 do where.or(order.customer.email.contains(word))
    }
    @17 let sort = if sorting == NEWEST then order.placedAt.desc() else order.id.asc()
    @18 try {
      return query.selectFrom(order).where(where).orderBy(sort).fetch()
    } catch {
      @20 throw new Problem($("no orders for ", words))
    } finally {
      @22 do log(sorting ?? "none")
    }
  }
}
```

| Value | Meaning |
| --- | --- |
| `a.b`, `a?.b`, `a.b(c, name = d, ...e)`, `a[b]` | with `?.` it is null if `a` is |
| `new A<B>(c)`, `[a, b]`, `$("Hello ", name)` | an instance, a list, a text with values in it |
| `this`, `super`, `this of Repository` | |
| `Order::getId`, `type Order` | a function as a value, and a class |
| `a as T`, `a as? T`, `a is T`, `a is b: T` | `as?` is null if the type does not fit, and `b` is the value if it does |
| `a ?? b`, `if a then b else c`, `a .. b`, `a ..< b` | a range with its end, or without it |
| `{ .. }` | statements, of which the last is the value |
| `lambda(a) { .. }`, `lambda { .. }` | the last one is the value, and `return` leaves the function around it. Without parentheses the code names no parameter. |
| `fn(a) { return b }` | only `return` gives it a value |
| `a ?? do { return null }` | a statement in the place of a value |
| `hole("why")` | a value that is not understood |

```oir
@Search:30 prog.file {
  fn values() {
    let first = {
      do log(1)
      do orders[0]?.buyer
    }
    let names = orders.map(lambda(o) { do o.name }).filter(fn(n) { return n is t: Text })
    let one = first ?? do { return null }
    let size = (found as? List<Order>).size + -1
    let page = 0 ..< 10
    let ids = [this.id, hole("what the plugin adds")]
    let id = Order::getId
  }
}
```

`prog.project` has what the build and config files say. Those files often have passwords in
them, so nothing else of them is kept: `batches` (Hibernate loads several at a time),
`closes_sessions` (the session of Hibernate ends before the web request does),
`spring_data_rest`, `jsqlparser`, `kotlin_opens_entities true` or `false`, which is missing
if nobody knows, and `hibernate` with its version, 5, 6 or 7, for each module that uses it.
The name of the module follows, if it has a build file. `drizzle` has the version that a
package asks for, and `exposed` the one for the files in a folder, which is empty if all have the
same.

A program with jOOQ also has the tables of its files with SQL, each with the folder that it is from:
names, types and keys, and nothing else of these files.

```oir
prog.project {
  table "orders", "shop/db" {
    column "id", "bigint", not_null, identity
    column "status", "varchar(20)", not_null
    primary_key "id"
  }
}
```

```oir
prog.project {
  batches
  spring_data_rest
  jsqlparser
  kotlin_opens_entities true
  hibernate 7, "orders"
  hibernate 5, "bills"
  drizzle "web" = "0.45"
  exposed "shop/src" = "0.56"
}
```

## Going on from a file

| Step | From | To |
| --- | --- | --- |
| read | source code | `prog` |
| follow | `prog` | the dialect of the ORM |
| lower | the dialect of the ORM | `sql`, for one database |
| report | `sql` | what `ormc` prints |

- **It gives what going on in memory gives**, to the last character. This is tested for
  every recorded query, and measured on public repositories.
- **A file for one database is an error for another one.** ormc takes the database from the
  file if `--database` does not say it.
- **Statements stay as they are.** `--emit sql` writes the pieces of a file again, and the
  report shows a statement whose parts have conditions as one, with the conditions below it.
- **Nothing is written that cannot be read back**, and never a wrong condition. A function
  with too many conditions to follow has a hole, as in the report.
- **A condition with more than 1,000 steps is no use to anybody.** The file has one case in
  which the statement is sent, and `open` says that there are others. The report says "or in
  other cases". In the rare file that would take too long to read with it, the statement
  depends on `a condition that is too large to write` instead, and has a hole that says so.
  In a list of `sql.order` only the condition of the line says so.
- **Several files are one program.** `ormc shop.oir src/main/java` works as well.
- **A file that cannot be read** gives the line, the column, what was expected and what was
  found.

`ormc ir` is another name for `ormc --emit prog`.

## Why it looks like this

Three designs were worked out, one from the side of the database, one of the compiler and
one of somebody who writes a tool. Two of them were built far enough to run. One took
89,000 queries of 540 public repositories through files, and one was simple enough that a
file for C# worked the first time. The syntax is that of the second, and what it holds is
that of the first. `schema` comes from the third.

The other two also showed what not to do. A tree for SQL that all ORMs share turned out to
be one tree for each of them under one name. And a condition without the value it is about
gives statements that are never sent.

What was open and is decided now:

- **The types in Rust stay what they are.** A dialect reads and writes them. There is no
  second IR next to them, no plugins, and nothing generated.
- **A line stands in front**, also in a value. Behind it, `x@14` fails as soon as a function
  is inside, since the lines in there depend on one that comes later. In a chain it stands in
  front of the part, because that is where it stands in the code.
- **`else` has the line of its `if`** if it says no other, and so do `catch` and `finally`.
- **One statement for up to four cases each, and one for all if there are more.** Names such as
  `o1_0` are given after the choice, so conditions on pieces could describe statements that
  are never sent. That is why ormc tries the cases before it writes them as one, see
  [Many forms](decisions.md#many-forms).
- **The database stands in the statement** and not at the top, so each can be taken into
  another file as it is.
- **Conditions with numbers count up through the file.** None is replaced later, so a line
  can be read alone.
- **Facts have names.** A build file is not in the file, and neither is the version of a
  library: only what ormc made of it.

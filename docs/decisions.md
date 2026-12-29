# Decisions

Made in December 2026, before the first line of the compiler.

## What real queries look like

The first 300 code search results on GitHub for `JPAQueryFactory` in Java and in
Kotlin gave 522 public repositories. A script with regular expressions found
9,094 methods that build and run a query, 8,671 of them outside tests.

From those, 120 were drawn at random, 60 per language and at most one per
repository, and read one by one together with every helper they call. 119 were
QueryDSL queries.

| To know the whole query, one has to read | methods |
| --- | --- |
| only the method | 78 (66%) |
| also its class | 31 (26%) |
| also another file | 9 (8%) |
| also a library | 1 |

- 42 of 119 (35%) change shape with a condition. The most seen was 11
  independent conditions, which is 2,048 different statements.
- 7 build the query in a loop.
- 11 have a part that no static reader can know, mostly the sort order of a request.

The reading was done by language models. A second, stronger one read 24 of the
120 again. It agreed on how far one has to read in all 24 cases and on the number
of conditions in 21. The sample is small and leans towards student and hobby
projects, so the numbers say what to build first, not how often ormc is right.

## Source files, not class files

Class files have real advantages. Every call names its exact target, and Kotlin's
`?.let`, `takeIf` and `apply` are inlined into plain branches. They also need a
build, and they say nothing about Go, Python or JavaScript.

Whether source is enough was measured:

- In 118 of the 119 queries, names, imports and field types were judged enough to
  find every callee. The exception is a base repository with a generic entity.
- tree-sitter parsed 2,980 files with 9,094 query methods. An error touched one
  method. The two Kotlin grammars did equally well, so ormc uses the more common
  one, `tree-sitter-kotlin-ng`.
- The Kotlin functions to know are few. `?:` is in 18% of the Kotlin methods,
  `map` in 13%, `let` in 8%, `when` in 3%, and every other one in 4% or less.

Class files may return as an extra source for entities that live in a dependency.

## Two small IRs of our own

About forty existing representations were compared with what ormc needs. None fits.

**Program IR.** Joern's code property graph, Jimple, WALA and Kotlin's IR need a
JVM. LLVM IR has lost the method chains by the time it exists, and MLIR would
still leave every operation to be designed, on top of a large native dependency.
The closest is the IL of Semgrep, in OCaml. What ormc takes from them:

- structured `if` and loops instead of jumps, so that a condition stays next to
  what it controls (Semgrep IL, MLIR regions)
- closures as values (Infer Textual)
- a node for what is not understood, with a reason (Semgrep, Joern)
- a source position on every node (MLIR)

**Query IR.** Calcite, Substrait, DataFusion, sqlparser, SeaQuery and others
describe one finished query. None can say "this condition is only there if `name`
is set", "this part is unknown because ..." or "this came from line 21". What ormc
takes from them:

- two levels, entities and associations first, tables and joins after (Hibernate)
- the shape of SQL clauses instead of relational algebra, so that the output
  resembles what the ORM writes
- a guard on every fragment, over named conditions that fragments share. Variants
  are expanded only for output, and combinations that contradict each other never
  appear (conditional tables from database theory)

Hibernate is the reference for what the SQL has to mean. It runs on the examples of
this repository in CI, never on the code ormc reads.

## One way to write them down

There are still two IRs, and one query IR for each ORM. [.oir](oir.md) is how they are
written and read. It started as output for people, and three things in ormc searched that
text, so nobody could change it.

- **It is exact.** Going on from a file gives the same report as going on in memory. Every
  recorded query is tested like that, in a new thread, since conditions have numbers that
  each thread gives on its own.
- **Dialects come one at a time**, first those that somebody outside can use: the program
  for another language, and statements for another ORM. The queries of an ORM would mostly
  help to test ormc itself.
- **Text of build files stays out.** ormc kept it in memory and looked for a few words in it.
  Now it keeps the answers.

## One interpreter for all ORMs

Following branches, loops, functions and objects is the same work whatever the ORM is,
so `eval.rs` does it and knows none. It asks a `Library` for what has no source: what
a call on a query means, which names stand for parts of one, what happens to a part
that is given away. A library brings values of its own and turns what it has built into
statements itself, so an ORM that writes SQL in another way does not have to fit into
the query IR of Hibernate. Functions of a language that its ORMs share have their own
file, such as `jvm.rs`.

## Passes inside of Hibernate

A query goes through passes like in any compiler: it is read into an IR of entities with
open conditions, one answer is chosen for every condition, `lower.rs` turns the rest into
a tree of SQL, and only then text is written. What databases spell differently is in one
`Dialect` for each.

At first the text was put together right away. The step to a tree was made with the
output for 25,000 queries as the test, and it found a mistake that no example had: a
condition with `or` in `on` stood without parentheses.

The tree and the dialects are those of Hibernate and not of ormc. For the same database
Hibernate writes `fetch first ? rows only` and GORM `LIMIT ?`, and most conditions of GORM
are pieces of text that no tree would hold.

## The first gate

Before going further, one number had to be good enough: how many queries of public
projects ormc understands. If it had been low, the plan was to run repository methods
on a fake connection instead.

The first measurement gave 7,387 of 10,463 queries (71%) in 477 repositories without
an unknown part, or 66% if every repository counts the same. Most of what is missing
are calls of the library that nobody has described yet, such as `CaseBuilder` and
`Projections.bean`, and not limits of the approach. So it goes on.

The same 522 repositories led to the design, so the number is no proof for others.

Understanding is not being right, so 40 of the understood queries, at most one per
repository, were compared with their source by a second reader. 37 were right. The
three others looked complete and were not: a count of a projection, and twice a list of
conditions from elsewhere that became a single `?`. Since then a plain value where a
condition or an order belongs counts as not understood.

With those fixed and the library described further, 8,669 of 10,489 queries (83%) are
understood, or 78% if every repository counts the same. These are the repositories
that the work was based on, so expect less from others.

That number left out four large repositories in which ormc did not finish. Now that it
does, they count as well, and they are harder than most: 9,175 of 11,954 queries (77%)
are understood. If every repository counts the same it is still 78%. Of the query
methods that the script with regular expressions had found, ormc reports a query for
99%.

Join tables and inheritance brought it to 9,711 of 11,954 (81%).

A second check took 40 queries from repositories that the first one had not seen, half
of them with conditions. 38 were right. The two others had the right parts in the wrong
cases: a condition was lost when one place is reached twice, and with many conditions a
combination was shown that no input can cause.

Spring Data doubled what there is to understand: the same repositories have about 12,000
methods whose name is a query and 3,200 with JPQL. With them it is 20,557 of 24,277
queries (85%). What is left is mostly an order that a request asks for, which nobody
can know from the source.

A third check took 40 queries of Spring Data. 35 were right. None of the five others had
to do with names or JPQL: three used another entity of the same name in the same
repository, one had the name of a column in a constant, and one delete left out the
statements for the join tables. Entities are now found by package and import like the
language does it, which changed 1,600 statements in the 522 repositories.

## Queries of an entity manager

An entity manager takes a text, a criteria query, or the name of a query. Spring's
specifications are functions that give a condition for a criteria query. All of them
end in the query IR that QueryDSL uses, so there is one place that writes SQL.

- **A text keeps its pieces.** Code often puts a query together with `+` or a
  `StringBuilder`, and some pieces are only there under a condition. A piece keeps its
  condition, and the text is read as JPQL once for each case. A piece that is only known
  when the code runs makes a JPQL query unknown, since it could be anything. In SQL only
  the place of the piece is unknown.
- **A specification is evaluated where it is used**, with the root of that query, because
  the same one can be part of several queries.
- **Code without source may change what it gets.** A `StringBuilder` or a query that is
  passed to such code gets a hole.

## What only running can tell

Some of the SQL looked like a matter of prediction: the order a request asks for, what
`save` sends, associations that are loaded later. A survey of 37 sources, each checked by
a second reader, and a count in the 522 public repositories say otherwise for most of it.

- **Fixed rules come first.** `save`, updates at the flush, pages of native queries and
  associations with `EAGER` follow from the source and a few yes-or-no questions, such as
  whether an object is new. Those become conditions, as everywhere else.
- **An unknown value can still be bounded.** Of 70 methods with an order from outside, the
  callers settle it for 34. Elsewhere Spring allows only properties of the entity. A
  bounded value gets a named place in the statement and does not count as understood.
- **No guesses in the SQL.** The order that is most common in other repositories is right
  for 17% of the queries, and for 57% within the same repository. A guess like that next
  to statements that are certain would make all of them doubtful.
- **What really ran can help, if it is there.** SQL from a log could fill a hole with
  "seen", as an option. A file with source code has to stay enough.

## The order that callers ask for

A repository method with a `Pageable` had a hole for its order, and that was the most
common hole of all. `orders.rs` goes back from the parameter to the calls of the method.

- **It goes backwards from the parameter** and does not follow the program from its start.
  Only the few values that can end up in the order matter, so it needs no conditions and
  adds no time worth measuring.
- **All that could be a call counts.** The type of the variable decides whether a call by
  that name is meant. If the source does not say it, the order stays open. So do a request,
  a method that is passed on as a value, and an overload.
- **Each order is a case with a name**, such as `the order asked for == placedAt desc`.
  With more than eight of them it is one hole again.

- **A value that is made from itself stays open**, as in `sort = sort.descending()`.
- **A request has a default.** A method that answers requests gets the order of the
  request, which stays a hole, or without one the order in `@PageableDefault` or
  `@SortDefault`, which is known. The hole says what can be asked for, since Spring only
  allows properties of the entity. It counts as not understood all the same.

It settled the order of 357 of the 1,190 queries that had this hole. Nothing that was
understood before was lost, and 87% of all queries are understood.

A second reader compared 30 of them with their callers, and all were right. Looking for
code that could fool it, they found some that did, and one query it was wrong about: with
Spring Data REST on the class path, requests reach the repository without any code. So
build files are read as well now. In 19 of the repositories they name it, which made 37
orders open again.

## What is loaded at once

About one in five to-one associations of the 522 repositories is `EAGER`, mostly because
that is the default. A query does not join it, so Hibernate loads it right after the query.
What that looks like was not taken from a manual, but asked: `tests/hibernate/loads` has
rows for 143 queries, and a recording of its own.

- **A load is no query.** It joins what the loaded entity wants at once, and what that
  wants, until an association comes again or, for MySQL, until two in a row. One list is
  joined and no second one. What is missing then is loaded next, so the loads of a query
  are followed until nothing new comes.
- **How often is said in words.** It depends on the rows: how many keys are different, and
  which are in the session already. "For each distinct `orders.buyer_id`" is true for all
  of them, and a number would be a guess.
- **`LAZY` is not always later.** The side of a one-to-one without the key cannot know
  whether there is another one, so it asks. For an object of a final class there is no
  stand-in, so it is loaded as well. In 74 of the 223 repositories with entities in Kotlin
  nothing opens their classes, so every one of them is final. The plugin for JPA does it
  only from Kotlin 2.3.20 on, so the version counts. In 14 more the build files do not
  give it, which leaves a hole.
- **Batches have two forms.** With `@BatchSize` or the setting for all, several keys go
  into one statement, but the last one that is left alone gets the plain form. 18 of 89
  repositories with a config file turn it on, so config files are read as well. They often
  have passwords in them, so only the answer is kept, and never their text.
- **An entity graph turns the rest off.** What `@EntityGraph` does not name is loaded later
  even if it is `EAGER`, unless the graph has the type `LOAD`.
- **`mappedBy` has no batches** for a one-to-one, and one row after the other is asked for,
  unless its key is the id of the other entity as well.

In the 522 repositories 2,443 of 27,195 queries got something that follows them. For about
475 of them there is only something because the classes of Kotlin are final. 154 queries that
were understood have a hole now, most of them for a formula, for one kind of inheritance, or
because nobody knows whether a class is open. Without the tests, 86.0% of the queries are
understood, after 86.6%. The new ones were silent before.

Twelve of them, drawn at random with at most one per repository, were compared with their
source, and all were right. One of them has a hole. The one who wrote the code did it, so it
says less than the check of another reader.

The rows also brought mistakes to light in what a query fetches itself, since the recording
before had no required association, no order of a collection and no graph next to `@Query`.
Fixing them changed 1,128 statements in 582 queries, two thirds of them for the key of a
required association that Hibernate selects as well. Ten were compared with their source, and
all were right.

## A table instead of examples

Mistakes in what Hibernate sends came to light one at a time, each time somebody asked it
something new. So `tests/hibernate` has a table now: 15 kinds of associations, from one that
is always there to one whose key refers to another column, in select, fetch, where, order by,
is null, group by, count and pages. A script wrote the 1,205 queries, and Hibernate takes
every one of them. Of the first 583, ormc had 128 wrong without a word and 95 as a hole. Now
all are the same, for both databases.

- **Who writes the query decides as well.** JPQL goes along a join of the same association
  that is there already. A path of the criteria API does not go along a left join of the code,
  and neither do the queries that Spring makes from names. QueryDSL makes a left join of its
  own for an order, unless the path is in the query by then.
- **A page of a fetched list is cut in memory.** The statement has no limit, so it is known in
  full and no hole. But it is what a reviewer wants to see, so there is a note.
- **An inner join can be missing too.** If the mapping says that there always is one and the
  query does not use it, Hibernate leaves it out.

It changed 1,161 statements in 543 queries of the 522 repositories. 535 of them only had the
wrong kind of join, and 127 had a limit that is never sent. Twelve were compared with their
source, and all were right. 71 queries cut a page in memory. Without the tests, 86.3% of the
queries are understood, after 86.0%.

An independent reader compared 28 random queries with what they load, and 25 were right. The
reader also wrote about 110 entities to look for more, and found an element that brings its
owner along, numbers of aliases, and queries that were not reported at all because the file
imports `jakarta.persistence.*`. All of that is fixed or gives a hole.

## Calls without a query

`save`, `findById` and `delete` are as common as queries, and nothing in the source says what
they send. It follows from the mapping and from the object.

- **Equal ones are shown once.** There is no declaration, and what a call sends depends on the
  code around it. But most calls of a method send the same, and hundreds of `findById` would
  hide the queries. So they stand together behind the queries, with their places. In one project
  the report has a third less lines.
- **The object is followed, not the call.** `new Cart()` is new, what a query gave has a row,
  and in one transaction it is in the session. The code also says what the object holds: a cart
  without items needs no insert for them. This is only believed if all code that had the
  object was followed. In the first version a list that something unknown fills looked empty.
- **One condition is enough.** Whether the object is new changes everything, so it is a
  condition. Whether something changed, or how many items there are, stands in the words
  before a statement, like the loads. Whether the session has the object only takes statements
  away, and it would be a condition at every `findById`. So the report says that once.
- **New is what Spring takes for new.** An id that the code gives means that there may be a
  row, so `save` looks for it first. A version that is null says no, and `Persistable` answers
  for itself.
- **A merge is a load, and a delete can be one too.** `save` of a detached object joins
  what it cascades to. `delete` of one finds it, merges each of its items and then deletes them
  one by one.
- **Annotations of a class above do not always count.** `@SQLRestriction`, `@SQLDelete` and
  `@DynamicUpdate` on a `@MappedSuperclass` do nothing in 6.6. ormc had put such a restriction
  into every query.
- **A look at the text comes first.** Most functions have no such call, so they are not
  followed for it, and what was followed before is followed as before. If a function gets too
  large with the calls, it is followed again without them, so no query is lost.
- **A delete by name is no bulk delete.** `deleteByOwner(owner)` loads the rows and deletes them
  one by one. ormc had only printed the select, since the recording took everything back.
- **What nobody saves gets a note.** The end of the transaction writes it, and that is not
  followed yet. A report that says nothing there would look complete.
- **A table again.** Every kind of entity, call and state is compared in both directions: what
  Hibernate sends has to be printed, and what is printed has to be sent in one of the states, or
  in all of them if there is no condition. 885 of 1,120 calls were right at once. Most of the
  others had a few common reasons that no single example had shown.

In the 522 repositories it takes 12% more time than without the calls. No place in main code has
lost its query. An independent reader compared 30 random calls and found 24 right. The six others
were an id of two columns, a missing insert, a subclass, an alias, a condition in a helper and a
primitive id. The reader also wrote a service with 44 functions, and it is in the recording now.

After those were fixed, a second reader took 35 others and found 28 right. The recording could
not have shown most of the mistakes, since its code was too plain. What they taught:

- **An object that is only made if there is none is one of two.** After
  `if (box == null) box = new Box()` ormc only knew the new one, so the usual case was lost.
  Queries had the same mistake.
- **A merge passes over a list that nobody has read.** `delete` of a cart from an earlier session
  looks for each item only if the items were loaded there. The recording always had them loaded.
- **An embedded value belongs to its object.** A change in it is written with the row. An
  empty one is the same as none, so a getter that makes one changes nothing.
- **An id that cannot be null is new at 0.** In Kotlin and with `long` in Java, `== null` is a
  condition that never holds.
- **Two columns are one id.** Items that leave a list are found by both of them.

One more gap came to light when ormc stopped searching in printed code. A change that nobody
saves only had a note if the function also had a call such as `findById`. After
`findByEmail(email)`, or a function of another service, there was nothing. About 670 more
functions have that note now. Those in a transaction that only reads have none, since
Hibernate writes nothing there.

## SQLAlchemy

SQLAlchemy has its own query values, expression tree and SQL tree, and shares only the
interpreter with Hibernate. The two have little in common once a query exists:
SQLAlchemy names every column of an old-style query, adds parentheses by the precedence
of an operator, and finds tables on its own that nobody joined.

- **A query never changes.** Each call gives a new one that shares its clauses with the
  old one, like in SQLAlchemy. If two branches of the code end in different queries, they
  become one whose clauses have conditions. The passes after that see one case at a time.
- **What Python does is apart from what SQLAlchemy does**, in `src/python.rs`, so that an
  interpreter for Django can use it.
- **The real library decides, not its manual.** Besides the functions of the shop, 287
  single queries are recorded, since most of the rules are about small things: when a
  label gets a number, or which operator needs parentheses.
- **Python has a say in conditions.** `a == 1 and b == 2` looks like both and is only the
  first one, since Python asks the first for its truth and SQLAlchemy says no.
  ormc prints what is sent, not what was meant.
- **Python has no types to rely on.** A name that leads to nothing in the program may be
  a value or a column. If it looks like a column of a class, as `models.Order.total` does,
  it is a hole and not a `?`.
- **What waits keeps its condition.** A session writes a change with the next query or the
  commit. If only one branch has that query, the change is written there and still waits
  in the other one. So a flush takes away only what it has written, under its condition.
- **There are bounds.** Some functions have so many conditions that working them out would
  take minutes. They are reported as having too many conditions to follow.

The first measurement of 288 repositories gave 26,747 of 32,641 queries (82%), without the
largest one, in which ormc did not finish. Now it does, and 40,307 of 46,805 queries (86%)
are understood, or 80% if every repository counts the same. Without the largest one it is
30,517 of 35,467, which is 86% as well. Of the 11,800 functions that a script had found to
have a query, ormc reports one for 95%. The repositories were collected with the same
searches as for the Python frontend, but later, so they are not all the same ones.

What is left is mostly code that decides when it runs: a class or a table that is given as
a value, values that are set in a loop over the fields of a request, SQL that is put
together as text, and models that are read from the database.

Of the understood queries, 20 were drawn at random and compared with their source, at most
one per repository and half of them with conditions. 17 were right. One had the
wrong half of an `and`, one took the columns of a model from the database for values, and
one had a condition that left out the test of the loop it came from. The number is from
before these were fixed. The check also showed that two runs could print the arguments of
a call in another order, which they no longer do.

Another reader took 24 queries that nobody had looked at, and 22 were right. More came to
light next to the sample: a flush in one branch took the change of another one with it, so
an `UPDATE` was missing without a word. The recording had not shown it, since it only had
the statements of each function and not when they are sent. Now 66 functions are recorded
for each answer to their questions.

With what a session does behind the scenes, 1,206 queries in 77 of the 288 repositories
got a new or another `INSERT`, `UPDATE` or `DELETE`. Of all queries, 40,628 of 47,462 are
understood. That is 85.6% after 86.1%, since some of the new ones are holes that nobody saw
before. Ten of the changed statements, drawn at random, were compared with their source. All
ten were right, but two of them left out conditions: `continue` did not end the round of a
loop whose values are known. That is fixed. The condition of a third one was too long to
check by hand.

## GORM

GORM has no query language. A chain of calls changes a `*gorm.DB`, and the text comes
out of what it holds in the end. So GORM is a `Library` of its own, and shares neither the
query IR nor the tree of SQL with Hibernate.

- **The IR is the list of calls.** Each has its condition and its line. The last pass
  does with them what GORM does, function by function after its source, because the order
  of the calls decides what the text looks like.
- **A `*gorm.DB` is shared.** `query.Where(...)` changes `query` if it is already part of
  a chain, and makes a new one if it is not. The IR keeps for every value whether it copies,
  so a condition that leaks into the next query comes out like in GORM, and needs no
  rule.
- **Text stays text.** GORM looks into a condition for `AND`, `OR`, `?` and `@`, and for
  nothing else, and so does ormc.
- **An error is one question.** A function that calls five others can fail in five ways,
  and its caller only asks whether it did. With all the ways most functions had too many
  conditions.
- **Go itself is apart.** `golang.rs` has values that start as zero, pointers,
  errors, maps and `fmt.Sprintf`, and knows no ORM.

What GORM does was asked from GORM and not remembered: `tests/gorm` records it on a
connection that answers every query with one row or with none.

The first 300 code search results for `"gorm.io/gorm"` in Go gave 249 repositories, and
248 could be fetched. The first measurement understood 84% of the queries. Later it was
50,782 of 57,246 (89%), but the number hid something: it only counts queries that ormc
reports. A script with regular expressions looked for functions that send something, and
ormc reported nothing at all for 12% of them. Most of what was missing stood after a
condition that ormc took for impossible, such as `ctx.Err() == nil`, a variable of a
package that is set somewhere else, or `old, _ := find(name)`, or in a function that is
given to another one.

Of 20 understood queries from repositories without an earlier check, read by the same
model that wrote the code, 19 were right. Then another reader checked 26 and wrote 133
small functions to break it. 22 of the 26 were right, and the 4 others had lost
statements without a word. So the rule became stricter:

- **Nothing is impossible without proof.** A key is only zero if nothing could have set it,
  and "nothing is sent" needs a key that is zero. A function that is not followed may
  have changed everything that it gets by its address, unless it only reads it.
- **A round starts with what the round before may have left**, in variables, maps and
  fields. `if first` and `if seen[key]` have two answers in a loop.
- **A structure is copied** where Go copies it, and is the same one behind a pointer.
- **What is known of a row depends on where it is from.** A row of a query has a key and
  the associations that were loaded, a new one has a key after `Create`, and one from
  outside can have anything.

With that it finds 85,593 queries and understands 74,902 of them (87.5%), or 81.5% if
every repository counts the same. 8,680 of them are in one repository that did not finish
before. The script finds nothing for 1.7% of the functions. The most common reasons left
are functions with too many conditions, which are in few and large repositories, text that
is only known when the code runs, and types and tables that depend on the caller.

As with Hibernate, these are the repositories that the work was based on.

Of ten queries that these changes had changed, 7 were right. The 3 others showed a case that
cannot be, because of a text that was asked for as a whole, a pointer to a pointer, and
the key after `FirstOrCreate`. The number is from before the fix.

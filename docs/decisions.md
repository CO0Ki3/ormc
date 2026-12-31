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

## Many conditions

Two questions are easy to mix up: whether a statement is sent, and what is in it. ormc used
to count both, and with more than eight conditions it showed two cases and "and more". That
was the end of 48,000 of 249,000 places in public repositories.

- **Only what changes the statement gives more statements.** The condition of each part is
  made simpler with what is known once the statement is sent. What is left of its questions
  are those that can change it. Of the 48,000 places 3,600 have more than eight of them.
- **A long condition is cut, and never wrong.** The report gives what always has to be so,
  and how many conditions there are besides. The longest line had six million characters
  before that. The `.oir` file has all of it.
- **Too large is one case, not none.** If nobody could use the whole condition, there is one
  case in which the statement is sent for sure, and "or in other cases".

## Many forms

A search with ten filters has 1,024 forms. ormc shows it as one statement, in which each
part has its condition. An ORM does not have such a statement: it writes one for given
answers, and gives names such as `o1_0` only then. So `src/oir/parts.rs` makes it from
outside.

- **It lays statements for some answers over each other.** Each is cut into clauses, and
  those into the parts of their lists. All parts go into one order that fits every one of
  the statements.
- **A condition is found, not made up.** The conditions are those in the query. A part gets
  the one that holds exactly for the statements that have the part, or a few of them
  together.
- **All cases are tried.** Then the statement is right, and not only likely. With up to
  2,048 cases that is possible, which is so for 7,538 of 8,346 such statements in public
  repositories.
- **With more cases it is tested, and says so.** Every two conditions, the edges of every
  part, and 1,500 answers by chance. What differs is learned from, and then it starts again.
  The report has a note, since that is no proof. Ten million other answers gave no wrong
  statement where all cases were tried. Of the 808 others, three were wrong for 6 answers.
- **If nothing fits, nothing is shown.** The report has two cases and "and more" then. The
  first version tested 64 answers by chance and was wrong for one in 200 others, because
  what needs three conditions at once hardly ever happens by chance.
- **Up to four forms stay a list.** Whole statements are easier to read and to copy.

## What a loop adds

A loop that adds one condition for each word is known but for how often it does. That was the
most common hole for Java and Kotlin.

- **The statement is that of one round, with a comment for the others**:
  `where i1_0.name like ? /* or the same for others of words */`. A database takes it as it
  is. Brackets that only two rounds need are there already.
- **Without a round there is nothing.** `the loop at line 12 runs` is a condition like any
  other.
- **It has to be the same.** If a round can add another condition than the one before, or
  another loop is around it, or it has a query of its own, whose tables get new names in
  every round, it stays a hole. Other values are no difference.
- **What a loop puts into a list of values** is one more value, as in `in (?)`.

Hibernate was asked for 17 shapes of such loops with none to three rounds, and
`tests/hibernate/expected.loops.*.sql` has its answers. They showed something else as well:
it keeps brackets that change nothing, such as those of `a and (b and c)` from QueryDSL, and
all of JPQL. ormc left them out until then.

## Unknown values that are null

`if (cart == null) { carts.save(new Cart()); }` sends something even if nobody knows what
`cart` is. ormc for Java and Kotlin took unknown values for ones that are never null, so
the `save` was missing without a word.

- **Asking everywhere costs more than it gives.** Each question makes all later ones harder,
  and in large programs whole functions became too much to follow.
- **So it is asked afterwards.** All functions are followed as before. Those in which the
  question came up are followed again with it, after all others: which question a run asks
  first decides how hard the rest is, so even a try that is thrown away would change what
  comes behind it.
- **Only more is taken.** The new result counts if it has every line that the old one has,
  and another one or another statement. Then nothing can get lost by it.

In 522 public repositories that gave 4 lines that send something in the report and 5 with
`--order`, and none is gone.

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
- **What nobody saves is written all the same.** At first it only had a note. Now it has its
  statements, see below.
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

## When a change is written

A change of an object that nobody saves is written by a flush: at the end of the transaction, or
before a query that needs the table. Most rules about that are not what one would guess, so a
service with 229 functions is recorded with the line of the code that sends each statement. What
the recording taught:

- **The order is not the one of the code.** A flush sends all inserts, then the updates in the
  order in which the objects were loaded, then the rows of collections, and the deletes last. What
  has left a list is deleted after what the code deletes.
- **Some inserts cannot wait.** If the database gives the id with the insert, it is sent at once,
  and all inserts that wait go before it.
- **A query writes everything or nothing.** If one table of the query is among those that would
  change, all that waits is written, also for other tables. A query in SQL always does that, since
  nobody looks at its text. `findById` never does.
- **A query on another table is not without effect.** Hibernate looks for new objects in lists
  first, and those get their ids. With `IDENTITY` that is the insert itself, long before the rest.
- **A flush in a loop writes the round before.** The code in a loop is followed once, so a query
  above the change has what the round before has left, from the second round on.
- **A merge makes copies.** A new object in the list of a loaded one is stored itself by a flush,
  but `save` of the loaded one stores a copy. What the code changes in the new object after that
  is lost.
- **A merge empties what the object does not have.** `save` of an object that the code has made
  with the id of a row takes its lists for the truth. An empty list and none are the same: the
  stored children of `orphanRemoval` are deleted, also without a cascade, and so are the rows of
  element collections and join tables. `= new ArrayList<>()` in the class is enough for that.
- **Several objects are one transaction.** `saveAll` and `deleteAll` go through their objects one by
  one, but all updates and deletes wait for the end, also if nobody else has opened a transaction.
- **Collections wait for everything else.** What a query leaves out is loaded in two steps: single
  objects at once, with all that they lead to, and then the collections, the last one first.
- **A collection can change its owner.** If the entity has a version and the rows of the collection
  are its own, there is an update with nothing but the version.
- **An error decides too.** After an unchecked one nothing is written. A checked one does not stop
  the commit, unless `rollbackFor` says so. If the code catches the error of another method with a
  transaction, or of a repository, the transaction is lost all the same. That depends on where the
  error comes from, so it is a note.
- **Only a call from outside counts.** A method that calls one of its own class passes by the
  proxy of Spring, and `REQUIRES_NEW` does nothing.
- **A transaction that only reads still sends something.** `save` of a new object with `IDENTITY`
  sends its insert. ormc prints it, and what the database says to that is not recorded. All else
  waits for a flush that never comes. A `flush()` of the code writes new and deleted objects, but
  no changes of those that were loaded. A method that reads and is called in a transaction that
  writes has nothing special, and the other way round everything is lost.

A change is told where it is written, and by one function only. If a function with a transaction
of its own both loads and changes an object, its own report has that, and those that call it do
not. Working out what waits has a budget of its own. If that is used up there is a hole, and the
calls stay as they were.

A function without a transaction takes part in the one of its caller. So ormc looks for the
functions that change something through their names first: whoever loads an object, through any
number of other functions, and changes it or gives it to somebody who does.

In the 522 repositories 3,710 functions have such statements, at 4,179 places. 95 of these have a
part that is not understood, and 146 more have such a part in their condition. Before, there were
2,931 notes. 188 of them had nothing instead: another function tells it, or the note was wrong, as
for a list that the mapping does not write. The report has 7% more lines and takes 10% more
instructions. 25 places send something in a transaction that only reads, and 14 functions call
one whose changes are lost like that.

What waits is worked out next to the code. If there are too many conditions for both, the function
is followed once more without that, so no call is lost that was known before.

Of 36 places drawn at random, at most one per repository in each draw, 35 had what their source
says. In the other one an update stood twice, since a list of loaded objects was saved as a
whole. The one who wrote the code compared them, so it says less than the check of another
reader. Small services written for this found more: `Account::close` as a function, `map` over
rows, a list that a loop fills, and a field that has the name of what it is made from.

## The order of a function

Two readers said that a list of everything a service method sends, in order, would help most in a
review. The report did not change for that:

- **It is a report of its own.** The usual one says which statements there are, and shows equal
  ones once. The list says when, so it repeats them for every function. In one report, people who
  only want the queries would have to look for them. So there is `ormc --order`, and it only
  costs time if somebody asks for it.
- **One list for each start.** A function with a transaction has a list, and one that no other
  function calls. What they call is in there, so all others have none. A function that does nothing
  but call one of these has none either.
- **Each line has the place that causes it.** An update at the end of the transaction has the line
  that changes the object, which is where a reader wants to go. When it is sent is said by the
  line above: `at the end of the transaction`, `before this query`. Loops and transactions are
  blocks like that.
- **Lines are short.** The columns of a select are left out, and a query with more than two forms
  shows one of them and says how many there are. Those are in the usual report.
- **Conditions say only what is new.** A line does not repeat the condition of the block around it.
  After an error nothing is sent, and the head of the report says that once instead of every line.
- **What is missing is said.** A method that several classes have is followed in each of them, with
  the class as a condition, if there are no more than three. Otherwise it is a hole, and so is a
  method of a repository that ormc does not know, and the end of what could be followed.
- **What an association loads when the code reads it is not there yet**, and the head says so. In
  the recording these are 38 of 872 statements.

Random lists found more mistakes than random places of the usual report, since a list shows what is
missing. Of 34 lists 27 were right. An independent reader took 36 others, and 31 of them were. Of the
last 12, after that was fixed, 9 were. Some of the mistakes were older than the lists, and nobody had
seen them:

- **A repository can have functions of its own.** `findById(id)` in a `default` method, or in a
  function in Kotlin that extends the repository, was not followed. Services that only use
  `getOrThrow(id)` had no list and no note.
- **Not only a repository gives objects.** What JPQL, SQL or criteria of the code find is in the
  session as well, and so is what a query in another class gives.
- **Two interfaces can have the same name.** The class that implements one is not that of the other.
- **A value can have an effect.** `return ++count;` changes the object, and so does a call inside of
  `a() | b()`, which ormc does not work out. Both were dropped with the value. A script then tried 187
  forms of code in Java and Kotlin, with a change in each of them.
- **A function for unknown code does not have to run.** `names.ifEmpty { throw ... }` was taken for
  an error in any case, and after an error nothing is written.
- **Conditions that are cut look the same.** A long one keeps its start and what is different in it.
- **The text of an error can ask the database**, as in `throw new Missing(carts.findById(id)...)`.

In the 522 repositories 40,035 functions have a list, 26,503 of them with a transaction. Half of
the lists have at most three lines, and nine of ten at most 16. In 4,180 of them something is not
understood, mostly since a function has too much to follow. A list can only take the place of
another one if it has all of its lines. The lists take 78% more instructions than the usual
report.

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

## Drizzle

Drizzle is close to SQL: code puts pieces together, and the library adds quotes, commas and
parameters. Its IR in `drizzle/query.rs` is therefore a tree of such pieces, and a query is
the list of what was added to it, each with its condition. An entity or a path between
entities, on which the IR of Hibernate is built, has no counterpart here.

- **The table knows the database.** `pgTable`, `mysqlTable` and `sqliteTable` decide how a
  query is written, whatever `--database` says. SQL without a table takes the database of
  the file with tables that is nearest.
- **What JavaScript does is apart.** `javascript.rs` knows arrays, objects, promises and
  how imports find their file. Nothing in it knows Drizzle, so that Prisma and TypeORM can
  use it. An import such as `@/db/schema` is found by the end of its path, since the
  settings that give `@` a meaning can be anywhere.
- **Null and undefined are two questions.** `eq(column, null)` is a condition, and `undefined`
  in `and(...)` or in `set({...})` is nothing at all.
- **A list of unknown length is `$1, ...`.** The tests run with lists of one and of two
  elements and compare both.
- **Code outside of functions counts.** Many scripts and route files send their queries from
  there or from callbacks. Each statement at the top of a file, and each callback, is
  followed with steps of its own, so one long file does not use up those of the next query.

Some things are taken for granted, since nothing in the source says them. A value without a
type is there when a row is inserted or updated. The names of columns follow the nearest
call of `drizzle()` with a setting for `casing`.

In the 293 repositories that take less than four minutes each, 309,262 queries outside of tests
are found and 91% of them are understood, or 90% if every repository counts the same. What
is left is mostly functions that are too large, tables that are not among the files, and
objects from a request of which nobody knows the members.

The number says nothing about queries that are not reported at all, and most mistakes were of
that kind: something that was not followed was taken for something that does not happen. A
second reader wrote 191 functions with every such case that came to mind. ormc was wrong about
45 of them. Now it is right about 175, and reports a hole for the other 16. A script with
regular expressions looks for calls such as `db.select(` in the public repositories, and what
has no query at its line is read by hand. That found more:

- a singleton whose field starts with null, for which every check said that there is no
  database,
- a helper in a file without queries that gets a function with a query in it, which was given
  up after a few steps,
- `ids.split(',').map(Number)`, of which the length was never 4 or more,
- `ids.filter(isNew)` and `ids.filter(isOld)`, which had the same name in conditions, so that
  one could not be empty if the other was not,
- `all = [...all, one]` in a loop, after which the list was still empty,
- `db.batch(queries)` with a list that a loop has made,
- two `new Set()`, which had the same name as well,
- `onDone: () => { ok = true; }`, given to code without source inside of an object.

Of 159,000 such calls 94.9% have a query. 3.7% more are in files with a function that
ormc says it gave up, and 1.3% are missing. Of 15 drawn at random before the
last fixes, 5 were parts of another query and 10 were missing, mostly deep in large projects.

Most of these were found by reading only one file: what is missing even there has a cause that
is small enough to see. Some had also given wrong conditions, such as a `delete` without one.
**A name in a condition has to stand for one thing.** Two different things with one name cost
more than one thing with two names: the first loses a statement, and the second only lists one
too many.

- **What unknown code gets, it can change.** A list that goes to a function without source is
  not empty any more, and an object can have other members. What is known to only read, such
  as `console.log`, is left out.
- **What a round leaves in a list is there once or more**, and that the round got that far is no
  question of a query in it any more. Otherwise its rows would only be there under a condition,
  and without that an `insert` without rows would be left.
- **An object that everybody uses starts as nobody left it.** `new App()` outside of functions
  has null in a field, but when a function runs, somebody has called `app.start()`.

### A SQL parser as a reader

Tests compare with what real ORMs send, and public repositories only show what changes. Neither
sees a statement that was always wrong. So a SQL parser reads what `--format sql` gives for all
repositories. Of 140,000 statements it could not read some 2,300, most of them for another
database than the one it was told. The others showed mistakes that nothing had said:
`like %?%` in native queries of Spring, a mixin of SQLAlchemy that was taken for a table, and
statements of Drizzle for cases in which the code has failed before.

### Time and memory

26 repositories took more than four minutes, and some of those several gigabytes. Counting
steps showed long conditions, but a profile showed other things: the closest file with a table
was searched among all files for each query, the text of all arguments was made for every call,
and a failure in a function was written down again for each call of it. Those are gone. What
was left are conditions, and there are three ideas in `guard.rs`, for every language:

- A condition and its opposite are one node of the diagram, so that saying no is free.
- Each node knows which values it asks about. Two conditions about different values can only be
  a contradiction if one of them is, and that takes no work.
- Nodes are counted, and those that nobody has are used again. A function no longer forgets the
  conditions of the one before to save memory.

What takes too long is given up, and says so. Functions inside of others share their steps, a
value with more than 1,000 cases is not known, and after 25 million steps the rest of a
program gets a quarter of what a function gets otherwise. 3.3% of the queries have a hole
because of such a limit.

293 of the 296 repositories take less than four minutes, and 282 less than one minute and one
gigabyte. Of the twelve that take longer than a minute, eight have more than 100 MB of code.

## jOOQ

jOOQ writes SQL in Java, so its IR in `jooq/query.rs` is SQL as well: fields, conditions, tables and
the clauses of a query, each with its condition. `lower.rs` does what jOOQ does while it renders, and
a `Dialect` has what the databases spell differently. The tree is not that of Hibernate, since jOOQ
turns some queries into others: in MySQL, a subquery with `limit` gets another one around it, and
`returning` becomes a second query.

- **Every rule was asked from jOOQ.** `tests/jooq` runs the real one with a connection that answers
  everything. It showed again and again that what everybody knows is wrong. `noField()` is `null` as
  a value, and is not there at all in `set`, `group by` and `order by`.
- **Tables come from three places**: the generated classes, then files with SQL, then only the name
  of the constant. The build makes the classes, so 148 of 267 repositories do not have them. A table by
  its name has no columns, so `selectFrom` is a hole then, and `select ORDERS.ID` is not.
- **A file with SQL is only read for facts.** `schema.rs` knows `create`, `alter`, `drop` and
  `rename`, and skips the rest. Rows and defaults can hold secrets, so nothing of them is kept.
- **A type decides over a cast.** PostgreSQL gets `cast(? as uuid)` and `cast(? as timestamp(6))`, but
  `?` for a number or a text. So `types.rs` knows what the code says about a type, from
  `SQLDataType.UUID` to the class of a parameter.
- **What the code calls a value is one.** For `void drop(Long id)` it does not matter that nobody
  understands what the caller gives. That is so for the parameters, variables and results that
  have a type. Everything else that is unknown could be a field or a condition, and is a hole.

### What was wrong without a word

Of the first 40 understood queries, two had `owner = (true)`. A function had thrown an error, that
case was dropped from the value, and what was left for it looked like nothing. `(true)` was in 802
lines for 60 repositories, from this, from `noField()`, and from values of unknown columns. Now a
case without a value is a hole, and what a function rules out by an error counts after its call.

That made a new mistake: 19 statements were gone. A helper ran two queries, both results were
called `the result of line 41`, and since the first one was there, the second could not be null. It is
the rule from Drizzle again: **a name in a condition has to stand for one thing.** Each result
has its own name now, and so has each question about a map. Because nobody can be sure that
there are no others, **a statement is never dropped for what the code before it says**. If that
rules out all of its cases, it is reported without it.

Other mistakes that comparing two runs, or reading what is missing, has shown:

- a function in the field of an object that nobody calls was not followed,
- `between ?, ... and ?`, since a list of unknown length went into the first `?` of a text,
- `DSL` was taken for a table in files with `import static shop.Tables.*`,
- a context that comes from a wrapper of the program: through a lambda, a method of an interface that
  can have any name, or a variable of which only the type says it. Only a context has `selectFrom`, so
  whatever has it is one,
- `map.get(key)` was null for a key that a loop had put there,
- `record.reset(ORDERS.ID)`, which takes back what was set.

The review found more, all with loops and maps:

- **A function that is given away has to run.** `prices.forEach((id, price) -> ...)` lost its queries if
  the code had made the map itself, since nobody had written what `forEach` does with one. That is now
  a rule for all methods: if nothing has run a function by the end of the call, it runs an unknown
  number of times. Only a list or an optional value that is known to be empty is left out.
- **All changes of a round count.** `all = all.and(a); all = all.and(b);` in a loop gave a statement with
  only `a`, which looked complete.
- `Query query = null;` and a loop that makes it: after the loop the variable was a plain value, and
  what `query.fetch()` sends was missing. It is a hole now.

In 267 public repositories it finds 55,400 queries outside of tests and understands 78% of them in
full, or 72% if every repository counts the same. That is less than for the other ORMs. If every
repository counts the same, the most common reason is a table that is only a name, so nobody knows
its columns: the build makes the classes, and not every repository has files with SQL instead. Next
are functions with too many conditions or too much code. By the number of queries it is a text of
SQL that many conditions decide, and four of five of those are in one repository.

### One name for two results

The review of jOOQ asked whether the other ORMs have its mistake with `the result of line 41`, and
they had it. If a helper is called twice, and the code goes on only if the first result is there, then a
statement for the case that the second one is missing was impossible, and it was not in the report.
The same went for two files with a query in the same line, for loops, for errors in Go, and for
variables that a loop changes. All of them get their name in one place now, `name_at` in `eval.rs`,
which writes `result 2 of line 41` for the second one.

More names are more questions, and code with too many of them is not followed to its end. So a
line has at most three names, and a fourth result shares the one of the third. In 249 repositories with
Go this finds about 600 more forms of statements. It gives up at about 40 places that were understood before, and
says so there.

## Exposed

Exposed writes SQL in Kotlin, so its IR in `exposed/query.rs` is close to SQL, as for jOOQ. What is
different is the DAO. `exposed/calls/objects.rs` keeps what the code has done to each object, with its
condition, and makes an `INSERT` or an `UPDATE` of it when Exposed would: at the end of the outer
transaction, before a query on the same table, before any statement that changes rows, or when the
code reads the id of a new object.

- **No database runs for the tests.** Exposed only asks the driver for its name, its version and its
  words. The driver in `tests/exposed` is one file that answers that, and gives each query as many rows
  as it is told. So the same test takes seconds and works in the CI without a container.
- **The words come from the databases.** Exposed quotes a name if the driver calls it a word of its own.
  The lists in `keywords.*.txt` are those of MySQL 8.4 and PostgreSQL 17.
- **A version is a number in the IR.** The recorder ran with 0.41, 0.56, 0.61 and 1.6, and the places
  where they differ have the version as a condition in `lower.rs`. Most of them are about new rows.
- **Properties keep what answers for them.** `var note by Orders.note` says which column an object has.
  The program IR has a place for that now.

### What was missing without a word

A script compared the report with all calls on tables in the code. 15% had nothing next to them. Each
reason was in many repositories:

- **A class of the program with the name of one in the library.** If a program has a
  `class Table` of its own, no file with `import org.jetbrains.exposed.sql.*` had any table. An import
  decides now.
- **Two questions with the same text.** `!code.any { it.isDigit() }` and `!code.any { it.isLetter() }` were
  both about `code.any(a function)`, so `code` was always wrong, and nothing came after the check. It is
  the same rule once more: a name in a condition has to stand for one thing.
- **Code that may end the function.** `text.toIdOrNull().getOrElse { return }` was followed into its
  `return`, and what came next was impossible.
- **`rows.map { toOrder(it) }.firstOrNull()` was never null,** since `toOrder` gives an object.
- **A map that is empty in its declaration.** Another function fills it, so what it has is a question.
- **A query that only a library gets.** `query.singleOrNone()` left a hole in a query that nothing sent.
- **`all += one` in a loop.** The program IR has `all = all + one` for it, and for a list that can change
  this is not the same. The code after the loop had the list from before it. A condition in such a
  list was not in the query, and nothing said so. A list of `listOf` is copied, since who has the old
  one keeps it.
- **A function that another one gives back.** `fun remover() = { id: Int -> ... }` ends with a `return`,
  and that ended all that stands in it.
- **A file without an import.** `Order.findById(id)` needs none if the entity is in the program. 118 files
  in 40 repositories were like that. A script for Gradle has a `Project` too, so the file has to see
  the table, by its package or by an import.
- **What stands after `?:`,** if nobody knows what is before it.
- **Two of `AtomicBoolean(false)`.** They had one name, so `open.get() && !closed.get()` could not be. It is
  the rule from above again, and the third time in this work.
- **An extension without `this`.** `fun FieldSet.choose(...) = where(...)` calls another extension, and
  `buildList { add(id) }` a method of the list. Both were functions that nobody knows.
- **Functions that nobody ran.** The first rule for that asked whether *any* function had run in the
  meantime. Now it is about the function itself.
- **What the grammar does not know.** `} get Orders.id` broke 167 files, and `object Jobs : Log by Logger() {`
  lost its body without an error.

Worse than a missing statement is one that looks complete. `Orders.insert { it.fill(order) }` with a `fill`
that is not in the program had no columns, and `DEFAULT VALUES` in its place. It is a hole now, and so is
a call without an object there, and an object whose property its class does not have.

Of these, the questions with the same text, `all += one`, a function that is given back,
`getOrElse { return }`, `firstOrNull()` after `map`, the map that others fill, `finally` in a `try` that is
a value, and the body behind `by Logger()` are in code that jOOQ in Kotlin uses too. The switches for
them are off there, so that its report did not change with this. They are the constants of `Library`
in `eval.rs`.

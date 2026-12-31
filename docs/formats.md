# Output for other programs

`ormc` prints for people. With `--format` it prints the same for other programs:

```
ormc --format json src/main > queries.json            # all that ormc knows
ormc --format sql src/main > queries.sql              # each statement once
ormc --order --format json src/main > order.json      # what each function sends, in order
```

To go on from a step of ormc itself, or to give it statements of another tool, there is
[`.oir`](oir.md).

## SQL

```sql
-- src/ItemSearch.java:31 ItemSearch.find, with all parts that can be together
select i1_0.id,i1_0.name from items i1_0 where i1_0.shop_id=? and i1_0.name like ? escape '!';

-- src/ItemSearch.java:31 ItemSearch.find, with as few parts as can be
-- src/Items.java:12 Items.all, if shopId != null
select i1_0.id,i1_0.name from items i1_0 where i1_0.shop_id=?;
```

- **Each statement is there once**, with every place that sends it in the comments above.
- **What is not understood in full is a comment as a whole**, with the reason. So a tool that
  reads the file does not stop there.
- **A query with many forms is there twice**: with as many of its parts as can be together, and
  with as few.
- With `--database postgresql` the parameters are `$1`, `$2` and so on, since `?` is an operator
  there.

## JSON

```json
{
  "version": 1,
  "database": "mysql",
  "about": [],
  "test_files_left_out": 0,
  "places": [
    {
      "kind": "query",
      "file": "src/ItemSearch.java",
      "line": 31,
      "function": "ItemSearch.find",
      "statements": [ ... ],
      "has_more_cases": false
    }
  ]
}
```

`version` goes up if something changes its meaning or is not there any more. New fields can come
without that.

| Of a place | |
| --- | --- |
| `kind` | `query`: somebody wrote it. `call`: what a method such as `save` sends. `flush`: what is written when a flush comes. `note`: only something to know. |
| `file`, `line`, `function` | where the code sends it. `null` if it is in no file. |
| `call` | the method, for a `call` |
| `when` | when a flush comes, in words |
| `database` | if the code says itself which one it is for, as tables of Drizzle do |
| `statements` | one for each case |
| `has_more_cases` | there are too many cases to try, and these are two of them |

| Of a statement | |
| --- | --- |
| `sql` | a statement that a database takes, unless something in it is unknown. `null` if nothing is sent, and `notes` say why. |
| `parameters` | what stands for each parameter in the code |
| `condition` | when it is sent, or `null` for always. A long one is cut, and says how much is missing. |
| `in_other_cases_too` | it is also sent in cases that `condition` leaves out |
| `repeats` | how often, in words, if not once |
| `parts` | for a query with many forms, see below |
| `then` | what the ORM sends after it, each with `repeats`, `sql`, `parameters` and `unknown` |
| `unknown` | what is not understood: `why`, `file` and `line`. The statement has a comment there. |
| `notes` | what somebody who reads it should know |

In a query with many forms, `sql` has as many of its parts as can be together, and `parts` has the
rest:

| Of `parts` | |
| --- | --- |
| `sql_with_numbers` | the statement as the report shows it, as in `where [1: a=?] and [2: b=?]` |
| `conditions` | when each of these parts is there, in the order of the numbers |
| `shortest_sql`, `shortest_parameters` | the statement with as few parts as can be |

## JSON of an order

`functions` has one entry for each function, with `transaction` in words and `lines`:

| `kind` of a line | |
| --- | --- |
| `statement` | with `sql`, `parameters`, `repeats` and `unknown`. `forms` is how many forms the query has, of which this is one. |
| `block` | `lines` that belong together, such as those of a loop or a transaction, and `what` it is |
| `note` | `note` |
| `unknown` | `why` it is not known what is sent here |

Each has `file`, `line`, and a `condition` next to those of the blocks around it.

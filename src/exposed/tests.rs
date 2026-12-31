use super::Asked;
use super::calls::Exposed;
use crate::eval::interpret;
use crate::frontend::parse;
use crate::program::{FileId, Program, Span};
use crate::report::{Dialect, variants};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::rc::Rc;

type Statements = BTreeMap<String, BTreeSet<String>>;

/// A limit that the code computes is a number in the text of Exposed, and a `?` here.
fn plain(sql: &str) -> String {
    let mut out = String::new();
    let mut words = sql.split(' ').peekable();
    while let Some(word) = words.next() {
        out += word;
        out += if words.peek().is_some() { " " } else { "" };
        if matches!(word, "LIMIT" | "OFFSET")
            && let Some(count) =
                words.next_if(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '?'))
        {
            let end = count.trim_start_matches(|c: char| c.is_ascii_digit() || c == '?');
            out += &format!("N{end}");
            out += if words.peek().is_some() { " " } else { "" };
        }
    }
    out
}

/// What Exposed sent for the functions in `tests/exposed`, by their names.
fn expected(text: &str) -> Statements {
    let mut all = Statements::new();
    let mut name = String::new();
    for line in text.lines() {
        match line.strip_prefix("-- ") {
            Some(title) => {
                // Kotlin puts something behind the name if there is a `Result`.
                name = title.split('-').next().unwrap_or(title).into();
                all.entry(name.clone()).or_default();
            }
            None => {
                all.entry(name.clone()).or_default().insert(plain(line));
            }
        }
    }
    all
}

/// The files with code, without the runner.
fn files(folder: &str) -> Vec<String> {
    let folder = format!("{}/tests/exposed/{folder}", env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![];
    crate::find(folder.as_ref(), &mut paths).unwrap();
    let paths = paths.iter().map(|p| p.to_string_lossy().into_owned());
    let is_code =
        |p: &String| p.ends_with(".kt") && !p.ends_with("/Main.kt") && !p.ends_with("/Run.kt");
    let mut paths: Vec<String> = paths.filter(is_code).collect();
    paths.sort();
    paths
}

/// The statements for the files, where lists from outside have this many elements.
fn ours(program: &Program, repeat: Option<usize>, dialect: Dialect) -> Statements {
    let mut all = Statements::new();
    let library = Exposed::new(program, Rc::new(Asked::default()), repeat);
    for sent in interpret(program, library) {
        for variant in variants(&[&sent], dialect).0 {
            let sql = plain(&variant.statement.sql);
            all.entry(sent.function.clone()).or_default().insert(sql);
        }
    }
    all
}

fn read(files: &[String]) -> Program {
    let mut program = Program::default();
    for path in files {
        let text = std::fs::read_to_string(path).unwrap();
        let id = FileId(program.files.len() as u32);
        program.files.extend(parse(path, &text, id));
    }
    program
}

/// The runner calls functions with lists of no, one and two elements. No condition can tell one
/// from two, for which ormc writes `?, ...`. So the statements for one element and those for two
/// are compared together with what was sent.
fn compare(program: &Program, dialect: Dialect, sent: &str, unsupported: &[&str]) {
    let mut ours_all = ours(program, Some(1), dialect);
    for (name, statements) in ours(program, Some(2), dialect) {
        ours_all.entry(name).or_default().extend(statements);
    }
    let theirs = expected(sent);
    assert!(theirs.len() > 15);
    // The functions of the shop itself, which the runner calls through others.
    ours_all.retain(|name, _| !name.starts_with("Order.") && !name.starts_with("Customer."));
    // A public function is reported with its own name, and here that is what others send.
    for (own, by) in [("insert", "ownInsert"), ("rename", "ownUpdate")] {
        let sent = ours_all.remove(&format!("UserTable.{own}"));
        let by = ours_all.entry(format!("Shapes.{by}")).or_default();
        by.extend(sent.unwrap_or_default());
    }
    let (mut wrong, mut count) = (String::new(), 0);
    for (name, theirs) in &theirs {
        let ours = ours_all.remove(name).unwrap_or_default();
        if MIXED.contains(&&**name) {
            continue;
        }
        if unsupported.contains(&&**name) {
            let holes = ours.iter().filter(|sql| sql.contains("/* unknown")).count();
            assert!(holes > 0, "{name} has no hole");
            let complete = ours.iter().filter(|sql| !sql.contains("/* unknown"));
            complete.for_each(|sql| assert!(theirs.contains(sql), "{name}: {sql}"));
            continue;
        }
        if ours != *theirs {
            count += 1;
            let _ = writeln!(wrong, "{name}");
            ours.difference(theirs)
                .for_each(|s| wrong += &format!("  ormc    {s}\n"));
            theirs
                .difference(&ours)
                .for_each(|s| wrong += &format!("  exposed {s}\n"));
        }
    }
    // What this database does not have is an error, and ormc says so.
    for (name, statements) in &ours_all {
        let is_error = |sql: &String| sql.contains("/* unknown: Exposed has no ");
        if !statements.iter().all(is_error) {
            let _ = writeln!(wrong, "never sent: {name} {statements:#?}");
        }
    }
    assert!(
        wrong.is_empty(),
        "{count} of {} differ\n{wrong}",
        theirs.len()
    );
}

/// Each round of a loop has a form of its own, which ormc says in a note and does not write.
const MIXED: [&str; 1] = ["Shapes.differentRounds"];

/// What ormc says it does not understand.
const OPEN: [&str; 4] = [
    "NamesOf.compositeId",
    // What a loop makes of nothing is a condition in some rounds, and nothing in others.
    "Shapes.conditionFromLoop",
    "Shapes.explained",
    "Shapes.queryFromLoop",
];

#[test]
fn same_as_exposed_for_mysql() {
    let sent = include_str!("../../tests/exposed/expected.mysql.sql");
    compare(&read(&files("src")), Dialect::MySql, sent, &OPEN);
}

#[test]
fn same_as_exposed_for_postgresql() {
    let sent = include_str!("../../tests/exposed/expected.postgresql.sql");
    compare(&read(&files("src")), Dialect::PostgreSql, sent, &OPEN);
}

/// Versions before 1.0 write rows in other ways, and before 0.46 the code looks different.
#[test]
fn same_as_older_versions() {
    let read_old = |reads: &str, version| {
        let mut all = files("old/src");
        all.extend(files(&format!("old/{reads}")));
        let mut program = read(&all);
        program.settings.exposed = vec![(String::new(), version)];
        program
    };
    macro_rules! sent {
        ($version:literal, $database:literal) => {
            include_str!(concat!(
                "../../tests/exposed/old/expected.",
                $version,
                ".",
                $database,
                ".sql"
            ))
        };
    }
    for (reads, version, mysql, postgresql) in [
        (
            "before46",
            (0, 41),
            sent!("0.41.1", "mysql"),
            sent!("0.41.1", "postgresql"),
        ),
        (
            "since46",
            (0, 56),
            sent!("0.56.0", "mysql"),
            sent!("0.56.0", "postgresql"),
        ),
        (
            "since46",
            (0, 61),
            sent!("0.61.0", "mysql"),
            sent!("0.61.0", "postgresql"),
        ),
    ] {
        let program = read_old(reads, version);
        compare(&program, Dialect::MySql, mysql, &[]);
        compare(&program, Dialect::PostgreSql, postgresql, &[]);
    }
}

/// The tables and objects that the small programs below use, as a file of its own.
const SHOP: &str = r#"
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.dao.id.*
import org.jetbrains.exposed.v1.dao.*

object Customers : IntIdTable("customers") {
    val name = varchar("name", 50)
    val city = varchar("city", 50).nullable()
}
object Orders : IntIdTable("orders") {
    val note = varchar("note", 50).nullable()
    val amount = integer("amount").default(1)
    val buyer = reference("buyer_id", Customers)
}
class Customer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Customer>(Customers)
    var name by Customers.name
    val orders by Order referrersOn Orders.buyer
}
class Order(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Order>(Orders)
    var note by Orders.note
    var buyer by Customer referencedOn Orders.buyer
}
"#;

const IMPORTS: &str = "import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.*\n";

/// What each function of these files sends, with the condition, the time and the notes.
fn sent_by(files: &[&str]) -> Vec<String> {
    let mut program = Program::default();
    for (i, code) in files.iter().enumerate() {
        let id = FileId(i as u32);
        program.files.extend(parse(&format!("{i}.kt"), code, id));
    }
    let mut all = vec![];
    for sent in interpret(&program, Exposed::new(&program, Rc::default(), None)) {
        // The report needs a line for each of them.
        assert_ne!(sent.span, Span::NOWHERE, "{}", sent.function);
        for variant in variants(&[&sent], Dialect::PostgreSql).0 {
            let mut line = format!("{}: ", sent.function);
            let first = match &*variant.first {
                "" => sent.query.head().unwrap_or(""),
                first => first,
            };
            for part in [first, &variant.when] {
                if !part.is_empty() {
                    line += &format!("{part}: ");
                }
            }
            line += &variant.statement.sql;
            variant
                .notes
                .iter()
                .for_each(|note| line += &format!(" ({note})"));
            all.push(line.replace("customers.id, customers.\"name\", customers.city", "C"));
        }
    }
    all.iter()
        .map(|l| {
            l.replace(
                "orders.id, orders.note, orders.amount, orders.buyer_id",
                "O",
            )
        })
        .collect()
}

/// The same for code that uses the shop.
fn sent(code: &str) -> Vec<String> {
    sent_by(&[SHOP, &format!("{IMPORTS}{code}")])
}

#[test]
fn wrappers_run_their_functions() {
    let id = "{ transaction { Orders.deleteWhere { Orders.id eq id } } }";
    let code = format!(
        r#"
suspend fun <T> dbQuery(block: suspend () -> T): T = newSuspendedTransaction(Dispatchers.IO) {{ block() }}
suspend fun <T> tx(block: suspend Transaction.() -> T): T = suspendTransaction(db = db) {{ block() }}
suspend fun a(id: Int) = dbQuery {{ Orders.deleteWhere {{ Orders.id eq id }} }}
suspend fun b(id: Int) = tx {{ Orders.deleteWhere {{ Orders.id eq id }} }}
fun c(id: Int) = runBlocking {{ launch {id} }}
fun d(id: Int) = lock.withLock {id}
fun e(id: Int) = Something.unknown(3) {id}
fun f(id: Int) = connect().use {{ db -> transaction(db) {{ Orders.deleteWhere {{ Orders.id eq id }} }} }}
fun g(id: Int) = measureTimeMillis {id}
fun h(id: Int) = known.computeIfAbsent(id) {id}
fun i(id: Int) = id.also {id}
fun j(id: Int) = try {id} finally {{ println(id) }}
"#
    );
    let all = sent(&code);
    let names = "abcdefghij".chars();
    let expected = names.map(|name| format!("{name}: DELETE FROM orders WHERE orders.id = ?"));
    assert_eq!(all, expected.collect::<Vec<_>>());
}

#[test]
fn what_stands_outside_of_functions_is_sent_as_well() {
    let all = sent(
        r#"
class Reports {
    val count by lazy { transaction { Orders.selectAll().count() } }
    val buyers get() = transaction { Customers.selectAll().count() }
    val clear = { id: Int -> transaction { Orders.deleteWhere { Orders.id eq id } } }
    init { transaction { exec("SET search_path TO shop") } }
    fun print() = println(count + buyers)
}
"#,
    );
    assert_eq!(
        all,
        [
            "Reports.count: SELECT COUNT(*) FROM orders",
            "Reports.buyers: SELECT COUNT(*) FROM customers",
            "Reports.clear: DELETE FROM orders WHERE orders.id = ?",
            "Reports.init: SET search_path TO shop",
        ]
    );
}

#[test]
fn each_round_of_a_loop_counts() {
    let all = sent(
        r#"
fun twice(names: List<String>) = transaction {
    val query = Customers.select(Customers.id)
    for (name in names) {
        query.andWhere { Customers.name neq name }
        query.andWhere { Customers.city neq name }
    }
    query.toList()
}
fun other(names: List<String>) = transaction {
    val query = Customers.select(Customers.id)
    for (name in names) {
        if (name == "a") query.orWhere { Customers.name eq name } else query.orWhere { Customers.city eq name }
    }
    query.toList()
}
fun columns(changes: Map<String, String>) = transaction {
    Customers.update({ Customers.id eq 1 }) {
        for ((key, value) in changes) { if (key == "name") it[name] = value else it[city] = value }
    }
}
fun nothing(names: List<String>) = transaction {
    var query: Query? = null
    for (name in names) query = Customers.select(Customers.id).where { Customers.name eq name }
    query?.toList()
}
"#,
    );
    let round =
        "(one statement can have several of these forms, since each round of a loop has its own)";
    let set = "(each round of a loop can set another column, and one statement has all of them)";
    let id = "SELECT customers.id FROM customers";
    assert_eq!(
        all,
        [
            format!("twice: !(the loop at line 7 runs): {id}"),
            format!(
                "twice: the loop at line 7 runs: {id} WHERE (customers.\"name\" <> ?) AND (customers.city <> ?) AND ..."
            ),
            format!("other: !(the loop at line 15 runs): {id}"),
            format!(
                "other: each of names != \"a\" && the loop at line 15 runs: {id} WHERE (customers.city = ?) OR ... {round}"
            ),
            format!(
                "other: each of names == \"a\" && the loop at line 15 runs: {id} WHERE (customers.\"name\" = ?) OR ... {round}"
            ),
            format!(
                "columns: each of changes.component1() != \"name\" && the loop at line 22 runs: UPDATE customers SET city=? WHERE customers.id = ? {set}"
            ),
            format!(
                "columns: each of changes.component1() == \"name\" && the loop at line 22 runs: UPDATE customers SET \"name\"=? WHERE customers.id = ? {set}"
            ),
            "nothing: query after some rounds != null: /* unknown: query, which changes in a loop */".into(),
        ]
    );
}

#[test]
fn each_call_has_its_own_result() {
    let all = sent(
        r#"
private fun find(name: String) = Customers.select(Customers.id).where { Customers.name eq name }.firstOrNull()
fun two(a: String, b: String) = transaction { if (find(a) != null && find(b) == null) Orders.deleteAll() }
fun objects(a: Int, b: Int) = transaction {
    val x = Order.findById(a); val y = Order.findById(b)
    if (x == null && y != null) Orders.deleteAll()
}
"#,
    );
    assert_eq!(
        all,
        [
            "two: SELECT customers.id FROM customers WHERE customers.\"name\" = ?",
            "two: the result of line 5 != null: SELECT customers.id FROM customers WHERE customers.\"name\" = ?",
            "two: result 2 of line 5 == null && the result of line 5 != null: DELETE FROM orders",
            "objects: SELECT O FROM orders WHERE orders.id = ?",
            "objects: SELECT O FROM orders WHERE orders.id = ?",
            "objects: result 2 of line 8 != null && the result of line 8 == null: DELETE FROM orders",
        ]
    );
}

#[test]
fn the_same_line_of_two_files_is_not_the_same() {
    let file = |own: &str, other: &str| {
        format!(
            "{IMPORTS}
fun {own}(id: Int) = Orders.select(Orders.id).where {{ Orders.id eq id }}.firstOrNull()
fun both_{own}(id: Int) = transaction {{ if ({own}(id) == null && {other}(id) != null) Orders.deleteAll() }}"
        )
    };
    let all = sent_by(&[SHOP, &file("a", "b"), &file("b", "a")]);
    let deletes: Vec<_> = all.iter().filter(|l| l.contains("DELETE")).collect();
    assert_eq!(
        deletes,
        [
            "both_a: result 2 of line 5 != null && the result of line 5 == null: DELETE FROM orders",
            "both_b: result 2 of line 5 != null && the result of line 5 == null: DELETE FROM orders",
        ]
    );
}

#[test]
fn nothing_is_sent_without_a_value_or_a_text() {
    let all = sent(
        r#"
fun some(note: String?) = transaction { Orders.update({ Orders.id eq 1 }) { if (note != null) it[Orders.note] = note } }
fun never() = transaction { Orders.update({ Orders.id eq 1 }) { } }
fun text() = transaction { exec("") }
fun blank() = transaction { exec("  ") }
fun unused() = transaction { Orders.selectAll().where { Orders.id eq 1 }; 1 }
fun read(id: Int) = transaction { Order.findById(id) }
"#,
    );
    assert_eq!(
        all,
        [
            "some: note != null: UPDATE orders SET note=? WHERE orders.id = ?",
            "read: SELECT O FROM orders WHERE orders.id = ?",
        ]
    );
}

#[test]
fn objects_are_written_when_somebody_needs_it() {
    let all = sent(
        r#"
fun lazy() = transaction { for (order in Order.all()) println(order.buyer.name) }
fun eager() = transaction { for (order in Order.all().with(Order::buyer)) println(order.buyer.name) }
fun twice(id: Int) = transaction { val order = Order[id]; println(order.buyer.name); println(order.buyer.id) }
fun back(id: Int) = transaction { val order = Order[id]; order.note = "a"; rollback() }
fun before(id: Int) = transaction { val order = Order[id]; order.note = "a"; Order.find { Orders.note eq "a" }.count() }
fun new() = transaction { val own = Customer.new { name = "a" }; Order.new { buyer = own }; 1 }
"#,
    );
    let end = "at the end of the transaction";
    assert_eq!(
        all,
        [
            "lazy: SELECT O FROM orders".to_string(),
            "lazy: for each distinct orders.buyer_id that is not loaded yet: SELECT C FROM customers WHERE customers.id = ?".into(),
            "eager: SELECT O FROM orders".into(),
            "eager: !(the result of line 6 is empty): SELECT C FROM customers WHERE customers.id IN (?, ...)".into(),
            "twice: SELECT O FROM orders WHERE orders.id = ?".into(),
            "twice: SELECT C FROM customers WHERE customers.id = ?".into(),
            "back: SELECT O FROM orders WHERE orders.id = ?".into(),
            "before: SELECT O FROM orders WHERE orders.id = ?".into(),
            "before: before the statement in line 9: UPDATE orders SET note=? WHERE id = ?".into(),
            "before: SELECT COUNT(*) FROM orders WHERE orders.note = ?".into(),
            "new: when the code needs its id in line 10: INSERT INTO customers (\"name\") VALUES (?)".into(),
            format!("new: {end}: INSERT INTO orders (buyer_id, amount) VALUES (?, ?)"),
        ]
    );
}

#[test]
fn a_function_from_the_caller_leaves_a_hole() {
    let all = sent(
        r#"
fun new(fill: Order.() -> Unit) = transaction { Order.new(fill) }
fun change(id: Int, fill: Order.() -> Unit) = transaction { Order[id].apply(fill) }
fun call(id: Int, fill: Order.() -> Unit) = transaction { Order[id].fill() }
fun query(more: Query.() -> Unit) = transaction { Orders.selectAll().apply(more).toList() }
fun insert(body: Orders.(InsertStatement<Number>) -> Unit) = transaction { Orders.insert(body) }
fun filter(where: () -> Op<Boolean>) = transaction { Orders.deleteWhere(op = where) }
abstract class Rows { abstract val fill: Order.() -> Unit; fun add() = transaction { Order.new { fill() } } }
"#,
    );
    let writes: Vec<_> = all
        .iter()
        .filter(|l| !l.contains("WHERE orders.id = ?"))
        .collect();
    assert_eq!(writes.len(), 7, "{writes:#?}");
    for line in writes {
        assert!(line.contains("/* unknown: "), "{line}");
    }
}

#[test]
fn a_setter_changes_a_column() {
    let all = sent(
        r#"
class Tag(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Tag>(Customers)
    private var text by Customers.name
    var kind: Kind
        get() = Kind.valueOf(text)
        set(value) { text = value.name }
}
fun tag(kind: Kind) = transaction { Tag.new { this.kind = kind } }
"#,
    );
    let insert = "INSERT INTO customers (\"name\") VALUES (?)";
    assert_eq!(
        all,
        [format!("tag: at the end of the transaction: {insert}")]
    );
}

#[test]
fn a_function_of_the_program_can_have_the_name_of_another_one() {
    let all = sent(
        r#"
object Tags : Table("tags") {
    val text = varchar("text", 20)
    fun insert(tag: String) = insert { it[text] = tag }
}
class Shop {
    fun transaction(id: Int) = transaction { Orders.deleteWhere { Orders.id eq id } }
    fun tag(name: String) = transaction { Tags.insert(name) }
}
"#,
    );
    assert_eq!(
        all,
        [
            "Tags.insert: INSERT INTO tags (\"text\") VALUES (?)",
            "Shop.transaction: DELETE FROM orders WHERE orders.id = ?",
        ]
    );
}

#[test]
fn code_after_a_function_that_may_end_it_is_there() {
    let all = sent(
        r#"
data class Row(val id: Int, val note: String?)
private fun rows() = Orders.selectAll().map { Row(it[Orders.id].value, it[Orders.note]) }
fun a(text: String) = transaction {
    val id = runCatching { text.toInt() }.getOrElse { throw IllegalStateException() }
    Orders.deleteWhere { Orders.id eq id }
}
fun b(text: String) = transaction {
    val id = known.getOrPut(text) { return@transaction 0 }
    Orders.deleteWhere { Orders.id eq id }
}
fun c() = transaction {
    if (rows().firstOrNull() != null) return@transaction 0
    Customers.deleteAll()
}
"#,
    );
    let count = |start: &str| all.iter().filter(|l| l.starts_with(start)).count();
    assert_eq!(
        (count("a: "), count("b: "), count("c: ")),
        (1, 1, 2),
        "{all:#?}"
    );
    assert!(
        all.last()
            .is_some_and(|l| l.contains(" == null: DELETE FROM customers")),
        "{all:#?}"
    );
}

#[test]
fn a_function_in_an_object_runs_with_its_methods() {
    let all = sent(
        r#"
class Search {
    private var query: () -> Query = {
        error("none")
    }

    fun search(block: () -> Query) {
        query = block
    }

    fun run() = query().toList()
}

fun search(block: Search.() -> Unit) = transaction {
    Search().apply(block).run()
}

fun find(id: Int) = search {
    search {
        Orders.select(Orders.id).where { Orders.id eq id }
    }
}

fun other(id: Int) = remote.search {
    Orders.select(Orders.id).where { Orders.id eq id }
}
"#,
    );
    let query = "SELECT orders.id FROM orders WHERE orders.id = ?";
    let hole = "/* unknown: what remote.search() does with it */";
    assert_eq!(
        all,
        [format!("find: {query}"), format!("other: {query} {hole}")]
    );
}

#[test]
fn a_function_that_nobody_runs_is_reported() {
    let all = sent(
        r#"
interface Runner {
    fun <T> run(block: () -> T): T
}

abstract class Base {
    abstract fun <T> tx(block: () -> T): T
}

class Repo(private val runner: Runner) : Base() {
    fun a() = runner.run { Orders.deleteAll() }
    fun b() = tx { Orders.deleteAll() }
}
"#,
    );
    assert_eq!(
        all,
        ["Repo.a: DELETE FROM orders", "Repo.b: DELETE FROM orders"]
    );
}

#[test]
fn a_private_function_of_another_file_is_not_meant() {
    let other =
        format!("{IMPORTS}private infix fun Op<Boolean>.and(other: Op<Boolean>) = Op.FALSE");
    let code = format!(
        "{IMPORTS}fun clear() = transaction {{ Orders.deleteWhere {{ (Orders.id eq 1) and (Orders.amount eq 2) }} }}"
    );
    assert_eq!(
        sent_by(&[SHOP, &other, &code]),
        ["clear: DELETE FROM orders WHERE (orders.id = ?) AND (orders.amount = ?)"]
    );
}

#[test]
fn a_question_with_a_function_is_not_every_question() {
    let all = sent(
        r#"
private fun wrong(code: String): String? = when {
    !code.any { it.isLetter() } -> "no letter"
    code.any { it.isDigit() } -> "a digit"
    else -> null
}
fun clear(code: String) = transaction {
    wrong(code)?.let { return@transaction }
    Orders.deleteAll()
}
"#,
    );
    assert_eq!(all.len(), 1, "{all:#?}");
    assert!(all[0].ends_with("DELETE FROM orders"), "{all:#?}");
}

#[test]
fn a_public_function_can_make_others_write() {
    let all = sent(
        r#"
class Tag(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Tag>(Customers)
    var name by Customers.name
    fun text() = "$id $name"
}
fun tag() = transaction { Tag.new { name = "a" }.text() }
"#,
    );
    assert_eq!(
        all,
        ["tag: when the code needs its id in line 8: INSERT INTO customers (\"name\") VALUES (?)"]
    );
}

#[test]
fn a_table_of_a_restaurant_is_no_table_of_a_database() {
    let own = "package shop.seats\ndata class Table(val id: Int)\nclass Column\nclass Op";
    assert_eq!(
        sent_by(&[
            own,
            SHOP,
            &format!("{IMPORTS}fun all() = transaction {{ Orders.deleteAll() }}")
        ]),
        ["all: DELETE FROM orders"]
    );
}

#[test]
fn another_file_can_give_a_variable_its_value() {
    let state = format!("{IMPORTS}object State {{ var buyer: Int? = null }}");
    let code = format!(
        "{IMPORTS}fun login(id: Int) {{ State.buyer = id }}
fun mine() = transaction {{ Orders.deleteWhere {{ Orders.buyer eq State.buyer!! }} }}"
    );
    assert_eq!(
        sent_by(&[SHOP, &state, &code]),
        ["mine: DELETE FROM orders WHERE orders.buyer_id = ?"]
    );
}

#[test]
fn what_others_put_into_a_map_can_be_there() {
    let all = sent(
        r#"
class Carts {
    private val known = HashMap<String, Int>()
    fun add(key: String, id: Int) {
        known[key] = id
    }
    fun close(key: String) = transaction {
        val id = known[key]
        if (id != null) Orders.deleteWhere { Orders.id eq id }
    }
}
class Spec : StringSpec({
    "a cart" {
        transaction { Orders.deleteAll() }
    }
})
"#,
    );
    let deletes: Vec<_> = all
        .iter()
        .map(|l| l.split(':').next().unwrap_or(""))
        .collect();
    assert_eq!(deletes, ["Carts.close", "Spec.init"], "{all:#?}");
}

#[test]
fn a_function_for_a_list_is_meant_for_a_query() {
    let all = sent(
        r#"
fun ResultRow.toName() = this[Customers.name]
fun Iterable<ResultRow>.toName() = this.firstOrNull()?.toName()
fun find(id: Int) = transaction { Customers.selectAll().where { Customers.id eq id }.toName() }
"#,
    );
    assert_eq!(
        all,
        ["find: SELECT C FROM customers WHERE customers.id = ?"]
    );
}

#[test]
fn a_query_that_a_library_gets_is_there() {
    let all = sent(
        r#"
fun one(id: Int) = transaction { Orders.select(Orders.id).where { Orders.id eq id }.singleOrNone().isDefined() }
fun page(id: Int) = transaction { Orders.select(Orders.id).paged(id).toList() }
fun query(): Query = Orders.select(Orders.id).paged(1)
"#,
    );
    let query = "SELECT orders.id FROM orders";
    assert_eq!(all.len(), 2, "{all:#?}");
    assert!(all[0].starts_with(&format!("one: {query} WHERE orders.id = ? /* unknown: ")));
    assert_eq!(
        all[1],
        format!("page: {query} /* unknown: what paged() does */")
    );
}

#[test]
fn a_table_without_a_name_has_functions() {
    let all = sent(
        r#"
class Shop {
    private val seats = object : Table("seats") {
        val seat = integer("seat")
        fun all() = transaction { selectAll().toList() }
        fun clear() = transaction { deleteAll() }
    }
    private val rooms = object : Table() {
        val seat = integer("seat")
        fun all() = transaction { selectAll().toList() }
        fun clear() = transaction { deleteAll() }
    }
}
"#,
    );
    let hole = "/* unknown: the name of a table without one */";
    let clear = format!("object Table.clear: DELETE FROM {hole}");
    assert_eq!(all[0], "object Table.all: SELECT seats.seat FROM seats");
    assert_eq!(all[1], "object Table.clear: DELETE FROM seats");
    assert_eq!(all[3], clear, "{all:#?}");
}

/// `all += one` was `all = all + one`, which the code after the loop did not see.
#[test]
fn a_loop_adds_with_an_operator() {
    let all = sent(
        r#"
fun find(notes: List<String>) = transaction {
    val all = mutableListOf<Op<Boolean>>()
    for (note in notes) {
        all += Orders.note eq note
    }
    Orders.select(Orders.id).where { all.compoundAnd() }.toList()
}
fun nested(pages: List<List<Int>>) {
    val ids = mutableListOf<Int>()
    for (page in pages) {
        for (id in page) {
            ids += id
        }
    }
    if (ids.isEmpty()) return
    transaction { Orders.deleteAll() }
}
fun fill(all: MutableList<Int>, id: Int) {
    all += id
}
fun given(id: Int) {
    val ids = mutableListOf<Int>()
    fill(ids, id)
    if (ids.isEmpty()) return
    transaction { Customers.deleteAll() }
}
"#,
    );
    let has = |start: &str, end: &str| {
        let mut all = all.iter();
        assert!(
            all.any(|l| l.starts_with(start) && l.ends_with(end)),
            "{start}"
        );
    };
    has(
        "find: the loop at",
        "SELECT orders.id FROM orders WHERE (orders.note = ?) AND ...",
    );
    has("nested: ", " runs: DELETE FROM orders");
    has("given: ", ": DELETE FROM customers");
}

#[test]
fn a_list_that_is_emptied_can_be_filled_again() {
    let all = sent(
        r#"
fun drop(pages: Pages) {
    val ids = mutableListOf<Int>()
    for (id in pages) {
        ids.add(id)
        if (ids.size > 500) {
            transaction { Customers.deleteWhere { Customers.id inList ids } }
            ids.clear()
        }
    }
    if (ids.isNotEmpty()) {
        transaction { Orders.deleteWhere { Orders.id inList ids } }
    }
}
fun empty(id: Int) {
    val ids = mutableListOf(id)
    ids.clear()
    if (ids.isEmpty()) transaction { Orders.deleteAll() }
}
"#,
    );
    let last = "DELETE FROM orders WHERE orders.id IN (?, ...)";
    assert!(all.iter().any(|l| l.ends_with(last)), "{all:#?}");
    assert!(
        all.iter().any(|l| l == "empty: DELETE FROM orders"),
        "{all:#?}"
    );
}

#[test]
fn a_list_that_nobody_can_change_is_copied() {
    let all = sent(
        r#"
fun old(id: Int) {
    var ids = listOf<Int>()
    val old = ids
    ids += id
    if (old.isEmpty()) transaction { Orders.deleteAll() }
}
fun copy(id: Int) {
    val ids = mutableListOf<Int>()
    val copy = ids.toMutableList()
    copy += id
    if (ids.isEmpty()) transaction { Customers.deleteAll() }
}
"#,
    );
    assert_eq!(
        all,
        ["old: DELETE FROM orders", "copy: DELETE FROM customers"]
    );
}

/// What the code after a loop has is not what was there before it.
#[test]
fn another_list_or_query_in_a_loop_is_a_hole() {
    let all = sent(
        r#"
fun list(notes: List<String>) = transaction {
    var all = listOf<Op<Boolean>>()
    for (note in notes) {
        all = all.filter { it != note }
    }
    Orders.select(Orders.id).where { all.compoundAnd() }.toList()
}
fun query(notes: List<String>) = transaction {
    var query = Orders.select(Orders.id)
    for (note in notes) {
        query = Orders.select(Orders.id).where { Orders.note eq note }
    }
    query.toList()
}
"#,
    );
    assert_eq!(all.len(), 2, "{all:#?}");
    assert!(
        all[0].contains("all, a list that changes in a loop"),
        "{all:#?}"
    );
    assert!(
        all[1].contains("query, which changes in a loop"),
        "{all:#?}"
    );
}

/// The insert needs the columns of the id as well.
#[test]
fn a_new_object_with_several_columns_in_its_id_is_a_hole() {
    let all = sent(
        r#"
object Lines : CompositeIdTable("lines") {
    val order = integer("order_id").entityId()
    val number = integer("number").entityId()
    val amount = integer("amount")
    override val primaryKey = PrimaryKey(order, number)
}
class Line(id: EntityID<CompositeID>) : CompositeEntity(id) {
    companion object : CompositeEntityClass<Line>(Lines)
    var amount by Lines.amount
}
fun add(order: Int) = transaction {
    Line.new(CompositeID { it[Lines.order] = order }) { amount = 1 }
}
"#,
    );
    let hole = "/* unknown: an id with several columns in it */";
    assert_eq!(all.len(), 1, "{all:#?}");
    assert!(
        all[0].contains("INSERT INTO lines") && all[0].contains(hole),
        "{all:#?}"
    );
}

/// The `return` of the first function ended everything that stands in it.
#[test]
fn a_function_that_is_given_back_can_run() {
    let all = sent(
        r#"
private fun first(open: Boolean): (Int) -> Unit {
    if (open) return { id: Int -> Orders.deleteWhere { Orders.id eq id } }
    return { id: Int -> Customers.deleteWhere { Customers.id eq id } }
}
private fun second(): (Int) -> Unit = { id: Int ->
    if (id < 5) return@second
    Orders.deleteAll()
}
private val all = mapOf("second" to second())
fun one(open: Boolean, id: Int) = first(open)(id)
fun third() = { Customers.deleteAll() }
"#,
    );
    let has = |line: &str| assert!(all.iter().any(|l| l == line), "{line} {all:#?}");
    has("one: open: DELETE FROM orders WHERE orders.id = ?");
    has("one: !open: DELETE FROM customers WHERE customers.id = ?");
    has("third: DELETE FROM customers");
    let second = |l: &String| l.starts_with("second: ") && l.ends_with("DELETE FROM orders");
    assert!(all.iter().any(second), "{all:#?}");
}

/// Such a file imports nothing of Exposed.
#[test]
fn a_file_that_only_names_a_table_is_read() {
    let tables = format!(
        "package shop\n{IMPORTS}{}",
        "object Seats : IntIdTable(\"seats\") { val row = text(\"seat_row\") }
class Seat(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Seat>(Seats)
    var row by Seats.row
}"
    );
    let short = "package shop\nfun find(id: Int) = Seat.findById(id)
fun move(seat: Seat) { seat.row = \"A\" }";
    let long = "package other\nfun drop(id: Int) = shop.Seats.deleteAll()";
    let all = sent_by(&[&tables, short, long]);
    let has = |start: &str, end: &str| {
        let mut all = all.iter();
        assert!(
            all.any(|l| l.starts_with(start) && l.ends_with(end)),
            "{start}"
        );
    };
    has("find: ", "FROM seats WHERE seats.id = ?");
    has("move: ", "UPDATE seats SET seat_row=? WHERE id = ?");
    has("drop: ", "DELETE FROM seats");
}

#[test]
fn a_function_that_stands_for_a_missing_one_is_read() {
    let all = sent(
        r#"
fun run(block: () -> Unit = { Orders.deleteAll() }) = transaction { block() }
class Pages(private val drop: (Int) -> Unit = { id -> Customers.deleteWhere { Customers.id eq id } }) {
    fun first() = drop(5)
}
"#,
    );
    let has = |start: &str, end: &str| {
        let mut all = all.iter();
        assert!(
            all.any(|l| l.starts_with(start) && l.ends_with(end)),
            "{start} {end}"
        );
    };
    has("run: ", "DELETE FROM orders");
    has(
        "Pages.init: ",
        "DELETE FROM customers WHERE customers.id = ?",
    );
}

#[test]
fn what_is_not_understood_can_be_null() {
    let all = sent(
        r#"
fun change(note: String) = transaction {
    Orders.changeOne({ it.note.eq(note) }) { it.write() } ?: Customers.deleteAll()
}
"#,
    );
    assert!(
        all.iter()
            .any(|l| l.ends_with(" == null: DELETE FROM customers")),
        "{all:#?}"
    );
}

/// The report had no column here, as if the code did not set any.
#[test]
fn an_unknown_function_of_a_statement_can_set_columns() {
    let all = sent(
        r#"
fun add(order: Order) = transaction { Orders.insert { it.fill(order) } }
fun change(order: Order) = transaction { Orders.update({ Orders.id eq 1 }) { it.fill(order) } }
fun many(all: List<Order>) = transaction { Orders.batchInsert(all) { fill(it) } }
"#,
    );
    let hole = "/* unknown: what fill() does with it */";
    assert_eq!(all.len(), 3, "{all:#?}");
    assert!(all.iter().all(|l| l.contains(hole)), "{all:#?}");
    let all = sent(
        r#"
class Seat(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Seat>(Customers)
    var name by Customers.name
}
fun fill(dto: Dto) = transaction { Seat.new { fillFrom(dto) } }
fun set(dto: Dto) = transaction { Seat.new { price = dto.price } }
var Seat.label: Label
    get() = Label(name)
    set(value) { name = value.text }
fun label(seat: Seat, label: Label) = transaction { seat.label = label }
fun log(dto: Dto) = transaction { Seat.new { name = dto.name; println(dto); check(dto.ok) } }
"#,
    );
    assert!(
        all[0].contains("/* unknown: what fillFrom() changes */"),
        "{all:#?}"
    );
    assert!(
        all[1].contains("/* unknown: what the setter of price() changes */"),
        "{all:#?}"
    );
    assert!(all[2..].iter().all(|l| !l.contains("unknown")), "{all:#?}");
    let last = "UPDATE customers SET \"name\"=? WHERE id = ?";
    assert!(
        all.iter()
            .any(|l| l.starts_with("label: ") && l.ends_with(last)),
        "{all:#?}"
    );
}

#[test]
fn a_query_can_be_made_with_its_class() {
    let all = sent(
        r#"
fun FieldSet.having(condition: Op<Boolean>): Query = Query(this, condition)
fun one(id: Int) = Orders.select(Orders.id).having(Orders.id eq id).toList()
fun some(id: Int) = Customers.having(Customers.id eq id).toList()
fun every() = Query(Orders, null).toList()
"#,
    );
    let last = "FROM customers WHERE customers.id = ?";
    assert!(
        all.iter()
            .any(|l| l.starts_with("some: ") && l.ends_with(last)),
        "{all:#?}"
    );
    assert!(
        all.iter()
            .any(|l| l.starts_with("every: ") && l.ends_with("FROM orders")),
        "{all:#?}"
    );
}

#[test]
fn an_extension_calls_another_one_without_this() {
    let all = sent(
        r#"
fun FieldSet.where(condition: Op<Boolean>): Query = selectAll().where(condition)
fun FieldSet.choose(condition: () -> Op<Boolean>): Query = where(condition())
fun find(id: Int) = Customers.choose { Customers.id eq id }.toList()
"#,
    );
    let last = "FROM customers WHERE customers.id = ?";
    assert_eq!(all.len(), 1, "{all:#?}");
    assert!(
        all[0].starts_with("find: ") && all[0].ends_with(last),
        "{all:#?}"
    );
}

#[test]
fn somebody_else_can_change_a_variable() {
    let all = sent(
        r#"
fun one(service: Service) {
    var accepted = false
    service.ask(object : Answer {
        override fun yes() { accepted = true }
    })
    if (accepted) transaction { Orders.deleteAll() }
}
fun two(service: Service) {
    var accepted = false
    service.ask(object : Answer {
        override fun yes() { accepted = true }
        override fun no() { accepted = false }
    })
    if (accepted) transaction { Orders.deleteAll() }
}
"#,
    );
    let end = ": DELETE FROM orders";
    assert_eq!(
        all,
        [
            format!("one: service.ask() of line 7 runs its function{end}"),
            format!("two: accepted, which an object changes{end}"),
        ]
    );
}

#[test]
fn an_extension_in_a_class_gets_the_nearest_object() {
    let all = sent(
        r#"
class Seat(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Seat>(Customers)
    var name by Customers.name
}
class Seats {
    fun change(id: Int, dto: Dto) = transaction { Seat.findById(id)?.apply { fill(dto) } }
    private fun Seat.fill(dto: Dto) { name = dto.name }
}
"#,
    );
    let last = "UPDATE customers SET \"name\"=? WHERE id = ?";
    assert!(
        all.iter()
            .any(|l| l.starts_with("Seats.change: ") && l.ends_with(last)),
        "{all:#?}"
    );
}

#[test]
fn a_function_can_fill_the_list_that_it_gets() {
    let all = sent(
        r#"
fun build(id: Int) = transaction {
    val ids = buildList { add(id) }
    if (ids.isNotEmpty()) Orders.deleteAll()
}
fun apply(id: Int) = transaction {
    val ids = mutableListOf<Int>().apply { add(id) }
    Customers.batchInsert(ids) { this[Customers.id] = it }
}
"#,
    );
    let insert = "apply: INSERT INTO customers (id) VALUES (?)";
    assert_eq!(all, ["build: DELETE FROM orders", insert]);
}

#[test]
fn a_query_that_changes_in_a_loop_is_sent() {
    let all = sent(
        r#"
fun find(ids: List<Int>) = transaction {
    var query = Orders.select(Orders.id)
    ids.forEachIndexed { index, id ->
        query = if (index == 0) Orders.select(Orders.id) else query.andWhere { Orders.id eq id }
    }
    query.where { Orders.id less 5 }.map { it[Orders.id] }
}
"#,
    );
    assert!(!all.is_empty());
    assert!(all.iter().all(|l| l.contains("/* unknown: ")), "{all:#?}");
}

#[test]
fn an_object_is_written_with_all_that_is_known_of_it() {
    let all = sent(
        r#"
object Images : IdTable<Int>("images") {
    override val id: Column<EntityID<Int>> = reference("order_id", Orders.id)
    val kind = text("kind")
    val owner = reference("owner_id", Owners)
}
class Image(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Image>(Images)
    var kind by Images.kind
    var owner by Owner referencedOn Images.owner
}
fun add(id: Int, who: Owner) = transaction { Image.new(id) { kind = "png"; owner = who } }
class Edit(private val image: Image) {
    fun change(who: Owner) = transaction {
        image.kind = "gif"
        image.owner = who
    }
}
"#,
    );
    let has = |start: &str, end: &str| {
        let mut all = all.iter();
        assert!(
            all.any(|l| l.starts_with(start) && l.ends_with(end)),
            "{start} {end}"
        );
    };
    assert_eq!(all.len(), 2, "{all:#?}");
    has(
        "add: ",
        "INSERT INTO images (order_id, kind, owner_id) VALUES (?, ?, ?)",
    );
    has(
        "Edit.change: ",
        "UPDATE images SET kind=?, owner_id=? WHERE order_id = ?",
    );
}

#[test]
fn a_property_that_is_read_first_has_a_line() {
    let all = sent(
        r#"
class Buyer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Buyer>(Customers)
    var name by Customers.name
}
class Order(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Order>(Orders)
    var buyer by Buyer referencedOn Orders.buyer
}
fun Order.toModel() = Model(buyer.name)
"#,
    );
    let load = "SELECT C FROM customers WHERE customers.id = ?";
    assert_eq!(all, [format!("toModel: {load}")]);
}

#[test]
fn a_function_without_default_values_comes_first() {
    let all = sent(
        r#"
class Page(val size: Int)
fun Page.frame(size: Int, block: Page.() -> Unit) = Page(size).apply(block)
fun Page.frame(left: Int = 0, top: Int = 0, block: Page.() -> Unit) = frame(left + top, block)
fun Page.write() = frame(1, 2) { transaction { Orders.deleteAll() } }
"#,
    );
    assert_eq!(all, ["write: DELETE FROM orders"]);
}

/// Both had the same text, so `open && !closed` could not be.
#[test]
fn two_new_objects_are_not_the_same_one() {
    let all = sent(
        r#"
class Shop {
    private val open = AtomicBoolean(false)
    private val closed = AtomicBoolean(false)
    fun sell() { if (open.get() && !closed.get()) transaction { Orders.deleteAll() } }
}
fun local() {
    val one = AtomicBoolean(false)
    val two = AtomicBoolean(false)
    if (one.get() && !two.get()) transaction { Customers.deleteAll() }
}
"#,
    );
    assert_eq!(all.len(), 2, "{all:#?}");
    let when = "!(closed of line 7.get()) && open of line 6.get()";
    let sell = format!("Shop.sell: {when}: DELETE FROM orders");
    assert!(all.contains(&sell), "{all:#?}");
}

/// The report had a query for the old one.
#[test]
fn a_new_relation_does_not_load_the_old_one() {
    let all = sent(
        r#"
class Buyer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Buyer>(Customers)
}
class Order(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Order>(Orders)
    var buyer by Buyer referencedOn Orders.buyer
}
fun change(id: Int, open: Boolean) = transaction {
    val who = Buyer.findById(id) ?: error("nobody")
    val order = Order.find { Orders.id eq id }.firstOrNull() ?: error("nothing")
    order.buyer = who
}
fun maybe(order: Order, who: Buyer, open: Boolean) = transaction { if (open) order.buyer = who }
"#,
    );
    let update = "UPDATE orders SET buyer_id=? WHERE id = ?";
    let loads = all.iter().filter(|l| l.contains("FROM customers")).count();
    assert_eq!((all.len(), loads), (4, 1), "{all:#?}");
    assert_eq!(
        all.iter().filter(|l| l.ends_with(update)).count(),
        2,
        "{all:#?}"
    );
}

#[test]
fn many_new_objects_of_one_line_are_all_inserted() {
    let mut code = r#"
class Buyer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Buyer>(Customers)
    var name by Customers.name
}
private fun add(text: String) = Buyer.new {
    name = text
}
fun many() = transaction {
"#
    .to_string();
    for i in 0..40 {
        write!(code, "    add(\"{i}\")\n    flushCache()\n").unwrap();
    }
    let all = sent(&(code + "}"));
    assert!(!all.is_empty());
    assert!(
        all.iter().all(|l| l.contains("INSERT INTO customers")),
        "{all:#?}"
    );
}

#[test]
fn super_is_the_function_of_exposed() {
    let all = sent(
        r#"
class Tag(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Tag>(Customers) {
        override fun all() = transaction { super.all() }
    }
    var name by Customers.name
    override fun delete() {
        Orders.deleteAll()
        super.delete()
    }
}
fun tags() = transaction { Tag.all().toList() }
fun drop(tag: Tag) = transaction { tag.delete() }
"#,
    );
    let tags = "SELECT C FROM customers";
    assert_eq!(all[0], format!("tags: {tags}"), "{all:#?}");
    let last = "DELETE FROM customers WHERE customers.id = ?";
    assert!(all.iter().any(|l| l.ends_with(last)), "{all:#?}");
}

#[test]
fn an_object_without_a_name_has_functions() {
    let all = sent(
        r#"
class Shop {
    val store = object : Store {
        override fun clear() = transaction { Orders.deleteAll() }
        override fun size() = transaction { Orders.selectAll().count() }
    }
}
"#,
    );
    assert_eq!(
        all,
        [
            "object Store.clear: DELETE FROM orders",
            "object Store.size: SELECT COUNT(*) FROM orders",
        ]
    );
}

#[test]
fn a_type_with_a_delegate_has_its_body() {
    let all = sent(
        r#"
object Cleaner : Job(), Log by logger {
    fun run() = transaction { Orders.deleteAll() }
}
class Other(private val log: Log) : Log by log.named("a") {
    val size by lazy() { transaction { Orders.selectAll().count() } }
    fun run() = transaction { Customers.deleteAll() }
}
"#,
    );
    assert_eq!(
        all,
        [
            "Other.size: SELECT COUNT(*) FROM orders",
            "Cleaner.run: DELETE FROM orders",
            "Other.run: DELETE FROM customers",
        ]
    );
}

#[test]
fn get_between_two_values_is_a_call() {
    let all = sent(
        r#"
fun add(name: String): Int = transaction {
    val id = Customers.insert { it[Customers.name] = name } get Customers.id
    Orders.deleteWhere { Orders.buyer eq id }
    1
}
fun Route.orders() {
    val limit = Limiter(4)

    get("/orders") { transaction { Orders.deleteAll() } }
}
"#,
    );
    assert_eq!(
        all,
        [
            "add: INSERT INTO customers (\"name\") VALUES (?)",
            "add: DELETE FROM orders WHERE orders.buyer_id = ?",
            "orders: DELETE FROM orders",
        ]
    );
}

#[test]
fn old_versions_write_more_into_a_new_row() {
    let code = r#"
import org.jetbrains.exposed.sql.*
import org.jetbrains.exposed.sql.transactions.transaction
object Stock : Table("stock") {
    val sku = varchar("sku", 20)
    val amount = integer("amount").default(0)
    val shelf = varchar("shelf", 9).nullable()
}
fun add() = transaction { Stock.insert { it[sku] = "a" } }
fun find() = transaction { Stock.slice(Stock.sku).select { Stock.amount eq 1 }.orderBy(Stock.sku).toList() }
"#;
    let run = |version| {
        let mut program = Program::default();
        program.files.extend(parse("Stock.kt", code, FileId(0)));
        program.settings.exposed = vec![(String::new(), version)];
        let sent = interpret(&program, Exposed::new(&program, Rc::default(), None));
        let texts = sent.iter().map(|sent| {
            let all = variants(&[sent], Dialect::PostgreSql).0;
            all.into_iter().map(|v| v.statement.sql).collect::<String>()
        });
        texts.collect::<Vec<_>>()
    };
    let find = "SELECT stock.sku FROM stock WHERE stock.amount = ? ORDER BY stock.sku ASC";
    for (version, insert) in [
        (
            (0, 41),
            "INSERT INTO stock (amount, shelf, sku) VALUES (?, ?, ?)",
        ),
        (
            (0, 56),
            "INSERT INTO stock (sku, amount, shelf) VALUES (?, ?, ?)",
        ),
        ((0, 61), "INSERT INTO stock (sku) VALUES (?)"),
    ] {
        assert_eq!(run(version), [insert, find], "{version:?}");
    }
}

#[test]
fn reduce_of_an_empty_list_is_an_error() {
    let code = r#"
import org.jetbrains.exposed.sql.*
object Orders : Table("orders") {
    val id = integer("id")
    val note = text("note")
}
fun find(name: String?, notes: List<String>) {
    Orders.select(Orders.id).where { notes.map { Orders.note eq it }.reduce { a, b -> a or b } }.toList()
    val some = listOfNotNull(name?.let { Orders.note neq it })
    Orders.select(Orders.id).where { some.reduce { a, b -> a and b } }.toList()
}
fun findFilled(notes: List<String>) {
    val all = mutableListOf<Op<Boolean>>()
    for (note in notes) all.add(Orders.note eq note)
    Orders.select(Orders.id).where { all.reduce { a, b -> a and b } }.toList()
}
fun findAny(notes: List<String>) {
    val any = notes.map { Orders.note eq it }.reduceOrNull { a, b -> a or b }
    if (any != null) Orders.select(Orders.id).where(any).toList() else Orders.deleteAll()
}
"#;
    let mut program = Program::default();
    program.files.extend(parse("Orders.kt", code, FileId(0)));
    let sent = interpret(&program, Exposed::new(&program, Rc::default(), None));
    let mut all = BTreeSet::new();
    for one in &sent {
        for v in variants(&[one], Dialect::PostgreSql).0 {
            all.insert(v.statement.sql);
        }
    }
    let all: Vec<_> = all.into_iter().collect();
    assert_eq!(
        all,
        [
            "DELETE FROM orders",
            "SELECT orders.id FROM orders WHERE (orders.note = ?) AND ...",
            "SELECT orders.id FROM orders WHERE (orders.note = ?) OR ...",
            "SELECT orders.id FROM orders WHERE orders.note <> ?",
        ]
    );
}

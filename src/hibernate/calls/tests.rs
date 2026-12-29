use crate::eval::Sent;
use crate::guard::{Atom, Guard, Test, answers};
use crate::report::tests::{plain, read};
use crate::report::{Dialect, find};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// What Hibernate sent for one call and one state of the object, in order.
struct Block {
    states: Vec<String>,
    lines: Vec<String>,
}

fn blocks(text: &str) -> BTreeMap<String, Vec<Block>> {
    let mut all: BTreeMap<String, Vec<Block>> = BTreeMap::new();
    let mut now = String::new();
    for line in text.lines() {
        if line == "-- flush" {
            continue;
        }
        let title = line
            .strip_prefix("-- ")
            .and_then(|l| l.strip_suffix(']')?.split_once(" ["));
        match title {
            Some((name, states)) => {
                now = name.into();
                let states = states.split(", ").map(String::from).collect();
                let lines = vec![];
                all.entry(now.clone())
                    .or_default()
                    .push(Block { states, lines });
            }
            None => {
                let block = all.get_mut(&now).and_then(|b| b.last_mut()).unwrap();
                block.lines.push(form(line));
            }
        }
    }
    all
}

/// One condition for all of several keys.
fn form(sql: &str) -> String {
    let mut sql = plain(sql);
    // Spring takes them from a set. The recording has them in the order of their names.
    if let Some(start) = sql.strip_suffix(" where p1_0.code=? and p1_0.shop=?") {
        sql = format!("{start} where p1_0.shop=? and p1_0.code=?");
    }
    let Some((start, rest)) = sql.split_once(" or ").filter(|_| sql.starts_with("delete")) else {
        return sql;
    };
    // The condition of the entity goes on behind both.
    let (start, end) = match (start.contains("where ("), rest.split_once(')')) {
        (true, Some((_, end))) => (start.replacen("where (", "where ", 1), end.to_string()),
        (false, Some((_, end))) => (start.to_string(), format!("){end}")),
        (_, None) => (start.to_string(), String::new()),
    };
    start + &end
}

/// Every statement that ormc prints for a state of the object, and when.
fn printed(sent: &[&Sent], is_new: bool, dialect: Dialect) -> Vec<(String, String)> {
    let mut out = vec![];
    for one in sent {
        let mut atoms = BTreeSet::new();
        one.query.atoms(&mut atoms);
        one.guard.atoms(&mut atoms);
        let fits = |yes: &BTreeSet<Atom>| {
            atoms
                .iter()
                .all(|a| a.test != Test::Being("new".into()) || yes.contains(a) == is_new)
        };
        let all: Vec<_> = answers(&atoms)
            .filter(|yes| fits(yes) && one.guard.holds(yes))
            .collect();
        for yes in &all {
            if !one.query.exists(yes, dialect) {
                continue;
            }
            // What depends on something else is not always sent.
            let when = match all.len() {
                1 if one.guard == Guard::ALWAYS => one.query.first(yes, dialect),
                _ => "sometimes".into(),
            };
            out.push((when, form(&one.query.write(yes, dialect).sql)));
            let then = one.query.loads(yes, dialect).into_iter();
            out.extend(then.map(|load| (load.when, form(&load.statement.sql))));
        }
    }
    out
}

/// How many calls have a part that is not translated.
const HOLED: usize = 107;

/// What is not translated. ormc says so in the statement.
const HOLES: [&str; 7] = [
    "a join in an update",
    "the formula of title",
    "which kind of ",
    "@DynamicInsert",
    "@DynamicUpdate",
    "the columns of id as one value",
    "a change of many rows in several tables",
];

/// What a call does not do itself, or what is a mistake. ormc says nothing about it.
fn is_outside(function: &str, state: &str, line: &str) -> bool {
    let name = function.split('.').next_back().unwrap_or("");
    let is_delete = name.starts_with("delete");
    // Changes that were there before are written first.
    name == "deleteTheseInBatch" && state.contains("loaded")
        // Only a new object can be persisted.
        || name == "persist" && !state.starts_with("new")
        // Only objects of the session can be removed.
        || name == "remove" && !state.contains("loaded")
        // New objects in one that is deleted are stored for a moment.
        || is_delete && line.starts_with("insert")
        // If their id comes from the code, Hibernate looks for a row before that.
        || (is_delete || name == "remove") && state == "loaded changed" && line.starts_with("select null")
        // Another set in an object of the session, which the code here does not show.
        || state.starts_with("loaded replaced") && line == "delete from shirt_colors where shirt_id=?"
        // `cart.items.clear()` loads them.
        || function == "Flows.clearCart" && line.contains("where i1_0.cart_id=?")
}

fn compare(dialect: Dialect, hibernate: &str) {
    let program = read(&["saves"]);
    let sent = find(&program);
    let mut by_function: BTreeMap<&str, Vec<&Sent>> = BTreeMap::new();
    for one in &sent {
        let path = &program.files[one.span.file.0 as usize].path;
        if !path.contains("shop/flows") {
            by_function.entry(&one.function).or_default().push(one);
        }
    }
    let (mut wrong, mut count, mut holes) = (String::new(), 0, 0);
    // What is printed has to be sent by one of the calls for an entity.
    let mut all: BTreeMap<String, [BTreeSet<(String, String)>; 2]> = BTreeMap::new();
    for (function, blocks) in blocks(hibernate) {
        // These are reported where they are declared.
        let upper = function.strip_suffix("UpperLamps");
        let upper = upper.map(|n| n.replacen("Flows.", "UpperLampQueries.", 1));
        let declared = function
            .split_once("Calls.")
            .filter(|(_, name)| name.ends_with("ByName"));
        let declared = declared.map(|(kind, name)| match kind {
            "Profile" => format!("ProfileRepository.{}", name.replace("ByName", "ByText")),
            _ => format!("{kind}Repository.{name}"),
        });
        let upper = upper.or(declared);
        let name = function.strip_suffix("Lamps");
        let name = upper.or(name.map(|n| n.replacen("Flows.", "LampQueries.", 1)));
        let ours = by_function.remove(name.as_ref().map_or(&*function, |n| &**n));
        let ours = ours.unwrap_or_default();
        let is_open = [true, false].iter().any(|new| {
            let mut all = printed(&ours, *new, dialect).into_iter();
            all.any(|(_, sql)| {
                let is_known = HOLES.iter().any(|why| sql.contains(why));
                assert!(is_known || !sql.contains("unknown"), "{function}: {sql}");
                is_known
            })
        });
        if is_open {
            holes += 1;
            continue;
        }
        let kind = function.split('.').next().unwrap_or("").to_string();
        let [never, used] = all.entry(kind).or_default();
        let mut why = String::new();
        for block in &blocks {
            for state in &block.states {
                let ours = printed(&ours, state.starts_with("new"), dialect);
                never.extend(ours.iter().cloned());
                let fails = block.lines.iter().any(|l| l.starts_with("-- fails"));
                let mut last = 0;
                for (n, line) in block.lines.iter().enumerate() {
                    if line.starts_with("-- fails") || is_outside(&function, state, line) {
                        continue;
                    }
                    let Some(at) = ours.iter().position(|(_, sql)| sql == line) else {
                        // It looks once more for the row before it gives up.
                        if fails && n > 0 && line.starts_with("select") {
                            continue;
                        }
                        let _ = writeln!(why, "  [{state}] not printed: {line}");
                        continue;
                    };
                    let is_first = !block.lines[..n].contains(line);
                    let is_update = line.starts_with("update");
                    // What a detached object has lost is only noticed at the end.
                    let is_late = function.contains(".delete") && state.contains("changed");
                    if is_first && at < last && !is_update && !is_late {
                        let _ = writeln!(why, "  [{state}] too early: {line}");
                    }
                    if is_first && !is_update {
                        last = last.max(at);
                    }
                    used.extend(ours.iter().filter(|(_, sql)| sql == line).cloned());
                }
                let is_there = !state.contains("loaded") && !fails && state != "gone";
                for (when, sql) in &ours {
                    let is_ours = !is_outside(&function, state, sql);
                    if is_there && is_ours && when.is_empty() && !block.lines.contains(sql) {
                        let _ = writeln!(why, "  [{state}] not sent: {sql}");
                    }
                }
            }
        }
        if !why.is_empty() {
            count += 1;
            let _ = write!(wrong, "{function}\n{why}");
        }
    }
    // The flows only show some of the ways.
    all.remove("Flows");
    for (kind, [printed, used]) in all {
        for (when, sql) in printed {
            // Nobody asks for null here.
            let is_null = when == "sometimes" && sql.contains(" is null");
            if !is_null && !used.iter().any(|(_, s)| *s == sql) {
                count += 1;
                let _ = writeln!(wrong, "{kind} never sends {when}: {sql}");
            }
        }
    }
    let _ = writeln!(wrong, "not recorded: {:?}", by_function.keys());
    assert!(
        count == 0 && by_function.is_empty(),
        "{count} differ\n{wrong}"
    );
    // So that nobody adds one without noticing.
    assert_eq!(holes, HOLED);
}

#[test]
fn same_calls_as_hibernate_for_mysql() {
    let text = include_str!("../../../tests/hibernate/expected.saves.mysql.sql");
    compare(Dialect::MySql, text);
}

#[test]
fn same_calls_as_hibernate_for_postgresql() {
    let text = include_str!("../../../tests/hibernate/expected.saves.postgresql.sql");
    compare(Dialect::PostgreSql, text);
}

/// What is printed for the methods of a class, without what stands in front of it.
fn lines(methods: &str) -> Vec<String> {
    let model = "package shop; import jakarta.persistence.*;
        @Entity @Builder class Cart {
            @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; String name;
            @OneToMany(mappedBy = \"cart\", cascade = CascadeType.ALL) List<Item> items = new ArrayList<>();
            void add(Item item) { items.add(item); } }
        @Entity class Item {
            @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            @ManyToOne(fetch = FetchType.LAZY) Cart cart; }
        interface Carts extends JpaRepository<Cart, Long> { Optional<Cart> findByName(String n); }";
    let code = format!(
        "package shop; import org.springframework.transaction.annotation.Transactional;
         @Transactional class Shop {{ Carts carts; Unknown other; {methods} }}"
    );
    let mut program = crate::program::Program::default();
    for (path, text) in [("Model.java", model), ("Shop.java", &code)] {
        let id = crate::program::FileId(program.files.len() as u32);
        let file = crate::frontend::parse(path, text, id).unwrap();
        assert_eq!(file.errors, [], "{path}");
        program.files.push(file);
    }
    let text = crate::report::report(&program, &crate::report::find_all(&program), Dialect::MySql);
    let mut out: Vec<String> = vec![];
    let mut is_ours = false;
    for line in text.lines() {
        match line.strip_prefix("  ") {
            None => is_ours = !line.starts_with("Model.java"),
            Some(line) if line.starts_with("called in ") => {}
            Some(line) if is_ours => out.push(match line.split_once(" from ") {
                Some((_, rest)) if line.starts_with("select") => format!("select from {rest}"),
                _ => line.into(),
            }),
            _ => {}
        }
    }
    out
}

const NEW_CART: &str = "insert into cart (name) values (?)";
const ITEMS: &str = "then for each new one of cart.items";
const NEW_ITEM: &str = "insert into item (cart_id) values (?)";
const FIND: &str = "select from cart c1_0 where c1_0.id=?";
const CHANGED: &str = "if something in cart changed";
const UPDATE: &str = "update cart set name=? where id=?";

#[test]
fn a_new_object_holds_what_the_code_puts_into_it() {
    for (code, holds) in [
        ("carts.save(new Cart());", false),
        (
            "Cart cart = new Cart(); cart.add(new Item()); carts.save(cart);",
            true,
        ),
        (
            "Cart cart = new Cart(); cart.getItems().add(new Item()); carts.save(cart);",
            true,
        ),
        // Nobody knows how many rounds there are, or what others do with it.
        (
            "Cart cart = new Cart(); for (String n : names) cart.add(new Item()); carts.save(cart);",
            true,
        ),
        (
            "Cart cart = new Cart(); other.all().forEach(x -> cart.add(new Item())); carts.save(cart);",
            true,
        ),
        (
            "Cart cart = new Cart(); other.fill(cart); carts.save(cart);",
            true,
        ),
        // A builder takes no notice of the initial value.
        (
            "Cart cart = Cart.builder().name(\"a\").build(); carts.save(cart);",
            false,
        ),
        (
            "Cart cart = Cart.builder().items(found).build(); carts.save(cart);",
            true,
        ),
    ] {
        let method = format!("void m(List<String> names, List<Item> found) {{ {code} }}");
        let mut want = vec![NEW_CART];
        if holds {
            want.extend([ITEMS, NEW_ITEM]);
        }
        assert_eq!(lines(&method), want, "{code}");
    }
}

#[test]
fn an_object_from_a_query_has_a_row() {
    for code in [
        "Cart cart = carts.findByName(n).orElseThrow(); carts.save(cart);",
        "carts.findByName(n).ifPresent(cart -> carts.save(cart));",
        "Optional<Cart> cart = carts.findByName(n); if (cart.isPresent()) carts.save(cart.get());",
    ] {
        let lines = lines(&format!("void m(String n) {{ {code} }}"));
        let lines: Vec<_> = lines
            .iter()
            .filter(|l| !l.contains("isPresent()"))
            .collect();
        // The items that come are new, and those that are there may have changed.
        let has = |part: &str| lines.iter().any(|l| l.ends_with(part));
        assert!(has(CHANGED) && has(UPDATE), "{code} {lines:?}");
        assert!(
            lines.iter().all(|l| !l.contains("is new")),
            "{code} {lines:?}"
        );
    }
}

#[test]
fn what_nobody_says_is_a_condition() {
    let lines = lines("void m(Cart cart) { carts.save(cart); }");
    assert_eq!(lines[0], "if cart is not new");
    assert!(lines.contains(&"if cart is new".to_string()));
    assert!(lines.contains(&NEW_CART.to_string()));
}

#[test]
fn calls_are_found_wherever_they_are() {
    for (code, found) in [
        (
            "Shop(Carts carts) { this.carts = carts; carts.save(new Cart()); }",
            NEW_CART,
        ),
        (
            "void m(List<Long> ids) { ids.stream().map(carts::findById).toList(); }",
            FIND,
        ),
        (
            "void m(Cart c) { drop(c); } void drop(Long id) {} private void drop(Cart c) { carts.save(new Cart()); }",
            NEW_CART,
        ),
        ("void m(Long id) { carts.findById(id); }", FIND),
    ] {
        assert!(
            lines(code).contains(&found.to_string()),
            "{code} {:?}",
            lines(code)
        );
    }
}

/// The report on some files.
fn report(files: &[(&str, &str)]) -> String {
    let mut program = crate::program::Program::default();
    for (path, text) in files {
        let id = crate::program::FileId(program.files.len() as u32);
        let file = crate::frontend::parse(path, text, id).unwrap();
        assert_eq!(file.errors, [], "{path}");
        program.files.push(file);
    }
    crate::report::report(&program, &crate::report::find_all(&program), Dialect::MySql)
}

const CART: &str = "package shop;
    @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; }
    interface Carts extends JpaRepository<Cart, Long> { long countById(long id); }";

#[test]
fn equal_calls_stand_together() {
    let shop = "package shop; class Shop { Carts carts;
        void a(Long id) { carts.findById(id); }
        void b(Long key) { carts.findById(key); carts.count(); }
        void c(Long id) {
            if (id != null) carts.findById(id);
        } }";
    let stock = "package shop; class Stock { Carts carts;
        void d(Long id) { carts.findById(id); } }";
    let text = report(&[
        ("Cart.java", CART),
        ("Shop.java", shop),
        ("Stock.java", stock),
    ]);
    assert_eq!(
        text,
        "What gets one object by its id is not sent if the session has that object already.

Cart.java:3 Carts.countById
  select count(c1_0.id) from cart c1_0 where c1_0.id=?

Carts.findById
  select c1_0.id from cart c1_0 where c1_0.id=?
  called in Shop.java:2, 3
            Stock.java:2

Carts.count
  select count(*) from cart c1_0
  called in Shop.java:3

Shop.java:5 Shop.c
  if id != null
  select c1_0.id from cart c1_0 where c1_0.id=?

1 queries, 0 of them with parts that are not understood, and 5 calls such as save and findById, \
0 of them with such parts
"
    );
}

#[test]
fn calls_in_tests_are_left_out_unless_they_are_all_there_is() {
    let code = "package shop; class Shop { Carts carts; void a(Long id) { carts.findById(id); } }";
    let test = "package shop; class ShopTest { Carts carts; void b() { carts.count(); } }";
    let other = "package shop; class SizeTest { void c() {} }";
    let main = ("src/main/java/Shop.java", code);
    let tests = [
        ("src/test/java/ShopTest.java", test),
        ("src/test/java/SizeTest.java", other),
    ];
    let all = report(&[("src/main/java/Cart.java", CART), main, tests[0], tests[1]]);
    assert!(
        all.contains("Calls in 1 file with tests are left out.\n"),
        "{all}"
    );
    assert!(
        all.contains("Carts.findById") && !all.contains("Carts.count\n"),
        "{all}"
    );
    let only = report(&[("src/test/java/Cart.java", CART), tests[0], tests[1]]);
    assert!(
        only.contains("Carts.count\n") && !only.contains("left out"),
        "{only}"
    );
}

/// A query stays although there is too much to follow together with the calls.
#[test]
fn no_query_gets_lost_because_of_the_calls() {
    let many: String = (0..60)
        .map(|n| format!("if (o.f{n}()) {{ cart = carts.findById(id).orElse(cart); }} "))
        .collect();
    let shop = format!(
        "package shop; import jakarta.persistence.EntityManager;
         class Shop {{ Carts carts; EntityManager em;
             void a(Long id, Other o) {{
                 em.createQuery(\"select c from Cart c\").getResultList();
                 Cart cart = null; {many} carts.save(cart);
             }} }}"
    );
    let text = report(&[("Cart.java", CART), ("Shop.java", &shop)]);
    assert!(
        text.contains("Shop.java:4 Shop.a\n  select c1_0.id from cart c1_0\n"),
        "{text}"
    );
    let missing =
        "not understood: the calls such as save and findById, with which there is too much";
    assert!(text.contains(missing), "{text}");
    assert!(text.contains("2 queries, 0 of them"), "{text}");
}

#[test]
fn two_calls_in_one_line_are_two() {
    for code in [
        "carts.findById(id).ifPresent(carts::delete);",
        "carts.delete(carts.findById(id).get());",
    ] {
        let lines = lines(&format!("void m(Long id) {{ {code} }}"));
        let has = |part: &str| lines.iter().any(|l| l == part);
        assert!(
            has(FIND) && has("delete from cart where id=?"),
            "{code} {lines:?}"
        );
    }
}

#[test]
fn an_id_from_elsewhere_can_be_none() {
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) long id;
            Cart(long id) { this.id = id; } }
        interface Carts extends JpaRepository<Cart, Long> {}";
    for (id, new, old) in [
        ("0", true, false),
        ("7", false, true),
        ("id", true, true),
        ("1000 + clock.millis()", false, true),
    ] {
        let code = format!(
            "package shop; class Shop {{ Carts carts;
                 void a(long id) {{ carts.save(new Cart({id})); }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &code)]);
        assert_eq!(text.contains("insert into cart"), new, "{id} {text}");
        assert_eq!(
            text.contains("select c1_0.id from cart"),
            old,
            "{id} {text}"
        );
    }
}

/// A service with the transactions of Spring, which an independent reader wrote.
fn compare_flows(dialect: Dialect, hibernate: &str) {
    let program = read(&["saves"]);
    let sent = find(&program);
    let in_service = |name: &str| -> Vec<&Sent> {
        let own = sent.iter().filter(|one| {
            let path = &program.files[one.span.file.0 as usize].path;
            one.function == name && path.contains("shop/flows")
        });
        own.collect()
    };
    let mut wrong = String::new();
    for (function, blocks) in blocks(hibernate) {
        let mut ours = in_service(&function);
        // These are reported where they are declared.
        for declared in ["findByEmail", "existsByName", "deleteByPurchaseId"] {
            let repository = ["CustomerRepository", "PurchaseLineRepository"];
            let names = repository.map(|r| format!("{r}.{declared}"));
            ours.extend(names.iter().flat_map(|name| in_service(name)));
        }
        let own = in_service(&function);
        let has_note = own
            .iter()
            .any(|one| one.query.call() == Some(crate::hibernate::NOTE));
        // The code reads a list that is loaded later.
        let is_later = |sql: &str| {
            sql.ends_with(" where l1_0.purchase_id=?") || sql.ends_with(" where r1_0.post_id=?")
        };
        for block in &blocks {
            let state = &block.states[0];
            let any = [true, false].map(|new| printed(&ours, new, dialect));
            let any: Vec<_> = any.into_iter().flatten().collect();
            let fails = block.lines.iter().any(|l| l.starts_with("-- fails"));
            for (n, line) in block.lines.iter().enumerate() {
                let again = fails && n > 0 && line.starts_with("select");
                // What the end of the transaction writes has a note.
                let is_told = has_note && !line.starts_with("select") || is_later(line);
                if !line.starts_with("--")
                    && !again
                    && !is_told
                    && any.iter().all(|(_, sql)| sql != line)
                {
                    let _ = writeln!(wrong, "{function} [{state}] not printed: {line}");
                }
            }
            // A note says that something is written, so something has to be.
            let is_note = |one: &&Sent| one.query.call() == Some(crate::hibernate::NOTE);
            let is_sure = own
                .iter()
                .any(|one| is_note(one) && one.guard == Guard::ALWAYS);
            if is_sure && !fails && block.lines.iter().all(|l| l.starts_with("select")) {
                let _ = writeln!(wrong, "{function} [{state}] a note, but nothing is written");
            }
            for (when, sql) in printed(&own, false, dialect) {
                // What the session has already is not loaded by its id.
                let is_there = sql.starts_with("note: ")
                    || sql.ends_with(" from purchase_line pl1_0 where pl1_0.id=?");
                if when.is_empty() && !fails && !is_there && !block.lines.contains(&sql) {
                    let _ = writeln!(wrong, "{function} [{state}] not sent: {sql}");
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{wrong}");
}

#[test]
fn same_flows_as_hibernate() {
    let mysql = include_str!("../../../tests/hibernate/expected.flows.mysql.sql");
    compare_flows(Dialect::MySql, mysql);
    let postgresql = include_str!("../../../tests/hibernate/expected.flows.postgresql.sql");
    compare_flows(Dialect::PostgreSql, postgresql);
}

#[test]
fn what_the_end_of_the_transaction_writes_has_a_note() {
    let note = |what: &str| {
        format!(
            "note: it changes {what} of cart, which the session has, and that is written at the \
             end of the transaction"
        )
    };
    let find = "Cart cart = carts.findById(id).orElseThrow();";
    for (code, changed) in [
        (format!("{find} cart.setName(name);"), Some("name")),
        (format!("{find} cart.name = name;"), Some("name")),
        (format!("{find} cart.add(new Item());"), Some("items")),
        (format!("{find} cart.getItems().clear();"), Some("items")),
        (
            "Cart cart = carts.save(new Cart()); cart.add(new Item());".into(),
            Some("items"),
        ),
        (
            "for (Cart cart : carts.findAll()) cart.setName(name);".into(),
            Some("name"),
        ),
        // These are saved, or nobody changes them.
        (
            format!("{find} cart.setName(name); carts.save(cart);"),
            None,
        ),
        (format!("{find} carts.delete(cart);"), None),
        (format!("{find} cart.getName();"), None),
        ("Cart cart = new Cart(); cart.setName(name);".into(), None),
    ] {
        let lines = lines(&format!("void m(Long id, String name) {{ {code} }}"));
        let notes: Vec<_> = lines
            .iter()
            .filter(|l| l.starts_with("note: it changes"))
            .collect();
        assert_eq!(
            notes,
            changed.map(note).iter().collect::<Vec<_>>(),
            "{code} {lines:?}"
        );
    }
}

#[test]
fn a_helper_that_throws_is_a_condition() {
    let lines = lines(
        "void m(Long id, String name) { Cart cart = carts.findById(id).orElseThrow();
             check(cart, name); carts.delete(cart); }
         private static void check(Cart cart, String name) {
             if (!cart.getName().equals(name)) { throw new IllegalStateException(); } }",
    );
    let at = lines
        .iter()
        .position(|l| l == "delete from cart where id=?");
    let before = &lines[..at.unwrap()];
    assert!(
        before
            .iter()
            .any(|l| l.starts_with("if ") && l.contains("name == name")),
        "{lines:?}"
    );
}

#[test]
fn what_is_made_for_each_element_is_new() {
    for code in [
        "carts.saveAll(names.stream().map(n -> new Cart()).toList());",
        "carts.saveAll(names.stream().map(Cart::new).collect(Collectors.toList()));",
        "carts.saveAll(names.stream().map(n -> n == null ? new Cart() : new Cart()).toList());",
        "List<Cart> all = new ArrayList<>(); for (String n : names) all.add(new Cart()); carts.saveAll(all);",
        "for (String n : names) { Cart cart = new Cart(); carts.save(cart); }",
    ] {
        let lines = lines(&format!("void m(List<String> names) {{ {code} }}"));
        assert!(lines.iter().any(|l| l == NEW_CART), "{code} {lines:?}");
        assert!(
            lines
                .iter()
                .all(|l| !l.contains("is not new") && !l.contains("is new")),
            "{code} {lines:?}"
        );
    }
}

#[test]
fn an_id_goes_up_to_the_class_that_has_it() {
    let model = "package shop;
        @MappedSuperclass abstract class Base {
            @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            Base(Long id) { this.id = id; } Base() { this(null); } }
        @Entity class Cart extends Base { Cart(Long id) { super(id); } Cart() { super(); } }
        interface Carts extends JpaRepository<Cart, Long> {}";
    for (made, new, old) in [
        ("new Cart()", true, false),
        ("new Cart(id)", true, true),
        ("new Cart(7L)", false, true),
    ] {
        let code = format!(
            "package shop; class Shop {{ Carts carts; void a(Long id) {{ carts.save({made}); }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &code)]);
        assert_eq!(text.contains("insert into cart"), new, "{made} {text}");
        assert_eq!(
            text.contains("select c1_0.id from cart"),
            old,
            "{made} {text}"
        );
    }
}

#[test]
fn a_loaded_list_can_undo_a_delete() {
    let code = "void m(Long id) { Cart cart = carts.findById(id).orElseThrow();
        em.remove(cart.getItems().get(0)); carts.findById(id); } EntityManager em;";
    let lines = lines(&code.replace("em.remove(cart.getItems().get(0))", "em.remove(new Item())"));
    // A new one is not deleted at all.
    assert!(
        lines.iter().all(|l| !l.contains("nothing is deleted")),
        "{lines:?}"
    );
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            @OneToMany(mappedBy = \"cart\", cascade = CascadeType.ALL) List<Item> items; }
        @Entity class Item { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            @ManyToOne(fetch = FetchType.LAZY) Cart cart; }
        interface Carts extends JpaRepository<Cart, Long> {}
        interface Items extends JpaRepository<Item, Long> {}";
    let shop = "package shop; @Transactional class Shop { Carts carts; Items items;
        void a(Long id) { Cart cart = carts.findById(id).orElseThrow(); items.delete(cart.items.get(0)); }
        void b(Item item) { items.delete(item); } }";
    let text = report(&[("Cart.java", model), ("Shop.java", shop)]);
    let note = "note: nothing is deleted if cart.items is loaded and still has it";
    assert_eq!(text.matches(note).count(), 1, "{text}");
}

#[test]
fn a_cleared_session_has_nothing() {
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; String name; }
        interface Carts extends JpaRepository<Cart, Long> {
            @Modifying(clearAutomatically = true) @Query(\"delete from Cart c\") void drop();
            @Modifying @Query(\"delete from Cart c\") void empty(); }";
    for (between, loads) in [
        ("carts.drop();", 2),
        ("em.clear();", 2),
        ("carts.empty();", 1),
        ("", 1),
    ] {
        let shop = format!(
            "package shop; import jakarta.persistence.EntityManager;
             @Transactional class Shop {{ Carts carts; EntityManager em;
                 void a(Long id) {{ Cart cart = carts.findById(id).orElseThrow(); {between}
                     carts.save(cart); }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &shop)]);
        let by_id = "from cart c1_0 where c1_0.id=?";
        assert_eq!(text.matches(by_id).count(), loads, "{between} {text}");
    }
}

/// Entities and a service in Kotlin, and what the report says about them.
fn kotlin(service: &str) -> String {
    let code = format!(
        "package shop
import jakarta.persistence.*
import org.springframework.data.jpa.repository.JpaRepository
import org.springframework.transaction.annotation.Transactional
@Embeddable class Size(var width: Int = 0, var note: String? = null)
@Entity open class Mug(@Id @GeneratedValue(strategy = GenerationType.IDENTITY) var id: Long = 0,
    var name: String, @Embedded var size: Size = Size())
interface Mugs : JpaRepository<Mug, Long> {{
    fun findByName(name: String): List<Mug>
}}
class Item(var id: Long = 0, val name: String)
@Transactional class Shop(val mugs: Mugs) {{ {service} }}"
    );
    report(&[("Shop.kt", &code)])
}

#[test]
fn an_id_that_cannot_be_null_is_compared_with_zero() {
    for (made, id) in [
        ("mugs.save(Mug(item.id, item.name))", "item.id"),
        (
            "mugs.saveAll(items.map { Mug(it.id, it.name) })",
            "a value of items.map.id",
        ),
    ] {
        let text = kotlin(&format!(
            "fun a(item: Item, items: List<Item>) {{ {made} }}"
        ));
        assert!(text.contains(&format!("if {id} == 0\n")), "{text}");
        assert!(
            text.contains(&format!("if {id} != 0\n")) && !text.contains("null"),
            "{text}"
        );
    }
    let text = kotlin("fun a(id: Long?, name: String) { mugs.save(Mug(id ?: 0, name)) }");
    assert!(text.contains("if id == null || id == 0\n"), "{text}");
    assert!(
        text.contains("insert into mug (name,note,width) values (?,?,?)"),
        "{text}"
    );
}

#[test]
fn a_change_in_an_embedded_value_changes_the_object() {
    for (code, what) in [
        ("mug.size.note = note", "size.note"),
        ("mug.size = Size(1, note)", "size"),
        ("mug.size.width = 1; mugs.save(mug)", ""),
        ("mug.size.note", ""),
    ] {
        let text = kotlin(&format!(
            "fun a(id: Long, note: String?) {{ val mug = mugs.findById(id).orElseThrow(); {code} }}"
        ));
        let note = format!("note: it changes {what} of mug");
        assert_eq!(
            text.contains("note: it changes"),
            !what.is_empty(),
            "{code} {text}"
        );
        assert!(what.is_empty() || text.contains(&note), "{code} {text}");
    }
}

#[test]
fn a_list_that_is_saved_as_a_whole_has_no_note() {
    let change = "val all = mugs.findByName(name); all.forEach { it.name = \"b\" };";
    let saved = kotlin(&format!(
        "fun a(name: String) {{ {change} mugs.saveAll(all) }}"
    ));
    assert!(!saved.contains("note: it changes"), "{saved}");
    let other = kotlin(&format!(
        "fun a(name: String, o: List<Mug>) {{ {change} mugs.saveAll(o) }}"
    ));
    assert!(other.contains("note: it changes name of mug"), "{other}");
}

#[test]
fn an_object_that_is_only_made_if_there_is_none_is_one_case() {
    let model = "package shop;
        @Embeddable class Box { Integer cups; Integer getCups() { return cups; } }
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; String name;
            @Embedded Box box;
            Box orNew() { if (box == null) { box = new Box(); } return box; }
            Box orThis() { if (this.box == null) { this.box = new Box(); } return this.box; } }
        interface Carts extends JpaRepository<Cart, Long> {}";
    for name in ["orNew", "orThis"] {
        let shop = format!(
            "package shop; @Transactional class Shop {{ Carts carts;
                 void a(Cart cart, Long id) {{ if (cart.{name}().getCups() == 3) carts.deleteById(id); }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &shop)]);
        assert!(
            text.contains("if cart.box != null && cart.box.cups == 3\n"),
            "{text}"
        );
    }
}

/// What a field gets counts for the object that was found and for the new one.
#[test]
fn a_change_of_one_of_two_objects_counts_for_both() {
    let one = "Cart cart = carts.findByName(n).orElse(null);
        if (cart == null) { cart = new Cart(); carts.save(cart); }";
    for code in [
        one,
        "Cart cart = carts.findByName(n).orElseGet(() -> carts.save(new Cart()));",
    ] {
        let method = format!("void m(String n) {{ {code} cart.name = \"new\"; }}");
        let all = lines(&method);
        let has = |l: &String| l.starts_with("note: it changes name of cart");
        assert!(all.iter().any(has), "{code} {all:?}");
    }
    // The condition that follows knows it as well.
    let code = format!(
        "void m(String n, Long id) {{ {one} cart.name = \"new\";
         if (cart.name == null) carts.deleteById(id); }}"
    );
    let all = lines(&code);
    assert!(!all.iter().any(|l| l.contains("delete from")), "{all:?}");
}

#[test]
fn a_field_without_a_value_has_the_one_of_its_type() {
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            int cups; boolean isGift; String name; @Builder Cart(String name) { this.name = name; }
            Cart() {} }
        interface Carts extends JpaRepository<Cart, Long> {}";
    for (made, test, is_so) in [
        ("new Cart()", "cart.cups == 0", true),
        ("new Cart()", "cart.isGift", false),
        ("new Cart()", "cart.name == null", true),
        ("Cart.builder().name(n).build()", "cart.cups >= 1", false),
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts;
                 void a(String n) {{ Cart cart = {made}; if ({test}) carts.save(cart); }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &shop)]);
        assert!(!text.contains("null >="), "{made} {test} {text}");
        let is_there = text.contains("insert into cart");
        assert!(
            is_there == is_so || text.contains("  if 0 >= 1\n"),
            "{made} {test} {text}"
        );
    }
}

#[test]
fn lists_that_nobody_has_read_are_not_merged() {
    let find = "Cart cart = carts.findById(id).orElseThrow();";
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            @OneToMany(mappedBy = \"cart\") List<Item> items; List<Item> getItems() { return items; }
            int count() { return items.size(); } }
        @Entity class Item { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            @ManyToOne(fetch = FetchType.LAZY) Cart cart; }
        interface Carts extends JpaRepository<Cart, Long> {}";
    let element = "from item i1_0 where i1_0.id=?";
    for (code, is_there) in [
        (format!("{find} carts.delete(cart);"), false),
        (
            format!("{find} if (cart.getItems().isEmpty()) carts.delete(cart);"),
            true,
        ),
        (
            format!("{find} if (cart.count() == 1) carts.delete(cart);"),
            true,
        ),
        ("carts.delete(given);".into(), true),
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts; void a(Long id, Cart given) {{ {code} }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &shop)]);
        assert_eq!(text.contains(element), is_there, "{code} {text}");
        assert!(
            !is_there || text.contains("for each of cart.items if that was loaded"),
            "{text}"
        );
    }
}

#[test]
fn a_delete_of_its_own_is_told_by_its_parameter() {
    let model = "package shop;
        class Base {} class Rule {}
        @Entity class Cart extends Base { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; }";
    for (declared, given, want) in [
        (
            "long delete(Specification<Cart> which);",
            "Specification<Cart> x",
            "delete c1_0 from cart c1_0 where",
        ),
        (
            "void delete(Rule rule);",
            "Rule x",
            "unknown: what delete() of a Rule does",
        ),
        (
            "void delete(Cart cart);",
            "Cart x",
            "delete from cart where id=?",
        ),
        ("", "Cart x", "delete from cart where id=?"),
    ] {
        let model =
            format!("{model} interface Carts extends JpaRepository<Cart, Long> {{ {declared} }}");
        let shop = format!(
            "package shop; class Shop {{ Carts carts; void a({given}) {{ carts.delete(x); }} }}"
        );
        let text = report(&[("Cart.java", &model), ("Shop.java", &shop)]);
        assert!(text.contains(want), "{declared} {text}");
    }
}

#[test]
fn an_empty_embedded_value_is_the_same_as_none() {
    let model = "package shop;
        @Embeddable class Place { String row; void setRow(String row) { this.row = row; } }
        @Entity class Ticket { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            @Embedded Place place; void setPlace(Place place) { this.place = place; }
            Place getPlace() { if (place == null) { place = new Place(); } return place; } }
        interface Tickets extends JpaRepository<Ticket, Long> {}";
    for (code, note) in [
        ("ticket.getPlace();", None),
        (
            "ticket.getPlace().setRow(row);",
            Some("it changes place.row of ticket"),
        ),
        (
            "ticket.setPlace(new Place());",
            Some("it changes place of ticket"),
        ),
        (
            "Place p = new Place(); p.setRow(row); ticket.setPlace(p);",
            Some("it changes place of ticket"),
        ),
    ] {
        let shop = format!(
            "package shop; @Transactional class Shop {{ Tickets tickets; void a(Long id, String row) {{
                 Ticket ticket = tickets.findById(id).orElseThrow(); {code} }} }}"
        );
        let text = report(&[("Ticket.java", model), ("Shop.java", &shop)]);
        assert_eq!(
            text.contains("note: it changes"),
            note.is_some(),
            "{code} {text}"
        );
        assert!(note.is_none_or(|note| text.contains(note)), "{code} {text}");
    }
}

#[test]
fn an_object_that_is_made_under_a_condition_has_no_other_case() {
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
            String name; String note; }
        class Plan { String name; String note; }
        interface Carts extends JpaRepository<Cart, Long> {}";
    let shop = "package shop; class Shop { Carts carts;
        Plan plan(String a) { if (a == null) { throw new IllegalStateException(); }
            Plan plan = new Plan(); plan.name = a; if (a.isEmpty()) { plan.note = a; } return plan; }
        void name(String a) { Plan plan = plan(a); if (plan.name.length() > 3) carts.deleteById(1L); }
        void note(String a) { Plan plan = plan(a); if (plan.note == null) carts.deleteById(1L); } }";
    let text = report(&[("Cart.java", model), ("Shop.java", shop)]);
    let of = |name: &str| {
        let start = text.find(&format!("Shop.{name}\n"));
        start.map_or("", |at| text[at..].split("\n\n").next().unwrap())
    };
    assert!(
        of("name").contains("  if a != null && a.length() > 3\n"),
        "{text}"
    );
    assert!(
        of("note").contains("  if a != null && !a.isEmpty()\n"),
        "{text}"
    );
}

#[test]
fn a_change_has_a_note_however_the_object_was_found() {
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; String name;
            void setName(String name) { this.name = name; } String getName() { return name; }
            void rename(String name) { setName(name); } }
        interface Carts extends JpaRepository<Cart, Long> { Optional<Cart> findByName(String name);
            @Query(\"select c from Cart c where c.name = ?1\") List<Cart> named(String name); }
        @Service class Finder { Carts carts; Cart load(String n) { return carts.findByName(n).orElseThrow(); } }";
    for (annotation, code, is_there) in [
        (
            "",
            "carts.findByName(n).orElseThrow().setName(\"b\");",
            true,
        ),
        ("", "carts.findByName(n).orElseThrow().rename(\"b\");", true),
        (
            "",
            "for (Cart cart : carts.named(n)) { cart.name = \"b\"; }",
            true,
        ),
        ("", "Cart cart = finder.load(n); cart.setName(\"b\");", true),
        ("", "Cart cart = own(n); cart.setName(\"b\");", true),
        ("", "carts.findByName(n).orElseThrow().getName();", false),
        (
            "@Transactional(readOnly = true)",
            "carts.findByName(n).orElseThrow().setName(\"b\");",
            false,
        ),
        (
            "@Transactional(readOnly = false)",
            "carts.findByName(n).orElseThrow().setName(\"b\");",
            true,
        ),
    ] {
        let shop = format!(
            "package shop; @Transactional class Shop {{ Carts carts; Finder finder;
                 private Cart own(String n) {{ return carts.findByName(n).orElseThrow(); }}
                 {annotation} void a(String n) {{ {code} }} }}"
        );
        let text = report(&[("Cart.java", model), ("Shop.java", &shop)]);
        let note = "Shop.a\n  note: it changes name of cart";
        assert_eq!(text.contains(note), is_there, "{annotation} {code} {text}");
    }
}

#[test]
fn an_interface_can_say_which_methods_only_read() {
    let model = "package shop;
        @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; String name;
            void setName(String name) { this.name = name; } }
        interface Carts extends JpaRepository<Cart, Long> {}
        @Transactional(readOnly = true) interface Shop { @Transactional void write(Long id); void read(Long id); }";
    let change = "{ carts.findById(id).orElseThrow().setName(\"b\"); }";
    let shop = format!(
        "package shop; class ShopImpl implements Shop {{ Carts carts;
             public void write(Long id) {change} public void read(Long id) {change} }}"
    );
    let text = report(&[("Cart.java", model), ("ShopImpl.java", &shop)]);
    assert!(
        text.contains("ShopImpl.write\n  note: it changes name"),
        "{text}"
    );
    assert!(!text.contains("ShopImpl.read\n  note:"), "{text}");
}

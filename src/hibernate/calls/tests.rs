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
    let many: String = (0..200)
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
                if !line.starts_with("--")
                    && !again
                    && !is_later(line)
                    && any.iter().all(|(_, sql)| sql != line)
                {
                    let _ = writeln!(wrong, "{function} [{state}] not printed: {line}");
                }
            }
            for (when, sql) in printed(&own, false, dialect) {
                // What the session has already is not loaded by its id.
                let is_there = sql.ends_with(" from purchase_line pl1_0 where pl1_0.id=?");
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

const END: &str = "at the end of the transaction";

/// What the end of the transaction writes, after the line that says so.
fn at_the_end(methods: &str) -> Vec<String> {
    let mut lines = lines(methods).into_iter();
    lines.by_ref().find(|line| line == END);
    lines.collect()
}

#[test]
fn the_end_of_the_transaction_writes_what_nobody_saves() {
    let find = "Cart cart = carts.findById(id).orElseThrow();";
    let new = ["for each new one of cart.items", NEW_ITEM];
    let none: [&str; 0] = [];
    for (code, want) in [
        (
            format!("{find} cart.setName(name);"),
            &["if name of cart changed", UPDATE][..],
        ),
        (
            format!("{find} cart.name = name;"),
            &["if name of cart changed", UPDATE],
        ),
        (format!("{find} cart.add(new Item());"), &new),
        (
            "Cart cart = carts.save(new Cart()); cart.add(new Item());".into(),
            &new,
        ),
        (
            "for (Cart cart : carts.findAll()) cart.setName(name);".into(),
            &["for each of carts whose name changed", UPDATE],
        ),
        (
            format!("{find} for (Item item : cart.getItems()) item.setCart(null);"),
            &[
                "for each of items whose cart changed",
                "update item set cart_id=? where id=?",
            ],
        ),
        (
            format!("{find} BeanUtils.copyProperties(other, cart);"),
            &[
                "for each new one of cart.items",
                NEW_ITEM,
                "then if something in cart changed",
                UPDATE,
                "then for each of cart.items that changed",
                "update item set cart_id=? where id=?",
            ],
        ),
        // Nothing takes the items out of their table, since the mapping does not say so.
        (format!("{find} cart.getItems().clear();"), &none),
        // These are saved, or nobody changes them.
        (
            format!("{find} cart.setName(name); carts.save(cart);"),
            &none,
        ),
        (
            format!("{find} cart.setName(name); carts.saveAll(List.of(cart));"),
            &none,
        ),
        (format!("{find} carts.delete(cart);"), &none),
        (format!("{find} cart.getName();"), &none),
        ("Cart cart = new Cart(); cart.setName(name);".into(), &none),
        (
            format!("{find} cart.setName(name); throw new IllegalStateException();"),
            &none,
        ),
    ] {
        let lines = at_the_end(&format!("void m(Long id, String name) {{ {code} }}"));
        assert_eq!(lines, want, "{code}");
    }
}

#[test]
fn a_query_writes_what_waits_if_it_needs_the_table() {
    let find = "Cart cart = carts.findById(id).orElseThrow(); cart.setName(n);";
    let before = "before this query";
    for (code, head) in [
        ("carts.count();", before),
        ("carts.findByName(n);", before),
        ("carts.findById(other);", END),
        ("carts.flush();", "with this flush"),
        ("", END),
    ] {
        let lines = lines(&format!(
            "void m(Long id, Long other, String n) {{ {find} {code} }}"
        ));
        let at = lines.iter().position(|l| l == "if name of cart changed");
        let at = at.unwrap_or_else(|| panic!("{code} {lines:?}"));
        assert_eq!(lines[at - 1], head, "{code}");
        assert_eq!(lines.iter().filter(|l| *l == UPDATE).count(), 1, "{code}");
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
        let flush = format!("  {END}\n  if {what} of mug changed\n");
        assert_eq!(text.contains(END), !what.is_empty(), "{code} {text}");
        assert!(what.is_empty() || text.contains(&flush), "{code} {text}");
    }
}

#[test]
fn a_field_can_have_the_name_of_what_it_is_made_from() {
    let code = "package shop
import jakarta.persistence.*
@MappedSuperclass abstract class Base(id: Long?) {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY)
    val id: Long? = if (id == 0L) null else id
}
@Entity class Cart(id: Long?, var name: String) : Base(id)
interface Carts : JpaRepository<Cart, Long>
class Shop(val carts: Carts) { fun a(name: String) { carts.save(Cart(null, name)) } }";
    let text = report(&[("Shop.kt", code)]);
    assert!(
        text.contains("insert into cart (name) values (?)"),
        "{text}"
    );
    assert!(!text.contains("too much"), "{text}");
}

#[test]
fn a_checked_error_does_not_stop_the_commit() {
    let find = "val mug = mugs.findById(id).orElseThrow(); mug.name = name;";
    for (annotation, error, is_written) in [
        ("", "IllegalStateException()", false),
        ("", "java.io.IOException()", true),
        (
            "@Transactional(rollbackFor = [Exception::class])",
            "java.io.IOException()",
            false,
        ),
        (
            "@Transactional(noRollbackFor = [IllegalStateException::class])",
            "IllegalStateException()",
            true,
        ),
    ] {
        let text = kotlin(&format!(
            "{annotation} fun a(id: Long, name: String) {{ {find} throw {error} }}"
        ));
        assert_eq!(
            text.contains(END),
            is_written,
            "{annotation} {error} {text}"
        );
    }
}

#[test]
fn a_list_that_is_saved_as_a_whole_is_not_told_twice() {
    let change = "val all = mugs.findByName(name); all.forEach { it.name = \"b\" };";
    let saved = kotlin(&format!(
        "fun a(name: String) {{ {change} mugs.saveAll(all) }}"
    ));
    assert!(!saved.contains(END), "{saved}");
    let other = kotlin(&format!(
        "fun a(name: String, o: List<Mug>) {{ {change} mugs.saveAll(o) }}"
    ));
    let flush = "for each of mugs whose name changed\n";
    assert!(other.contains(flush), "{other}");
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
        let all = at_the_end(&method);
        assert_eq!(all, ["if name of cart changed", UPDATE], "{code}");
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
            Some("if place.row of ticket changed"),
        ),
        (
            "ticket.setPlace(new Place());",
            Some("if place of ticket changed"),
        ),
        (
            "Place p = new Place(); p.setRow(row); ticket.setPlace(p);",
            Some("if place of ticket changed"),
        ),
    ] {
        let shop = format!(
            "package shop; @Transactional class Shop {{ Tickets tickets; void a(Long id, String row) {{
                 Ticket ticket = tickets.findById(id).orElseThrow(); {code} }} }}"
        );
        let text = report(&[("Ticket.java", model), ("Shop.java", &shop)]);
        assert_eq!(text.contains(END), note.is_some(), "{code} {text}");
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
fn a_change_is_written_however_the_object_was_found() {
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
        let flush = format!("Shop.a\n  {END}\n");
        assert_eq!(
            text.contains(&flush),
            is_there,
            "{annotation} {code} {text}"
        );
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
        text.contains(&format!("ShopImpl.write\n  {END}\n")),
        "{text}"
    );
    assert!(!text.contains("ShopImpl.read\n"), "{text}");
}

/// What the lists have for some files, without what stands in front of them.
fn order(files: &[(&str, &str)]) -> String {
    let mut program = crate::program::Program::default();
    for (path, text) in files {
        let id = crate::program::FileId(program.files.len() as u32);
        let file = crate::frontend::parse(path, text, id).unwrap();
        assert_eq!(file.errors, [], "{path}");
        program.files.push(file);
    }
    let (orders, _) = crate::hibernate::orders(&program, Dialect::MySql);
    let text = crate::order::report(&program, &orders, &[], 0);
    let start = text.find("\n\n").map_or(0, |at| at + 2);
    text[start..].to_string()
}

const NAMED: &str = "package shop; import jakarta.persistence.EntityManager;
    @Entity class Cart { @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; String name;
        void setName(String name) { this.name = name; } }
    interface Carts extends JpaRepository<Cart, Long>, Own { List<Cart> findByName(String name); }
    interface Own { void own(String name); }
    class OwnImpl implements Own { EntityManager em;
        public void own(String name) { em.createQuery(\"select c from Cart c\").getResultList(); } }";

/// A copy of a list has something in it if the list has.
#[test]
fn copies_of_lists_can_be_empty_or_not() {
    for (code, sent) in [
        ("List<Cart> all = new ArrayList<>(some(ok));", 2),
        ("Set<Cart> all = new HashSet<>(some(ok));", 2),
        (
            "List<Cart> all = new ArrayList<>(); all.addAll(some(ok));",
            2,
        ),
        ("List<Long> all = new ArrayList<>(ids);", 2),
        ("List<Long> all = new ArrayList<>(); all.addAll(ids);", 2),
        ("List<Long> all = new ArrayList<>(10);", 1),
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts;
                List<Cart> some(boolean ok) {{ if (!ok) return List.of(); return carts.findByName(\"a\"); }}
                @Transactional public void f(boolean ok, List<Long> ids) {{
                    {code}
                    if (all.isEmpty()) {{ carts.count(); return; }}
                    carts.count(); }} }}"
        );
        let text = order(&[("Cart.java", NAMED), ("Shop.java", &shop)]);
        let count = text.matches("select count(*) from cart c1_0").count();
        assert_eq!(count, sent, "{code}\n{text}");
    }
}

/// `all.isEmpty()` and `all.get(0).isOpen()` are not the same question, although nothing is
/// known about `all`.
#[test]
fn what_comes_from_something_unknown_differs() {
    let shop = "package shop; class Shop { Carts carts; EntityManager em;
        List<Cart> odd() { return new JPASQLQuery<>(em, t).select(QCart.cart).from(QCart.cart).fetch(); }
        @Transactional public void first() {
            List<Cart> all = odd();
            if (all.isEmpty()) throw new IllegalStateException();
            if (all.get(0).isOpen()) carts.count(); }
        @Transactional public void only() {
            List<Cart> all = odd();
            if (all.size() == 1) { if (!all.get(0).isOpen()) carts.count(); } } }";
    let text = order(&[("Cart.java", NAMED), ("Shop.java", shop)]);
    for line in [6, 9] {
        let sent = format!("Shop.java:{line}  select count(*) from cart c1_0");
        assert!(text.contains(&sent), "{text}");
    }
}

/// Nobody knows whether a loop has a round, so a list that it fills can be empty.
#[test]
fn a_list_that_a_loop_fills_can_be_empty() {
    for code in [
        "for (Long id : ids) { all.add(id); }",
        "ids.forEach(id -> all.add(id));",
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts;
                @Transactional public void f(List<Long> ids) {{
                    List<Long> all = new ArrayList<>();
                    {code}
                    if (all.isEmpty()) {{ carts.count(); return; }}
                    carts.findAll(); }} }}"
        );
        let text = order(&[("Cart.java", NAMED), ("Shop.java", &shop)]);
        let want = "
  if !(the loop at line 4 runs)
    Shop.java:5  select count(*) from cart c1_0
  if the loop at line 4 runs
    Shop.java:6  select c1_0.id,c1_0.name from cart c1_0
";
        assert!(text.contains(want), "{text}");
    }
}

#[test]
fn a_list_has_what_other_functions_send() {
    let find = "select c1_0.id,c1_0.name from cart c1_0";
    let services = "package shop;
        class Names { Carts carts;
            @Async @Transactional public void later(Long id) { carts.findById(id).orElseThrow().setName(\"b\"); }
            @Transactional public void now(Long id) { carts.findById(id).orElseThrow().setName(\"b\"); } }
        interface Rule { void check(String n); }
        class First implements Rule { Carts carts; public void check(String n) { carts.findByName(n); } }
        class Second implements Rule { public void check(String n) { } }";
    for (code, want) in [
        (
            "names.later(id); carts.count();",
            format!(
                "  in a transaction of its own and in another thread, Names.later
    Names.java:3  {find} where c1_0.id=?
    at the end of the transaction
      Names.java:3  update cart set name=? where id=?  -- if name of cart changed
  Shop.java:2  select count(*) from cart c1_0
"
            ),
        ),
        // The query needs what the other function has changed.
        (
            "names.now(id); carts.count();",
            format!(
                "  Names.java:4  {find} where c1_0.id=?
  before this query
    Names.java:4  update cart set name=? where id=?  -- if name of cart changed
  Shop.java:2  select count(*) from cart c1_0
"
            ),
        ),
        (
            "rule.check(n);",
            format!(
                "  if rule == First
    Names.java:6  {find} where c1_0.name=?
"
            ),
        ),
        ("carts.own(n);", format!("  Cart.java:7  {find}\n")),
        (
            "carts.findById(id); if (n != null) { all(id, null); }",
            format!(
                "  Shop.java:2  {find} where c1_0.id=?
  if n != null
    note: all calls itself here, so the same can follow again
"
            ),
        ),
        (
            "carts.count(); carts.other(n);",
            "  Shop.java:2  select count(*) from cart c1_0
  Shop.java:2  not understood: what Carts.other sends\n"
                .into(),
        ),
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts; Names names; Rule rule;
                 @Transactional public void all(Long id, String n) {{ {code} }} }}"
        );
        let text = order(&[
            ("Cart.java", NAMED),
            ("Names.java", services),
            ("Shop.java", &shop),
        ]);
        let start = text.find("Shop.all\n  in one transaction\n");
        let start = start.unwrap_or_else(|| panic!("{code}\n{text}"));
        let own = text[start..].split("\n\n").next().unwrap();
        let own = own.split_once("transaction\n").unwrap().1;
        assert_eq!(own.trim_end(), want.trim_end(), "{code}");
    }
}

#[test]
fn a_transaction_that_only_reads_writes_less() {
    let writer = "package shop; class Writer { Carts carts;
        @Transactional public void rename(Long id) { carts.findById(id).orElseThrow().setName(\"b\"); } }";
    for (code, want, never) in [
        // The database gives the id with the insert, so that cannot wait.
        (
            "carts.save(new Cart());",
            "insert into cart (name) values (?)",
            "note:",
        ),
        (
            "Cart cart = carts.findById(id).orElseThrow(); cart.setName(\"b\"); carts.save(cart);",
            "note: Carts.save writes nothing, since the transaction only reads",
            "update cart set name=? where id=?\n  called in Shop.java",
        ),
        (
            "carts.deleteById(id);",
            "note: the rest is not written, since the transaction only reads",
            "delete from cart",
        ),
        (
            "writer.rename(id);",
            "note: what Writer.rename changes is not written here, since the transaction around it \
             only reads",
            "note: nothing",
        ),
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts; Writer writer;
                 @Transactional(readOnly = true) public void show(Long id) {{ {code} }} }}"
        );
        let text = report(&[
            ("Cart.java", NAMED),
            ("Writer.java", writer),
            ("Shop.java", &shop),
        ]);
        assert!(text.contains(want), "{code} {text}");
        assert!(!text.contains(never), "{code} {text}");
    }
}

#[test]
fn a_function_for_every_repository_can_call_another_one() {
    let shared = "package shop.util
        fun <T, ID> CrudRepository<T, ID>.maybe(id: ID): T? = findById(id).orElse(null)
        fun <T, ID> CrudRepository<T, ID>.one(id: ID): T = maybe(id)!!";
    let shop = "package shop
        import shop.util.one
        @Entity class Cart(var name: String, @Id val id: Long)
        interface Carts : JpaRepository<Cart, Long>
        @Service class Shop(private val carts: Carts) {
            @Transactional fun change(id: Long) { carts.one(id).name = \"b\" }
            fun read(id: Long) = carts.one(id)
        }";
    let files = [("Shared.kt", shared), ("Shop.kt", shop)];
    let select = "from cart c1_0 where c1_0.id=?";
    let text = order(&files);
    for function in ["Shop.change\n", "Shop.read\n"] {
        let own = text.split("\n\n").find(|own| own.contains(function));
        assert!(own.is_some_and(|own| own.contains(select)), "{text}");
    }
    let text = report(&files);
    assert!(text.contains(select), "{text}");
    assert!(text.contains("update cart set name=? where id=?"), "{text}");
    // Nobody can say what these ask for on their own.
    assert!(!text.contains("unknown"), "{text}");
}

#[test]
fn a_repository_can_have_functions_of_its_own() {
    let shop = |id: &str, more: &str, code: &str| {
        format!(
            "package shop
             @Entity class Cart(var name: String, @Id {id})
             interface Carts : JpaRepository<Cart, Long> {{ fun findByName(name: String): Cart? }}
             {more}
             @Service class Shop(private val carts: Carts) {{
                 @Transactional fun change(id: Long, name: String) {{ {code} }}
             }}"
        )
    };
    let number = "@GeneratedValue(strategy = GenerationType.IDENTITY) val id: Long = 0";
    for (more, by) in [
        (
            "fun Carts.one(id: Long) = findByIdOrNull(id) ?: throw IllegalStateException()",
            "id",
        ),
        (
            "fun Carts.one(id: Long) = this.findByIdOrNull(id) ?: throw IllegalStateException()",
            "id",
        ),
        (
            "fun Carts.one(name: String) = findByName(name) ?: throw IllegalStateException()",
            "name",
        ),
        (
            "fun one(carts: Carts, id: Long) = carts.findById(id).get()",
            "id",
        ),
        // These have no entity of their own. The report has it with who calls them.
        (
            "fun <T, ID> CrudRepository<T, ID>.one(id: ID): T = findById(id).orElseThrow()",
            "id",
        ),
        (
            "inline fun <reified T, ID> JpaRepository<T, ID>.one(id: ID): T {
                 return findByIdOrNull(id) ?: throw IllegalStateException()
             }",
            "id",
        ),
    ] {
        let code = match more.contains(".one(") {
            true => format!("carts.one({by}).name = \"b\""),
            false => "one(carts, id).name = \"b\"".into(),
        };
        let files = shop(number, more, &code);
        let text = order(&[("Shop.kt", &files)]);
        let own = text.split("\n\n").find(|own| own.contains("Shop.change\n"));
        let own = own.unwrap_or_else(|| panic!("{more}\n{text}"));
        assert!(
            own.contains(&format!("from cart c1_0 where c1_0.{by}=?")),
            "{more} {own}"
        );
        assert!(
            own.contains("update cart set name=? where id=?"),
            "{more} {own}"
        );
        let text = report(&[("Shop.kt", &files)]);
        assert!(text.contains("update cart set name=?"), "{more} {text}");
        assert!(
            text.contains(&format!("from cart c1_0 where c1_0.{by}=?")),
            "{more} {text}"
        );
    }
    // A new one is never null.
    let code = "carts.save(Cart(name, UUID.randomUUID()))";
    let text = order(&[("Shop.kt", &shop("val id: UUID", "", code))]);
    assert!(text.contains("insert into cart"), "{text}");
    assert!(!text.contains("null"), "{text}");
}

#[test]
fn a_query_of_the_code_gives_an_object_to_change() {
    let query = "carts.createQuery(\"select c from Cart c where c.id = 1\", Cart.class)";
    let reader = format!(
        "package shop; import jakarta.persistence.EntityManager; class Reader {{ EntityManager carts;
             public Cart one() {{ return {query}.getSingleResult(); }} }}"
    );
    let front =
        "package shop; class Front { Reader reader; public Cart first() { return reader.one(); } }";
    let shop = "package shop; class Shop { Front front;
        @Transactional public void change() { front.first().setName(\"b\"); } }";
    let files = [
        ("Cart.java", NAMED),
        ("Reader.java", &reader),
        ("Front.java", front),
        ("Shop.java", shop),
    ];
    let text = report(&files);
    let want = "Shop.change\n  at the end of the transaction\n  if name of cart changed\n  update cart set name=?";
    assert!(text.contains(want), "{text}");
}

#[test]
fn a_helper_without_a_transaction_changes_for_its_caller() {
    for (helper, code) in [
        (
            "void set(Long id) { carts.findById(id).orElseThrow().setName(\"b\"); }",
            "helper.set(id);",
        ),
        (
            "void set(Cart cart) { cart.setName(\"b\"); }",
            "helper.set(carts.findById(id).orElseThrow());",
        ),
        (
            "void all(Long id) { set(id); }
             void set(Long id) { carts.findById(id).orElseThrow().setName(\"b\"); }",
            "helper.all(id);",
        ),
    ] {
        let helper = format!("package shop; class Helper {{ Carts carts; {helper} }}");
        let shop = |tx: &str| {
            format!(
                "package shop; class Shop {{ Carts carts; Helper helper;
                     {tx} public void change(Long id) {{ {code} }} }}"
            )
        };
        for (tx, is_written) in [("@Transactional", true), ("", false)] {
            let text = report(&[
                ("Cart.java", NAMED),
                ("Helper.java", &helper),
                ("Shop.java", &shop(tx)),
            ]);
            let is_there = text.contains("Shop.change\n  at the end of the transaction\n");
            assert_eq!(is_there, is_written, "{code} {text}");
            assert_eq!(text.contains("update cart"), is_written, "{code} {text}");
        }
    }
}

#[test]
fn a_class_implements_the_interface_that_its_file_names() {
    let text = order(&[
        ("Cart.java", NAMED),
        (
            "other/Carts.java",
            "package other; interface Carts { Object findById(Long id); }",
        ),
        (
            "other/CartsOfOther.java",
            "package other; class CartsOfOther implements Carts {
                 public Object findById(Long id) { return null; } }",
        ),
        (
            "Shop.java",
            "package shop; class Shop { Carts carts;
                 @Transactional public void change(Long id) {
                     carts.findById(id).orElseThrow().setName(\"b\"); } }",
        ),
    ]);
    assert!(text.contains("update cart set name=? where id=?"), "{text}");
}

#[test]
fn the_text_of_an_error_can_send_something() {
    let other = "package shop; class Other { Carts carts;
        String name(Long id) { return carts.findById(id).orElseThrow().toString(); } }";
    let shop = "package shop; class Shop { Carts carts; Other other;
        public void drop(Long id, int n) {
            if (n > 1) { throw new IllegalStateException(\"no \" + other.name(id)); }
            carts.deleteById(id); } }";
    let text = order(&[
        ("Cart.java", NAMED),
        ("Other.java", other),
        ("Shop.java", shop),
    ]);
    let want = "Shop.drop
  without a transaction of its own
  if n > 1
    Other.java:2  select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
  Shop.java:4  select";
    assert!(text.contains(want), "{text}");
}

#[test]
fn a_class_without_a_name_is_followed_like_a_lambda() {
    let shop = "package shop; import jakarta.persistence.EntityManager;
        class Shop { Carts carts; Context context;
            public void change(Long id) {
                TransactionTemplate template = context.getBean(TransactionTemplate.class);
                template.execute(new TransactionCallbackWithoutResult() {
                    protected void doInTransactionWithoutResult(TransactionStatus status) {
                        carts.findById(id).orElseThrow().setName(\"b\");
                        rows(context.unknown());
                    } });
            }
            private void rows(EntityManager em) { em.createQuery(\"select c from Cart c\").getResultList(); } }";
    let text = order(&[("Cart.java", NAMED), ("Shop.java", shop)]);
    let want = "Shop.change
  without a transaction of its own
  in a transaction of its own
    Shop.java:7  select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
    before this query
      Shop.java:7  update cart set name=? where id=?  -- if name of cart changed
    Shop.java:11  select c1_0.id,c1_0.name from cart c1_0";
    assert!(text.contains(want), "{text}");
}

#[test]
fn a_value_with_an_effect_counts_wherever_it_stands() {
    let cart = "package shop; @Entity class Cart {
        @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id; int count;
        int up() { return ++count; } }
        interface Carts extends JpaRepository<Cart, Long> {}";
    for code in [
        "return cart.up();",
        "use(cart.up());",
        "int x = cart.up() | 1;",
        "if (cart.up() > 3) { use(1); }",
        "int x = array[cart.count++];",
        "boolean x = List.of(cart).stream().anyMatch(c -> c.up() > 3);",
        "Object x = Optional.of(cart).map(Cart::up);",
        "Object x = new Object() { int a = cart.up(); };",
        "int[] x = new int[cart.up()];",
    ] {
        let shop = format!(
            "package shop; class Shop {{ Carts carts; int[] array;
                 @Transactional public Object change(Long id) {{
                     Cart cart = carts.findById(id).orElseThrow(); {code} }} }}"
        );
        let text = report(&[("Cart.java", cart), ("Shop.java", &shop)]);
        assert!(
            text.contains("update cart set count=? where id=?"),
            "{code} {text}"
        );
    }
    for code in [
        "return cart.up()",
        "use(cart.count++)",
        "val x = -cart.up()",
        "val x = !cart.isFull()",
        "val x = array[cart.count++]",
        "val x = -cart.count++",
        "val x = 1 or cart.up()",
        "val x = listOf(cart).any { it.up() > 3 }",
        "val x = object : Any() { val a = cart.up() }",
        "run(object : Runnable { override fun run() { cart.up() } })",
        "val x = \"a ${cart.up()}\"",
    ] {
        let shop = "package shop
             @Entity class Cart(var count: Int) {
                 @Id @GeneratedValue(strategy = GenerationType.IDENTITY) val id: Long? = null
                 fun up() = ++count
                 fun isFull(): Boolean { return count++ > 3 } }
             interface Carts : JpaRepository<Cart, Long>
             @Service class Shop(private val carts: Carts, private val array: IntArray) {
                 @Transactional fun change(id: Long): Any? {
                     val cart = carts.findById(id).get()
                     CODE
                     return null
                 }
             }"
        .replace("CODE", code);
        let text = report(&[("Shop.kt", &shop)]);
        assert!(text.contains("update cart set count=?"), "{code} {text}");
    }
}

#[test]
fn an_object_inside_of_a_row_is_in_the_session() {
    let shop = |ty: &str, get: &str| {
        format!(
            "package shop; import com.querydsl.jpa.impl.JPAQueryFactory; import static shop.QCart.cart;
             class Shop {{ JPAQueryFactory queries;
                 @Transactional public void change() {{
                     {ty} row = queries.select({}).from(cart).fetchOne();
                     {get}.setName(\"b\"); }} }}",
            match ty {
                "Tuple" => "cart, cart.id",
                _ => "new QCounted(cart, cart.id)",
            }
        )
    };
    for (ty, get) in [("Counted", "row.getCart()"), ("Tuple", "row.get(cart)")] {
        let text = report(&[("Cart.java", NAMED), ("Shop.java", &shop(ty, get))]);
        assert!(text.contains("update cart set name=?"), "{ty} {text}");
    }
}

#[test]
fn a_function_for_unknown_code_does_not_have_to_run() {
    for code in [
        "val x = names.ifEmpty { throw IllegalStateException() }",
        "require(n > 1) { throw IllegalStateException() }",
        "val x = requireNotNull(other) { throw IllegalStateException() }",
        "other.unknown { throw IllegalStateException() }",
    ] {
        let shop = format!(
            "package shop
             @Entity class Cart(var name: String, @Id val id: Long)
             interface Carts : JpaRepository<Cart, Long>
             @Service class Shop(private val carts: Carts, private val other: String?) {{
                 @Transactional fun change(id: Long, n: Int, names: List<String>) {{
                     carts.findById(id).get().name = \"b\"
                     {code}
                 }}
             }}"
        );
        let text = report(&[("Shop.kt", &shop)]);
        assert!(text.contains("update cart set name=?"), "{code} {text}");
    }
}

/// What is loaded because the code reads it, by the lines of the methods `f` with these bodies.
fn read_later(bodies: &[&str]) -> Vec<Vec<String>> {
    let model = "package shop;
        @Entity class Person { private Long id; String name;
            @Id public Long getId() { return id; } public String getName() { return name; } }
        @Entity class Tag { @Id Long id; @ManyToOne(fetch = FetchType.LAZY) Note note; String text;
            String getText() { return text; } }
        @Entity class Note { @Id Long id; @ManyToOne(fetch = FetchType.LAZY) Person author;
            @OneToMany(mappedBy = \"note\") List<Tag> tags;
            Person getAuthor() { return author; } List<Tag> getTags() { return tags; } }
        interface Notes extends JpaRepository<Note, Long>, Own { List<Note> findByIdGreaterThan(Long id);
            @EntityGraph(attributePaths = \"author\") List<Note> findByIdLessThan(Long id);
            @Query(\"select n from Note n join fetch n.tags t\") List<Note> withTags(); }
        interface Own { List<Note> plain(); List<Note> withAuthor(); List<Note> somehow(); }";
    let own = "package shop; import com.querydsl.jpa.impl.JPAQueryFactory; import static shop.QNote.note;
        class OwnImpl implements Own { JPAQueryFactory q;
            public List<Note> plain() { return q.selectFrom(note).fetch(); }
            public List<Note> withAuthor() { return q.selectFrom(note).join(note.author).fetchJoin().fetch(); }
            public List<Note> somehow() { return elsewhere.find(); } }";
    let functions = bodies
        .iter()
        .enumerate()
        .map(|(n, body)| format!("@Transactional public Object f{n}(Long id) {{ {body} }}\n"));
    let shop = format!(
        "package shop; class Shop {{ Notes notes;\n{}}}",
        functions.collect::<String>()
    );
    let files = [
        ("Note.java", model),
        ("OwnImpl.java", own),
        ("Shop.java", &shop),
    ];
    let text = report(&files);
    let blocks: Vec<&str> = text.split("\n\n").collect();
    let of = |n: usize| {
        let place = format!("Shop.java:{} Shop.f{n}\n", n + 2);
        let own = blocks.iter().filter(|block| block.starts_with(&place));
        let lines = own.flat_map(|block| block.lines());
        let lines = lines.filter(|line| line.contains("loaded yet"));
        lines.map(|line| line.trim().to_string()).collect()
    };
    (0..bodies.len()).map(of).collect()
}

#[test]
fn what_the_code_reads_is_loaded_then() {
    const AUTHOR: &str = "for each distinct note.author_id that is not null and not loaded yet";
    const TAGS: &str = "for each distinct note.id whose tags are not loaded yet";
    let one = |what: &str| format!("if notes.findById(id).get().{what} is not loaded yet");
    let unsure = format!("{AUTHOR}, unless it came with the query");
    let cases: Vec<(&str, Vec<String>)> = vec![
        (
            "return notes.findById(id).get().getAuthor().getName();",
            vec![one("author")],
        ),
        // A stand-in knows its id, wherever the annotation is.
        (
            "return notes.findById(id).get().getAuthor().getId();",
            vec![],
        ),
        (
            "Note n = notes.findById(id).get(); if (n.getAuthor() == null) return 0; return n.getAuthor().getName();",
            vec![one("author")],
        ),
        ("return notes.findById(id).get().getTags();", vec![]),
        (
            "return notes.findById(id).get().getTags().size();",
            vec![one("tags")],
        ),
        // The other side has the key.
        (
            "notes.findById(id).get().getTags().add(new Tag()); return 0;",
            vec![],
        ),
        (
            "for (Note n : notes.findByIdGreaterThan(id)) n.getTags().size(); return 0;",
            vec![TAGS.into()],
        ),
        (
            "return notes.findByIdGreaterThan(id).stream().map(n -> n.getAuthor().getName()).toList();",
            vec![AUTHOR.into()],
        ),
        (
            "return notes.findByIdLessThan(id).stream().map(n -> n.getAuthor().getName()).toList();",
            vec![],
        ),
        (
            "for (Note n : notes.withTags()) n.getTags().size(); return 0;",
            vec![],
        ),
        (
            "return notes.plain().stream().map(n -> n.getAuthor().getName()).toList();",
            vec![AUTHOR.into()],
        ),
        (
            "return notes.withAuthor().stream().map(n -> n.getAuthor().getName()).toList();",
            vec![],
        ),
        (
            "return notes.somehow().stream().map(n -> n.getAuthor().getName()).toList();",
            vec![unsure],
        ),
    ];
    let bodies: Vec<&str> = cases.iter().map(|(body, _)| *body).collect();
    for ((body, want), found) in cases.iter().zip(read_later(&bodies)) {
        assert_eq!(&found, want, "{body}");
    }
}

/// A change with QueryDSL is sent by `execute()`.
#[test]
fn a_list_has_the_changes_of_querydsl() {
    let own = "package shop; import com.querydsl.jpa.impl.JPAQueryFactory; import static shop.QCart.cart;
        interface More { void removeAll(String name); }
        interface Baskets extends JpaRepository<Cart, Long>, More {}
        class MoreImpl implements More { JPAQueryFactory q;
            public void removeAll(String name) { q.delete(cart).where(cart.name.eq(name)).execute(); } }";
    let shop = "package shop; class Shop { Baskets baskets;
        @Transactional public void f(String name) { baskets.count(); baskets.removeAll(name); } }";
    let text = order(&[
        ("Cart.java", NAMED),
        ("More.java", own),
        ("Shop.java", shop),
    ]);
    let of = text.split("\n\n").find(|list| list.contains("Shop.f\n"));
    let of = of.unwrap_or_default();
    assert!(
        of.contains("More.java:5  delete ") && of.contains("count(*)"),
        "{text}"
    );
}

/// After a transaction only a web request still has a session.
#[test]
fn a_web_request_can_load_more_after_a_transaction() {
    let model = "package shop;
        @Entity class Person { @Id Long id; String name; String getName() { return name; } }
        @Entity class Note { @Id Long id; @ManyToOne(fetch = FetchType.LAZY) Person author;
            Person getAuthor() { return author; } }
        interface Notes extends JpaRepository<Note, Long> {}
        @Service @Transactional class Finds { Notes notes;
            public Note one(Long id) { return notes.findById(id).get(); } }";
    let page = |annotation: &str| {
        format!(
            "package shop; {annotation} class Page {{ Finds finds; Notes notes;
                String a(Long id) {{ return finds.one(id).getAuthor().getName(); }}
                Long b(Long id) {{ return finds.one(id).getAuthor().id; }}
                List<String> c() {{ return notes.findAll().stream().map(n -> n.getAuthor().getName()).toList(); }} }}"
        )
    };
    let later = |annotation: &str, closes: bool| {
        let page = page(annotation);
        let mut program = crate::program::Program::default();
        for (path, text) in [("Note.java", model), ("Page.java", &page)] {
            let id = crate::program::FileId(program.files.len() as u32);
            program
                .files
                .push(crate::frontend::parse(path, text, id).unwrap());
        }
        program.settings.closes_sessions = closes;
        let found = crate::report::find_all(&program);
        let text = crate::report::report(&program, &found, Dialect::MySql);
        let lines = text.lines().filter(|line| line.contains("loaded yet"));
        lines
            .map(|line| line.trim().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        later("@RestController", false),
        [
            "if finds.notes.findById(id).get().author is not loaded yet, in a web request",
            "for each distinct note.author_id that is not null and not loaded yet, in a web request",
        ]
    );
    assert_eq!(later("@RestController", true), [""; 0]);
    assert_eq!(later("@Component", false), [""; 0]);
}

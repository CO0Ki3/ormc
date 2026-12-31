use crate::frontend::parse;
use crate::program::{FileId, Program};
use crate::report::{Dialect, find, variants};

const MODEL: &str = "package shop;
    @Entity class Item { @Id Long id; String name; int price; @ManyToOne Shop shop; }
    @Entity class Shop { @Id Long id; String city; }";

/// Every statement of the queries in some files, with its condition.
fn statements(files: &[(&str, &str)]) -> Vec<String> {
    let mut program = Program::default();
    for (path, text) in [("Model.java", MODEL)].iter().chain(files) {
        let id = FileId(program.files.len() as u32);
        let file = parse(path, text, id).unwrap();
        assert_eq!(file.errors, [], "{path}");
        program.files.push(file);
    }
    let mut out = vec![];
    let sent = find(&program);
    let mut places: Vec<_> = sent.iter().map(|s| (s.span, &s.function)).collect();
    places.dedup();
    for place in places {
        let here: Vec<_> = sent
            .iter()
            .filter(|s| (s.span, &s.function) == place)
            .collect();
        for variant in variants(&here, Dialect::MySql).0 {
            let sql = variant.statement.sql;
            let sql = sql.replace(
                "select i1_0.id,i1_0.name,i1_0.price,i1_0.shop_id from item i1_0",
                "ITEM",
            );
            out.push(match variant.when.is_empty() {
                true => sql,
                false => format!("{}: {sql}", variant.when),
            });
        }
    }
    out
}

fn java(members: &str) -> Vec<String> {
    let text = format!(
        "package shop; import static shop.QItem.*; import com.querydsl.core.types.Projections;
         class Items {{ JPAQueryFactory query; {members} }}"
    );
    statements(&[("Items.java", &text)])
}

fn kotlin(members: &str) -> Vec<String> {
    let text = format!(
        "package shop\nimport shop.QItem.item\nimport com.querydsl.core.types.Order\n
         class Items(val query: JPAQueryFactory) {{\n{members}\n}}"
    );
    statements(&[("Items.kt", &text)])
}

#[test]
fn conditions_from_outside_are_not_understood() {
    for parameter in [
        "List<BooleanExpression> all",
        "BooleanExpression... all",
        "Predicate all",
    ] {
        let found = java(&format!(
            "void f({parameter}) {{ query.selectFrom(item).where(all).fetch(); }}"
        ));
        assert_eq!(
            found,
            ["ITEM where /* unknown: all comes from the caller */"]
        );
    }
}

#[test]
fn a_plain_value_is_no_condition() {
    let found =
        java("void f(Thing x) { query.selectFrom(item).where(x.y()).orderBy(x.z()).fetch(); }");
    assert_eq!(
        found,
        ["ITEM where /* unknown: what x.y() is */ order by /* unknown: what x.z() is */"]
    );
}

#[test]
fn objects_keep_what_they_were_made_with() {
    let builder = "package shop; import static shop.QItem.item;
        class Orders {
            private final List<OrderSpecifier<?>> all = new ArrayList<>();
            Orders by(boolean cheap) { if (cheap) { all.add(item.price.asc()); } all.add(item.id.desc()); return this; }
            OrderSpecifier<?>[] build() { return all.toArray(new OrderSpecifier[0]); }
        }";
    let items = "package shop; import static shop.QItem.item;
        class Items { JPAQueryFactory query;
            void f(boolean cheap) { query.selectFrom(item).orderBy(new Orders().by(cheap).build()).fetch(); } }";
    let found = statements(&[("Items.java", items), ("Orders.java", builder)]);
    assert_eq!(
        found,
        [
            "!cheap: ITEM order by i1_0.id desc",
            "cheap: ITEM order by i1_0.price,i1_0.id desc"
        ]
    );
}

#[test]
fn a_wildcard_import_only_names_the_default_variable() {
    let found = java(
        "void f() { query.select(Projections.constructor(Dto.class, item.name)).from(item)
             .where(item.name.eq(Kind.DELETE.name())).fetch(); }",
    );
    assert_eq!(found, ["select i1_0.name from item i1_0 where i1_0.name=?"]);
}

#[test]
fn a_dto_with_the_name_of_an_entity() {
    let dto = "package shop.dto; class Item { String other; }";
    let items = "package shop; import static shop.QItem.item;
        class Items { JPAQueryFactory query; void f() { query.selectFrom(item).fetch(); } }";
    assert_eq!(
        statements(&[("Dto.java", dto), ("Items.java", items)]),
        ["ITEM"]
    );
}

#[test]
fn a_branch_that_sends_has_its_condition() {
    let found = kotlin(
        "fun f(sort: Sort) {
            val q = query.selectFrom(item)
            val sorted = when (sort) { Sort.NEW -> q.orderBy(item.id.desc())
                Sort.CHEAP -> q.orderBy(item.price.asc()) }
            sorted.fetch()
        }
        enum class Sort { NEW, CHEAP }",
    );
    assert_eq!(
        found,
        [
            "sort == NEW: ITEM order by i1_0.id desc",
            "sort == CHEAP: ITEM order by i1_0.price"
        ]
    );
}

#[test]
fn early_return() {
    let found = java(
        "void f(Long id) { if (id == null) return; query.selectFrom(item).where(item.id.eq(id)).fetch(); }",
    );
    assert_eq!(found, ["id != null: ITEM where i1_0.id=?"]);
}

#[test]
fn an_order_with_an_unknown_direction() {
    let found = kotlin(
        "fun f(direction: Order) = query.selectFrom(item).orderBy(OrderSpecifier(direction, item.name)).fetch()",
    );
    assert_eq!(
        found,
        [
            "direction != DESC: ITEM order by i1_0.name",
            "direction == DESC: ITEM order by i1_0.name desc"
        ]
    );
}

/// The start of a function with a list of which nobody knows what is in it.
const FILLED: &str = "void f(List<Item> items) { List<Item> all = new ArrayList<>();
    for (Item one : items) { all.add(one); }
    BooleanBuilder b = new BooleanBuilder(); int count = 0;";

/// What is not understood can be null, and what is sent then has to be in the report.
#[test]
fn something_unknown_can_be_null() {
    let send = |id: u32| format!("query.selectFrom(item).where(item.id.eq({id}L)).fetch();");
    let find = |body: String| java(&format!("{FILLED} {body} }}"));
    let found = find(format!(
        "Item x = all.get(0); if (x == null) {{ {} }}",
        send(1)
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].ends_with(" == null: ITEM where i1_0.id=?"),
        "{found:?}"
    );
    let found = find(format!(
        "Item x = new Other(items); if (x == null) {{ {} }}",
        send(1)
    ));
    assert_eq!(found, [""; 0]);
    // Where nothing else is sent, it says nothing new that there is a question.
    let found = find(format!(
        "Item x = all.get(0); if (x != null) {{ {} }}",
        send(1)
    ));
    assert_eq!(found, ["ITEM where i1_0.id=?"]);
    // But it does if the statement is another one.
    let found = find(
        "Item x = all.get(0); if (x != null) { b.and(item.id.eq(1L)); }
         query.selectFrom(item).where(b).fetch();"
            .into(),
    );
    let mut ends: Vec<_> = found
        .iter()
        .filter_map(|one| one.split(": ").last())
        .collect();
    ends.sort();
    assert_eq!(ends, ["ITEM", "ITEM where i1_0.id=?"], "{found:?}");
}

/// What was found without the question stays if it is too much with it.
#[test]
fn too_many_unknown_values_take_nothing_away() {
    let mixed: String = (0..60)
        .map(|n| {
            let other = (n * 7 + 3) % 60;
            format!(
                "if (all.get(0).getA{n}() == null || all.get(0).getA{other}() != null) {{ count = count + {n}; }}
                 if (count == items.get({other}).price) {{ count = count - 1; }}"
            )
        })
        .collect();
    let found = java(&format!(
        "{FILLED} {mixed} if (count > 5) {{ b.and(item.price.gt(count)); }}
         if (all.get(0).getA1() == null) {{ b.and(item.id.eq(1L)); }}
         query.selectFrom(item).where(b).fetch(); }}"
    ));
    assert!(
        !found.is_empty() && found.iter().all(|one| one.contains("ITEM")),
        "{found:?}"
    );
}

/// What a loop with this body gives, where it has a round.
fn looped(body: &str) -> String {
    let found = java(&format!(
        "void f(List<String> names, List<Long> ids, String kind) {{
             BooleanBuilder b = new BooleanBuilder();
             JPAQuery<Item> q = query.selectFrom(item);
             List<Long> next = new ArrayList<>(); List<Object> any = new ArrayList<>();
             {body}
             q.where(b).fetch(); }}"
    ));
    let runs = |one: &&String| !one.contains("!(the loop at line");
    let mut found = found.iter().filter(runs);
    let one = found.next_back().expect("one with a round");
    one[one.find("ITEM").expect("a statement")..].into()
}

#[test]
fn a_loop_adds_the_same_again() {
    for (body, sql) in [
        (
            "for (String name : names) { b.or(item.name.eq(name)); }",
            "ITEM where (i1_0.name=? /* or the same for others of names */)",
        ),
        (
            "names.forEach(name -> b.and(item.name.ne(name)));",
            "ITEM where i1_0.name<>? /* and the same for others of names */",
        ),
        (
            "for (String name : names) { if (name == null) continue; b.and(item.name.ne(name)); }",
            "ITEM where i1_0.name<>? /* and the same for others of names */",
        ),
        (
            "for (int i = 0; i < 9; i++) { b.and(item.price.ne(i)); }",
            "ITEM where i1_0.price<>? /* and the same in other rounds of the loop */",
        ),
        (
            "for (String name : names) { b.or(item.name.eq(name.isEmpty() ? \"none\" : name)); }",
            "ITEM where (i1_0.name=? /* or the same for others of names */)",
        ),
        (
            "for (Long id : ids) { next.add(id); } b.and(item.id.in(next));",
            "ITEM where i1_0.id in (?)",
        ),
    ] {
        let sql = sql.replace("where (", "where ").replace("*/)", "*/");
        assert_eq!(looped(body), sql, "{body}");
    }
}

/// Where the rounds differ in more than their values, nobody knows the statement.
#[test]
fn loops_leave_a_hole() {
    for body in [
        // Another condition for some of them.
        "for (String name : names) {
             if (name.isEmpty()) { b.or(item.name.isNull()); } else { b.or(item.name.eq(name)); } }",
        "for (String name : names) {
             switch (name) { case \"a\": b.or(item.id.eq(1L)); break; case \"b\": b.or(item.price.eq(1)); } }",
        // `a or b and c or d and e`, whose brackets change with the rounds.
        "for (String name : names) { b.or(item.name.eq(name)); b.and(item.price.gt(1)); }",
        // Nobody can count the rounds of both.
        "for (String name : names) { for (Long id : ids) { b.or(item.id.eq(id)); } }",
        // The names of the tables change.
        "for (Long id : ids) {
             b.and(item.id.in(JPAExpressions.select(shop.id).from(shop).where(shop.id.eq(id)))); }",
        // Two calls on the query take turns.
        "for (Long id : ids) { q.where(item.id.ne(id)); q.where(item.price.gt(1)); }",
        // Not values, but columns.
        "for (Long id : ids) { any.add(item.price); } b.and(item.price.in(any));",
        "for (Long id : ids) { b.and(unknown(id)); }",
    ] {
        let sql = looped(body);
        assert!(sql.contains("/* unknown: "), "{body}\n{sql}");
        assert!(!sql.contains("the same"), "{body}\n{sql}");
    }
}

#[test]
fn private_functions_are_reported_with_their_callers() {
    let found = java(
        "void a() { page(item.id.gt(1L)); } void b() { page(item.name.isNull()); }
         private void page(BooleanExpression e) { query.selectFrom(item).where(e).fetch(); }",
    );
    assert_eq!(
        found,
        ["ITEM where i1_0.id>?", "ITEM where i1_0.name is null"]
    );
}

#[test]
fn a_query_that_starts_somewhere_unknown_does_not_vanish() {
    let found = java("void f(JPAQuery<Item> q) { q.where(item.id.eq(1L)).fetch(); }");
    assert_eq!(found, ["select  /* unknown: q comes from the caller */"]);
}

#[test]
fn a_place_reached_twice_has_both_conditions() {
    let found = java(
        "void f(boolean x, boolean y) { if (x) { send(1L); } if (y) { send(2L); } }
         private void send(Long id) { query.selectFrom(item).where(item.id.eq(id)).fetch(); }",
    );
    assert_eq!(found, ["x || y: ITEM where i1_0.id=?"]);
}

#[test]
fn many_conditions_do_not_contradict_each_other() {
    let mut tests = String::new();
    for kind in ["A", "B", "C", "D"] {
        tests += &format!("if (kind == Kind.{kind}) {{ b.and(item.name.eq(\"{kind}\")); }}");
    }
    for i in 0..6 {
        tests += &format!("if (p{i} != null) {{ b.and(item.price.ne(p{i})); }}");
    }
    let params: Vec<_> = (0..6).map(|i| format!("Integer p{i}")).collect();
    let found = java(&format!(
        "void f(Kind kind, {}) {{ BooleanBuilder b = new BooleanBuilder(); {tests}
             query.selectFrom(item).where(b).fetch(); }}",
        params.join(", ")
    ));
    let count = |sql: &str, what: &str| sql.matches(what).count();
    assert_eq!(found.len(), 2);
    assert!(found[0].ends_with(": ITEM"), "{}", found[0]);
    assert_eq!(count(&found[1], "i1_0.name=?"), 1, "{}", found[1]);
    assert_eq!(count(&found[1], "i1_0.price<>?"), 6, "{}", found[1]);
}

/// A path with ten questions, of which only one changes what is sent.
#[test]
fn what_only_decides_whether_it_is_sent_gives_no_more_statements() {
    let checks: String = (0..10)
        .map(|n| format!("if (a{n} == null) return; "))
        .collect();
    let params: String = (0..10).map(|n| format!(", Integer a{n}")).collect();
    let found = java(&format!(
        "void f(String name{params}) {{ {checks} BooleanBuilder b = new BooleanBuilder();
             if (name != null) {{ b.and(item.name.eq(name)); }}
             query.selectFrom(item).where(b).fetch(); }}"
    ));
    let sure: Vec<_> = (0..10).map(|n| format!("a{n} != null")).collect();
    let sure = sure.join(" && ");
    let with = |is: &str, sql: &str| format!("{sure} && name {is} null: {sql}");
    let mut wanted = [with("==", "ITEM"), with("!=", "ITEM where i1_0.name=?")];
    let mut found = found;
    found.sort();
    wanted.sort();
    assert_eq!(found, wanted);
}

#[test]
fn entities_of_the_same_name_keep_their_variables() {
    let other = "package old; @Entity class Item { @Id Long old; }";
    let items = "package app; import static shop.QItem.*;
        class Items { JPAQueryFactory query; void f() { query.selectFrom(item).fetch(); } }";
    let whole = "package app; import com.querydsl.jpa.impl.JPAQueryFactory;
        class Items { JPAQueryFactory query; void f() { query.selectFrom(shop.QItem.item).fetch(); } }";
    for text in [items, whole] {
        let found = statements(&[("Items.java", text), ("Old.java", other)]);
        assert_eq!(found, ["ITEM"]);
    }
}

fn manager(members: &str) -> Vec<String> {
    let text = format!(
        "package shop; import jakarta.persistence.EntityManager;
         @NamedQueries({{ @NamedQuery(name = \"cheap\", query = \"select i from Item i where i.price < 5\") }})
         class Items {{ EntityManager em; {members} }}"
    );
    statements(&[("Items.java", &text)])
}

#[test]
fn texts_with_pieces_that_are_not_known() {
    assert_eq!(
        manager(
            "void f(String s) { em.createQuery(\"select i from Item i order by i.\" + s).getResultList(); }"
        ),
        ["select  /* unknown: s in the text of a query */"]
    );
    assert_eq!(
        manager(
            "void f(String s) { em.createNativeQuery(\"select id from item order by \" + s).getResultList(); }"
        ),
        ["select id from item order by /* unknown: s */"]
    );
}

#[test]
fn named_queries() {
    assert_eq!(
        manager("void f() { em.createNamedQuery(\"cheap\", Item.class).getResultList(); }"),
        ["ITEM where i1_0.price<5"]
    );
}

#[test]
fn java_does_not_call_functions_of_kotlin_by_name() {
    let kotlin = "package shop\nimport shop.QItem.item\nfun cheap() = item.price.lt(5)";
    let java = "package shop; import static shop.QItem.item; import static shop.Other.cheap;
        class Items { JPAQueryFactory query; void f() { query.selectFrom(item).where(cheap()).fetch(); } }";
    let other = "package shop; class Other { static BooleanExpression cheap() { return QItem.item.price.lt(9); } }";
    let files = [
        ("Cheap.kt", kotlin),
        ("Items.java", java),
        ("Other.java", other),
    ];
    assert_eq!(statements(&files), ["ITEM where i1_0.price<?"]);
}

#[test]
fn code_without_source_may_change_a_text_or_a_query() {
    assert_eq!(
        manager(
            "void f() { StringBuilder s = new StringBuilder(\"select id from item\");
            Other.fill(s); em.createNativeQuery(s.toString()).getResultList(); }"
        ),
        ["select id from item/* unknown: Other.fill may change it */"]
    );
    let changed = manager(
        "void f() { var q = em.createQuery(\"select i from Item i\", Item.class);
        Other.limit(q); q.getResultList(); }",
    );
    assert_eq!(changed.len(), 1);
    assert!(
        changed[0].contains("unknown: Other.limit may change it"),
        "{changed:?}"
    );
}

#[test]
fn a_method_with_source_adds_to_a_text() {
    assert_eq!(
        manager("void f(String n) { StringBuilder s = new StringBuilder(\"select id from item where 1=1\");
            named(n, s); em.createNativeQuery(s.toString()).getResultList(); }
            void named(String n, StringBuilder s) { if (n == null) return; s.append(\" and name = :n\"); }"),
        ["n != null: select id from item where 1=1 and name = ?", "n == null: select id from item where 1=1"]
    );
}

#[test]
fn a_round_ends_with_continue() {
    let found = java(
        "void f(boolean a) { for (int i : List.of(1, 2)) { if (a) { continue; } query.selectFrom(item).fetch(); } }",
    );
    assert_eq!(found, ["!a: ITEM"]);
}

#[test]
fn a_value_that_a_loop_changes_is_still_a_value() {
    let found = java(
        "void f(Long start) { Long at = start; while (at != null) {
            at = query.select(item.id).from(item).where(item.id.gt(at)).fetchFirst(); } }",
    );
    assert_eq!(
        found,
        ["at after some rounds != null: select i1_0.id from item i1_0 where i1_0.id>? limit ?"]
    );
    let found = java(
        "void f(List<Long> ids) { BooleanExpression any = null; for (Long id : ids) {
            any = any == null ? item.id.eq(id) : any.or(item.id.eq(id)); }
            query.selectFrom(item).where(any).fetch(); }",
    );
    assert!(found.iter().all(|sql| sql.contains("unknown")), "{found:?}");
}

#[test]
fn a_loop_can_make_a_checked_value_null() {
    let found = java(
        "void f(Long at, boolean a) { if (at == null) return; while (a) { at = next(at); }
            query.selectFrom(item).where(at == null ? null : item.id.eq(at)).fetch(); }",
    );
    assert!(found.iter().any(|sql| sql.ends_with("ITEM")), "{found:?}");
}

#[test]
fn a_try_can_stop_after_a_value_was_given() {
    let delete = "query.delete(item).where(item.id.eq(job)).execute();";
    let found = java(&format!(
        "void f() {{ Long job = null; try {{ job = next(); work(); }} catch (Exception e) {{ if (job != null) {{ {delete} }} }} }}"
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("job has its new value where line 2 throws"),
        "{found:?}"
    );
    // If the only statement throws, it has given no value.
    let found = java(&format!(
        "void f() {{ Long job = null; try {{ job = next(); }} catch (Exception e) {{ if (job != null) {{ {delete} }} }} }}"
    ));
    assert_eq!(found, [""; 0]);
}

#[test]
fn a_handler_that_throws_again_is_followed() {
    let found = java(
        "void f() { try { work(); } catch (Exception e) { query.delete(item).execute(); throw e; }
            query.selectFrom(item).fetch(); }",
    );
    assert_eq!(found, ["line 2 throws: delete i1_0 from item i1_0", "ITEM"]);
}

#[test]
fn a_list_in_a_field_is_not_empty_if_others_fill_it() {
    let flush = "void flush() { if (!queue.isEmpty()) { query.selectFrom(item).where(item.id.in(queue)).fetch(); } }";
    let filled = java(&format!(
        "List<Long> queue = new ArrayList<>(); void add(Long id) {{ queue.add(id); }} {flush}"
    ));
    assert_eq!(filled, ["!queue.isEmpty(): ITEM where i1_0.id in (?)"]);
    let never = java(&format!("List<Long> queue = new ArrayList<>(); {flush}"));
    assert_eq!(never, [""; 0]);
}

#[test]
fn a_try_in_one_branch_says_nothing_about_the_other() {
    let found = java(
        "void f(Long id, boolean a) { Long one = id; if (a) { try { one = next(); work(); } catch (Exception e) { log(e); } }
            else { query.selectFrom(item).where(item.id.eq(one)).fetch(); } }",
    );
    assert_eq!(found, ["!a: ITEM where i1_0.id=?"]);
}

#[test]
fn a_field_with_code_in_it_keeps_it() {
    let found = kotlin(
        "val cache = Cache(100) { query.selectFrom(item).where(item.id.eq(it)).fetch() }
        fun get(id: Long) = cache.get(id)
        fun drop(id: Long) = cache.remove(id)",
    );
    assert!(!found.is_empty());
}

#[test]
fn a_field_is_what_the_method_puts_there_when_it_is_first_needed() {
    let found = java(
        "BooleanBuilder known = null;
        BooleanBuilder known() { if (known == null) { known = new BooleanBuilder(item.price.gt(1)); } return known; }
        void f() { query.selectFrom(item).where(known()).fetch(); }",
    );
    assert_eq!(found, ["ITEM where i1_0.price>?"]);
}

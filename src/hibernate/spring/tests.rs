use crate::frontend::parse;
use crate::program::{FileId, Program};
use crate::report::{Dialect, find, variants};

const MODEL: &str = "package shop;
    @MappedSuperclass class Base { @Id Long id; }
    @Entity class Item extends Base { String name; int price; boolean inStock; Kind kind;
        @ManyToOne Shop shop; Size size; }
    @Embeddable class Size { int width; int height; }
    @Entity class Shop extends Base { String city; }";

/// Every statement of the methods in an interface, with its condition.
fn statements(path: &str, text: &str) -> Vec<String> {
    together(&[(path, text)])
}

fn together(files: &[(&str, &str)]) -> Vec<String> {
    let mut program = Program::default();
    for (path, text) in [("Model.java", MODEL)].iter().chain(files) {
        let id = FileId(program.files.len() as u32);
        let file = parse(path, text, id).unwrap();
        assert_eq!(file.errors, [], "{path}");
        program.files.push(file);
    }
    let mut out = vec![];
    for sent in find(&program) {
        for variant in variants(&[&sent], Dialect::MySql).0 {
            let sql = variant.statement.sql;
            let (start, rest) = sql.split_once(" from ").unwrap_or((&sql, ""));
            let start = match start.starts_with("select i1_0.id,i1_0.in_stock") {
                true => "ITEM",
                false => start,
            };
            let sql = format!("{start} from {rest}");
            out.push(match variant.when.is_empty() {
                true => sql,
                false => format!("{}: {sql}", variant.when),
            });
        }
    }
    out
}

fn java(methods: &str) -> Vec<String> {
    let text =
        format!("package shop; interface Items extends JpaRepository<Item, Long> {{ {methods} }}");
    statements("Items.java", &text)
}

#[test]
fn names() {
    for (method, want) in [
        (
            "List<Item> findByPriceAndInStockTrue(int p);",
            "i1_0.price=? and i1_0.in_stock",
        ),
        (
            "List<Item> findBySizeWidthGreaterThan(int w);",
            "i1_0.width>?",
        ),
        ("List<Item> readAllByPriceIsNot(int p);", "i1_0.price<>?"),
        ("List<Item> findBestOnesByPrice(int p);", "i1_0.price=?"),
        (
            "List<Item> findByPriceOrPriceAndSize_Height(int a, int b, int c);",
            "i1_0.price=? or i1_0.price=? and i1_0.height=?",
        ),
    ] {
        assert_eq!(
            java(method),
            [format!("ITEM from item i1_0 where {want}")],
            "{method}"
        );
    }
}

#[test]
fn null_asks_for_null() {
    assert_eq!(
        java("Item findByName(String name);"),
        [
            "name != null: ITEM from item i1_0 where i1_0.name=?",
            "name == null: ITEM from item i1_0 where i1_0.name is null"
        ]
    );
    let kotlin = "package shop\ninterface Items : JpaRepository<Item, Long> { fun findByName(name: String): Item? }";
    assert_eq!(
        statements("Items.kt", kotlin),
        ["ITEM from item i1_0 where i1_0.name=?"]
    );
}

#[test]
fn an_order_from_outside_is_a_hole() {
    assert_eq!(
        java("List<Item> findByPrice(int p, Sort sort);"),
        [
            "!sort.isSorted(): ITEM from item i1_0 where i1_0.price=?",
            "sort.isSorted(): ITEM from item i1_0 where i1_0.price=? order by /* unknown: the order that sort asks for, by properties of Item */"
        ]
    );
}

#[test]
fn methods_with_an_implementation_are_no_queries() {
    let text = "package shop;
        interface ItemsCustom { List<Item> findByMagic(String s); }
        interface Items extends JpaRepository<Item, Long>, ItemsCustom {
            default int findByHand() { return 1; }
            Optional<Item> findById(Long id);
        }";
    assert_eq!(statements("Items.java", text), [] as [&str; 0]);
}

#[test]
fn a_base_repository_knows_the_entity_of_each() {
    let text = "package shop;
        @NoRepositoryBean interface Base<T> extends JpaRepository<T, Long> { long countById(long id); }
        interface Items extends Base<Item> {}
        interface Shops extends Base<Shop> {}";
    assert_eq!(
        statements("Items.java", text),
        [
            "select count(i1_0.id) from item i1_0 where i1_0.id=?",
            "select count(s1_0.id) from shop s1_0 where s1_0.id=?"
        ]
    );
}

#[test]
fn texts_from_constants() {
    let text = "package shop; interface Items extends JpaRepository<Item, Long> {
        String WHERE = \" where i.price > 1\";
        @Query(\"select i from Item i\" + WHERE) List<Item> all();
        @Query(TEXT) List<Item> other(); }";
    assert_eq!(
        statements("Items.java", text),
        [
            "ITEM from item i1_0 where i1_0.price>1",
            "select  /* unknown: a query text that is not constant */ from "
        ]
    );
}

#[test]
fn what_is_not_understood_has_a_reason() {
    for (query, why) in [
        (
            "select i from Item i where i.weight = 1",
            "the property i.weight",
        ),
        ("select i from Thing i", "the entity Thing"),
        (
            "select i from Item i where treat(i as Book).x = 1",
            "treat() in a query",
        ),
        (
            "select i from Item i where i.kind = shop.Kind.A",
            "the number of the constant A",
        ),
        ("select i from Item i where", "a query that ends too early"),
        (
            "select i from Item i union select i from Item i",
            "\\\"union select i\\\" in a query",
        ),
    ] {
        let found = java(&format!("@Query(\"{query}\") List<Item> f();"));
        let why = why.replace('\\', "");
        assert_eq!(
            found,
            [format!("select  /* unknown: {why} */ from ")],
            "{query}"
        );
    }
}

#[test]
fn native_queries_keep_their_text() {
    assert_eq!(
        java(
            "@Query(value = \"select id::text,  ':x' from item\\n where name = :name\", nativeQuery = true) List<Object> f(String name);"
        ),
        ["select id::text, ':x' from item where name = ?"]
    );
}

/// What the callers of `ItemRepository.findByPrice(price, sort)` make of its order.
fn orders(caller: &str) -> Vec<String> {
    let repository = "package shop; import org.springframework.data.domain.*;
        interface ItemRepository extends JpaRepository<Item, Long> { List<Item> findByPrice(int price, Sort sort); }";
    let text = format!(
        "package shop; import org.springframework.data.domain.*;
         class Items {{ private final ItemRepository items; {caller} }}"
    );
    let all = together(&[("ItemRepository.java", repository), ("Items.java", &text)]);
    let order = |sql: &String| {
        sql.split_once(" order by ")
            .map_or("none", |(_, o)| o)
            .to_string()
    };
    all.iter().map(order).collect()
}

#[test]
fn callers_settle_the_order() {
    let known = [
        (
            "void a() { items.findByPrice(1, Sort.by(\"price\")); }",
            vec!["i1_0.price"],
        ),
        (
            "void a() { items.findByPrice(1, Sort.unsorted()); }",
            vec!["none"],
        ),
        // Through a method that passes it on.
        (
            "void a() { b(Sort.by(\"price\").descending()); } private void b(Sort s) { items.findByPrice(1, s); }",
            vec!["i1_0.price desc"],
        ),
        // From a method that makes it.
        (
            "void a() { items.findByPrice(1, by(\"price\")); } private Sort by(String name) { return Sort.by(name); }",
            vec!["i1_0.price"],
        ),
    ];
    for (caller, want) in known {
        assert_eq!(orders(caller), want, "{caller}");
    }
}

#[test]
fn an_order_stays_open_if_a_caller_is_not_understood() {
    let settled = "void a() { items.findByPrice(1, Sort.by(\"price\")); }";
    for other in [
        "@GetMapping void b(Sort s) { items.findByPrice(1, s); }",
        "void b(Sort s) { items.findByPrice(1, s); }",
        "void b(String name) { items.findByPrice(1, Sort.by(name)); }",
        "void b() { var other = find(); other.findByPrice(1, Sort.by(\"id\")); }",
        "void b(List<Integer> all) { each(all, items::findByPrice); }",
        "void b(boolean down) { Sort s = Sort.by(\"id\"); if (down) { s = s.descending(); } items.findByPrice(1, s); }",
        "void b() { items.findByPrice(1, by(\"id\")); } Sort by(String name) { return Sort.by(name); } Sort by(int name) { return null; }",
        "void b() { Sort s = Sort.by(\"id\"); for (Sort t : sorts()) { s = t; } items.findByPrice(1, s); }",
    ] {
        let found = orders(&format!("{settled} {other}"));
        assert!(
            found.iter().any(|o| o.contains("unknown")),
            "{other}: {found:?}"
        );
    }
}

#[test]
fn only_folders_of_tests_are_left_out() {
    let repository = "package shop; interface ItemRepository extends JpaRepository<Item, Long> { List<Item> findByPrice(int price, Sort sort); }";
    let caller = |sort: &str| {
        format!(
            "package shop; class A{sort} {{ ItemRepository items; void a() {{ items.findByPrice(1, Sort.by(\"{sort}\")); }} }}"
        )
    };
    let (one, two, three) = (caller("id"), caller("name"), caller("price"));
    let all = together(&[
        ("src/main/java/ItemRepository.java", repository),
        ("src/main/java/a/test/A.java", &one),
        ("src/test/java/B.java", &two),
        ("src/integrationTest/java/C.java", &three),
    ]);
    assert_eq!(
        all,
        ["ITEM from item i1_0 where i1_0.price=? order by i1_0.id"]
    );
}

#[test]
fn spring_data_rest_publishes_repositories() {
    let mut program = Program::default();
    let caller = "package shop; class A { ItemRepository items; void a() { items.findByPrice(1, Sort.by(\"id\")); } }";
    let repository = "package shop; interface ItemRepository extends JpaRepository<Item, Long> { List<Item> findByPrice(int price, Sort sort); }";
    for (path, text) in [
        ("Model.java", MODEL),
        ("A.java", caller),
        ("B.java", repository),
    ] {
        let id = FileId(program.files.len() as u32);
        program.files.extend(parse(path, text, id));
    }
    let has_hole = |program: &Program| {
        let sent = find(program);
        let all = sent.iter().flat_map(|s| variants(&[s], Dialect::MySql).0);
        all.into_iter().any(|v| !v.statement.holes.is_empty())
    };
    assert!(!has_hole(&program));
    program.builds =
        vec!["implementation 'org.springframework.boot:spring-boot-starter-data-rest'".into()];
    assert!(has_hole(&program));
}

#[test]
fn kotlin_can_leave_out_the_order() {
    let repository = "package shop\ninterface ItemRepository : JpaRepository<Item, Long> { fun findByPrice(price: Int, sort: Sort): List<Item> }";
    let service = "package shop
interface Items {
    fun all(sort: Sort = Sort.by(\"name\")): List<Item>
}
class ItemsImpl(private val items: ItemRepository) : Items {
    override fun all(sort: Sort) = items.findByPrice(1, sort)
}
class Page(private val all: Items) {
    fun a() = all.all(Sort.by(\"id\"))
    fun b() = all.all()
}";
    let all = together(&[("R.kt", repository), ("S.kt", service)]);
    assert!(all.iter().any(|s| s.contains("unknown")), "{all:?}");
}

#[test]
fn a_request_without_an_order_gets_the_default() {
    let hole = "/* unknown: the order that the request asks for, by properties of Item */";
    for (param, default) in [
        ("Sort s", "none"),
        ("@SortDefault(\"price\") Sort s", "i1_0.price"),
        (
            "@SortDefault(sort = {\"price\", \"id\"}, direction = Sort.Direction.DESC) Sort s",
            "i1_0.price desc,i1_0.id desc",
        ),
        (
            "@SortDefaults({}) Sort s",
            "/* unknown: the order that sort asks for, by properties of Item */",
        ),
    ] {
        let found = orders(&format!(
            "@GetMapping(\"/items\") void a({param}) {{ items.findByPrice(1, s); }}"
        ));
        assert!(found.contains(&hole.to_string()), "{param}: {found:?}");
        assert!(found.contains(&default.to_string()), "{param}: {found:?}");
    }
    // The method that is called is what counts, and not the one with the default.
    let changed = orders(
        "@GetMapping void a(@SortDefault(\"id\") Sort s) { items.findByPrice(1, s.and(Sort.by(\"price\"))); }",
    );
    assert_eq!(changed, ["i1_0.id,i1_0.price", hole]);
}

#[test]
fn kotlin_gives_defaults_too() {
    let repository = "package shop
interface ItemRepository : JpaRepository<Item, Long> {
    fun findByPrice(price: Int, page: Pageable): List<Item>
}";
    let controller = "package shop
@RestController
class Items(private val items: ItemRepository) {
    @GetMapping(\"/items\")
    fun all(@PageableDefault(size = 5, sort = [\"id\"], direction = Sort.Direction.DESC) page: Pageable) =
        items.findByPrice(1, page)
}";
    let all = together(&[("R.kt", repository), ("C.kt", controller)]);
    let default = |s: &&String| s.contains("order by i1_0.id desc");
    assert_eq!(all.iter().filter(default).count(), 2, "{all:?}");
    assert!(all.iter().all(|s| !s.contains("isPaged")), "{all:?}");
}

#[test]
fn a_delete_by_name_does_more_than_select() {
    let text = "package shop; interface Items extends JpaRepository<Item, Long> {
        void deleteByPrice(int p); List<Item> removeByPrice(int p);
        @Modifying @Query(\"delete from Item i where i.price = :p\") void drop(int p); }";
    let mut program = Program::default();
    for (path, text) in [("Model.java", MODEL), ("Items.java", text)] {
        let id = FileId(program.files.len() as u32);
        program.files.push(parse(path, text, id).unwrap());
    }
    let report = crate::report::report(&program, &find(&program), Dialect::MySql);
    let rest =
        "\n  then for each row\n  /* unknown: the deletes of the row and of what belongs to it */";
    assert_eq!(report.matches(rest).count(), 2, "{report}");
    assert!(
        report.contains("  delete i1_0 from item i1_0 where i1_0.price=?\n\n"),
        "{report}"
    );
    assert!(report.contains("3 queries, 2 of them"), "{report}");
}

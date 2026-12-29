use super::*;

fn select(select: Select) -> Query {
    Query::Select(Box::new(select))
}

fn both(filter: Expr) -> [String; 2] {
    let query = select(Select {
        columns: vec![Expr::word("1")],
        filter: Some(filter),
        ..Select::default()
    });
    let dialects: [&dyn Dialect; 2] = [&MySql, &PostgreSql];
    dialects.map(|d| print(&query, d).sql["select 1 where ".len()..].to_string())
}

fn is(name: &str) -> Expr {
    Expr::compare(Expr::column("t", name), "=", Expr::Param(name.into()))
}

#[test]
fn parentheses_follow_from_the_tree() {
    let either = Expr::Or(vec![is("a"), is("b")]);
    let and = Expr::And(vec![either.clone(), is("c")]);
    assert_eq!(both(and.clone())[0], "(t.a=? or t.b=?) and t.c=?");
    assert_eq!(
        both(Expr::Or(vec![and, is("d")]))[0],
        "(t.a=? or t.b=?) and t.c=? or t.d=?"
    );
    assert_eq!(
        both(Expr::Not(Box::new(either)))[0],
        "not((t.a=? or t.b=?))"
    );
}

#[test]
fn parameters_are_in_the_order_of_the_text() {
    let query = select(Select {
        columns: vec![Expr::Param("first".into())],
        filter: Some(is("second")),
        limit: Some(Expr::Param("last".into())),
        offset: Some(Expr::Param("third".into())),
        ..Select::default()
    });
    assert_eq!(
        print(&query, &MySql).params,
        ["first", "second", "third", "last"]
    );
}

#[test]
fn databases_have_words_of_their_own() {
    let name = || Box::new(Expr::column("t", "n"));
    for (e, mysql, postgresql) in [
        (Expr::Bool(true), "1", "true"),
        (
            Expr::Concat(vec![*name(), Expr::Text("'".into())]),
            "concat(t.n,'''')",
            "(t.n||'''')",
        ),
        (
            Expr::Part(Part::Year, name()),
            "year(t.n)",
            "extract(year from t.n)",
        ),
        (
            Expr::Cast(name(), Type::Long),
            "cast(t.n as signed)",
            "cast(t.n as bigint)",
        ),
        (Expr::Mod(name(), name()), "mod(t.n,t.n)", "(t.n%t.n)"),
    ] {
        assert_eq!(both(e), [mysql, postgresql]);
    }
}

#[test]
fn holes_are_listed_once() {
    let hole = Expr::Hole("why */".into(), Span::NOWHERE);
    let query = select(Select {
        columns: vec![hole.clone(), hole],
        ..Select::default()
    });
    let statement = print(&query, &MySql);
    assert_eq!(
        statement.sql,
        "select /* unknown: why * / */,/* unknown: why * / */"
    );
    assert_eq!(statement.holes.len(), 1);
}

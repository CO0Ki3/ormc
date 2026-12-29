//! What is added to a query in SQL: an order and a page. Nobody parses such a query, so
//! the parts go where Hibernate and Spring put them in the text.

use super::orders::Item;
use crate::report::Dialect;

/// The words of a text with the places where they start. What is in quotes is none.
fn words(sql: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = vec![];
    let (mut quoted, mut open) = (false, false);
    for (i, c) in sql.char_indices() {
        quoted ^= c == '\'';
        let part = !quoted && (c.is_alphanumeric() || c == '_');
        match (part, open) {
            (true, true) => out.last_mut().unwrap().1.push(c.to_ascii_lowercase()),
            (true, false) => out.push((i, c.to_ascii_lowercase().to_string())),
            _ => {}
        }
        open = part;
    }
    out
}

/// Where two words stand next to each other.
fn pair(words: &[(usize, String)], a: &str, b: &str) -> Option<usize> {
    let found = words.windows(2).find(|w| w[0].1 == a && w[1].1 == b)?;
    Some(found[0].0)
}

/// Whether the query is so plain that its parts can be told by their words.
fn is_plain(words: &[(usize, String)]) -> bool {
    let count = |word: &str| words.iter().filter(|(_, w)| w == word).count();
    let more = ["union", "with", "distinct", "intersect", "except"];
    count("select") == 1 && words[0].1 == "select" && !more.iter().any(|w| count(w) > 0)
}

/// `limit` and `offset` tell whether there is one.
pub fn page(sql: &str, limit: bool, offset: bool, dialect: Dialect) -> Result<String, String> {
    let clause = match (dialect, limit, offset) {
        (_, false, false) => return Ok(sql.into()),
        (Dialect::MySql, true, false) => " limit ?",
        (Dialect::MySql, true, true) => " limit ?,?",
        (Dialect::MySql, false, true) => " limit ?,2147483647",
        (Dialect::PostgreSql, true, false) => " fetch first ? rows only",
        (Dialect::PostgreSql, true, true) => " offset ? rows fetch next ? rows only",
        (Dialect::PostgreSql, false, true) => " offset ? rows",
    };
    let words = words(sql);
    let other = |lock: &str| pair(&words, "for", lock).is_some();
    if ["share", "no", "key"].into_iter().any(other) || pair(&words, "lock", "in").is_some() {
        return Err("a page of a native query with this lock".into());
    }
    let end = sql.trim_end_matches(';').trim_end().len();
    let at = pair(&words, "for", "update").map_or(end, |at| sql[..at].trim_end().len());
    Ok(format!("{}{clause}{}", &sql[..at], &sql[at..]))
}

/// The query with an order that a caller asks for.
pub fn order(sql: &str, orders: &str) -> Result<String, String> {
    let words = words(sql);
    if !is_plain(&words) || pair(&words, "for", "update").is_some() || sql.ends_with(';') {
        return Err("where the order goes in this query".into());
    }
    let start = match pair(&words, "order", "by") {
        Some(_) => ", ",
        None => " order by ",
    };
    Ok(format!("{sql}{start}{orders}"))
}

/// `o.placed_at`, as Spring writes a property that the query does not name itself.
pub fn property(sql: &str, item: &Item) -> Result<String, String> {
    let why = || format!("the order by {}", item.property);
    let words = words(sql);
    let from = words
        .iter()
        .position(|(_, w)| w == "from")
        .ok_or_else(why)?;
    if !is_plain(&words) || item.ignores_case || item.property.contains('.') {
        return Err(why());
    }
    // A label of what is selected would stay as it is.
    let property = item.property.to_lowercase();
    if words[..from].iter().any(|(_, w)| *w == property) {
        return Err(why());
    }
    let after: Vec<&str> = words[from + 1..].iter().map(|(_, w)| &**w).collect();
    // `from shop.orders` has a table of two words.
    let dotted = words
        .get(from + 2)
        .is_some_and(|(at, _)| sql[..*at].ends_with('.'));
    let rest = after.get(1 + dotted as usize..).unwrap_or(&[]);
    let rest = rest.strip_prefix(&["as"]).unwrap_or(rest);
    const CLAUSES: [&str; 12] = [
        "where", "join", "inner", "left", "right", "cross", "natural", "full", "group", "order",
        "having", "limit",
    ];
    match rest.first() {
        Some(alias) if !CLAUSES.contains(alias) => Ok(format!("{alias}.{}", item.property)),
        _ => Ok(item.property.clone()),
    }
}

/// The query with which Spring counts the rows, if the program has none of its own.
pub fn count(sql: &str) -> Result<String, String> {
    let words = words(sql);
    let from = words.iter().find(|(_, w)| w == "from");
    match from {
        Some((at, _)) if is_plain(&words) => {
            let end = pair(&words, "order", "by").unwrap_or(sql.len());
            Ok(format!("select count(1) {}", sql[*at..end].trim_end()))
        }
        _ => Err("how the rows of this query are counted".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_goes_before_a_lock_and_a_semicolon() {
        let my = |sql: &str| page(sql, true, true, Dialect::MySql).unwrap();
        assert_eq!(my("select 1 for update"), "select 1 limit ?,? for update");
        assert_eq!(my("select 1;"), "select 1 limit ?,?;");
        assert_eq!(my("select ' for update'"), "select ' for update' limit ?,?");
        assert!(page("select 1 for share", true, false, Dialect::PostgreSql).is_err());
    }

    #[test]
    fn an_order_has_the_alias_of_the_table() {
        let item = Item {
            property: "total".into(),
            descending: false,
            ignores_case: false,
        };
        let of = |sql: &str| property(sql, &item);
        assert_eq!(of("select * from orders o where 1=1").unwrap(), "o.total");
        assert_eq!(of("select * from shop.orders as x").unwrap(), "x.total");
        assert_eq!(of("select * from orders where 1=1").unwrap(), "total");
        assert!(of("select sum(a) as total from orders o").is_err());
        assert!(of("select * from (select 1) o").is_err());
    }

    #[test]
    fn a_count_of_a_query_that_is_not_plain_is_not_known() {
        assert!(count("select distinct a from b").is_err());
        assert!(count("select a from b union select a from c").is_err());
        assert_eq!(
            count("select a from b where c order by a").unwrap(),
            "select count(1) from b where c"
        );
    }
}

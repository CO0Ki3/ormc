//! What databases spell differently. A new one implements [`Dialect`].

use super::print::Printer;
use super::{Expr, Lock};
use crate::sqlalchemy::model::Data;
use crate::sqlalchemy::query::Match;
use std::collections::HashSet;
use std::sync::LazyLock;

pub trait Dialect {
    /// What stands around a name that needs it.
    fn quote(&self) -> char;

    /// Words that need quotes as a name.
    fn is_reserved(&self, word: &str) -> bool;

    fn inner_join(&self) -> &'static str;

    /// What a condition without a table needs.
    fn nothing(&self) -> &'static str {
        ""
    }

    /// `true` where a condition stands.
    fn constant(&self, value: bool) -> &'static str;

    /// A column with true or false where a condition stands.
    fn is(&self, p: &mut Printer, value: &Expr, yes: bool);

    fn concat(&self, p: &mut Printer, parts: &[Expr]);

    fn divide(&self, p: &mut Printer, a: &Expr, b: &Expr);

    /// Without the rest.
    fn divide_floor(&self, p: &mut Printer, a: &Expr, b: &Expr);

    /// `a like b` with its pattern, without the escape sign.
    fn like(&self, p: &mut Printer, like: Like);

    fn regex(&self, not: bool) -> &'static str;

    fn page(&self, p: &mut Printer, limit: Option<&Expr>, offset: Option<&Expr>);

    fn lock(&self, p: &mut Printer, lock: &Lock);

    /// The type in a cast, or `None` if there is no such cast.
    fn cast(&self, ty: &str, args: &[String]) -> Option<String>;

    fn function<'a>(&self, name: &'a str) -> &'a str;

    /// Whether other tables of an update stand next to the first one.
    fn updates_several(&self) -> bool;

    /// Whether changes can give back columns.
    fn returns(&self) -> bool;
}

pub struct Like<'e> {
    pub value: &'e Expr,
    pub pattern: &'e Expr,
    pub how: Match,
    pub ignore_case: bool,
    pub not: bool,
}

/// The digits of a number, which some functions keep.
fn digits(e: &Expr) -> Option<&(String, String)> {
    match e {
        Expr::Column { digits, .. } => digits.as_ref(),
        Expr::Call(name, args) if matches!(&**name, "sum" | "min" | "max" | "coalesce") => {
            digits(args.first()?)
        }
        Expr::Over(e, ..) | Expr::Group(e) => digits(e),
        _ => None,
    }
}

/// The type in a cast that both databases know by the same name.
fn sized(name: &str, args: &[String]) -> String {
    match args.is_empty() {
        true => name.into(),
        false => format!("{name}({})", args.join(", ")),
    }
}

pub struct MySql;

impl MySql {
    fn lower(&self, p: &mut Printer, e: &Expr, lower: bool) {
        if lower {
            p.text("lower(");
        }
        p.expr(e);
        if lower {
            p.text(")");
        }
    }
}

impl Dialect for MySql {
    fn quote(&self) -> char {
        '`'
    }

    fn is_reserved(&self, word: &str) -> bool {
        static WORDS: LazyLock<HashSet<&str>> =
            LazyLock::new(|| MYSQL.split_whitespace().collect());
        WORDS.contains(word)
    }

    fn inner_join(&self) -> &'static str {
        " INNER JOIN "
    }

    fn nothing(&self) -> &'static str {
        " FROM DUAL"
    }

    fn constant(&self, value: bool) -> &'static str {
        if value { "true = 1" } else { "false = 1" }
    }

    fn is(&self, p: &mut Printer, value: &Expr, yes: bool) {
        p.expr(value);
        p.text(if yes { " = 1" } else { " = 0" });
    }

    fn concat(&self, p: &mut Printer, parts: &[Expr]) {
        p.text("concat(");
        p.list(parts, ", ");
        p.text(")");
    }

    fn divide(&self, p: &mut Printer, a: &Expr, b: &Expr) {
        p.expr(a);
        p.text(" / ");
        p.expr(b);
    }

    fn divide_floor(&self, p: &mut Printer, a: &Expr, b: &Expr) {
        p.text("FLOOR(");
        self.divide(p, a, b);
        p.text(")");
    }

    fn like(&self, p: &mut Printer, like: Like) {
        self.lower(p, like.value, like.ignore_case);
        p.text(if like.not { " NOT LIKE " } else { " LIKE " });
        if like.how == Match::Like {
            return self.lower(p, like.pattern, like.ignore_case);
        }
        p.text(if like.how == Match::Starts {
            "concat("
        } else {
            "concat('%', "
        });
        self.lower(p, like.pattern, like.ignore_case);
        p.text(if like.how == Match::Ends {
            ")"
        } else {
            ", '%')"
        });
    }

    fn regex(&self, not: bool) -> &'static str {
        if not { " NOT REGEXP " } else { " REGEXP " }
    }

    fn page(&self, p: &mut Printer, limit: Option<&Expr>, offset: Option<&Expr>) {
        match (limit, offset) {
            (None, None) => {}
            (Some(limit), None) => {
                p.text(" LIMIT ");
                p.expr(limit);
            }
            (limit, Some(offset)) => {
                p.text(" LIMIT ");
                p.expr(offset);
                p.text(", ");
                match limit {
                    Some(limit) => p.expr(limit),
                    None => p.text("18446744073709551615"),
                }
            }
        }
    }

    fn lock(&self, p: &mut Printer, lock: &Lock) {
        p.text(if lock.read {
            " FOR SHARE"
        } else {
            " FOR UPDATE"
        });
        locked(p, lock);
    }

    fn cast(&self, ty: &str, args: &[String]) -> Option<String> {
        Some(match ty {
            "String" | "Text" | "Unicode" | "UnicodeText" | "VARCHAR" | "TEXT" | "str" => {
                sized("CHAR", args)
            }
            "Integer" | "BigInteger" | "SmallInteger" | "INTEGER" | "BIGINT" | "int" => {
                "SIGNED INTEGER".into()
            }
            "Numeric" | "NUMERIC" | "DECIMAL" => sized("DECIMAL", args),
            "Float" | "FLOAT" => "FLOAT".into(),
            "Date" | "DATE" => "DATE".into(),
            "DateTime" | "DATETIME" | "TIMESTAMP" => "DATETIME".into(),
            "Time" => "TIME".into(),
            "JSON" => "JSON".into(),
            _ => return None,
        })
    }

    fn function<'a>(&self, name: &'a str) -> &'a str {
        match name {
            "random" => "rand",
            name => name,
        }
    }

    fn updates_several(&self) -> bool {
        true
    }

    fn returns(&self) -> bool {
        false
    }
}

pub struct PostgreSql;

impl Dialect for PostgreSql {
    fn quote(&self) -> char {
        '"'
    }

    fn is_reserved(&self, word: &str) -> bool {
        static WORDS: LazyLock<HashSet<&str>> =
            LazyLock::new(|| POSTGRESQL.split_whitespace().collect());
        WORDS.contains(word)
    }

    fn inner_join(&self) -> &'static str {
        " JOIN "
    }

    fn constant(&self, value: bool) -> &'static str {
        if value { "true" } else { "false" }
    }

    fn is(&self, p: &mut Printer, value: &Expr, yes: bool) {
        if !yes {
            p.text("NOT ");
        }
        p.expr(value);
    }

    fn concat(&self, p: &mut Printer, parts: &[Expr]) {
        p.list(parts, " || ");
    }

    fn divide(&self, p: &mut Printer, a: &Expr, b: &Expr) {
        p.expr(a);
        // A division of whole numbers would lose the rest.
        p.text(" / CAST(");
        p.expr(b);
        let is_float = matches!(b, Expr::Param(n) if n.contains('.') && n.parse::<f64>().is_ok());
        p.text(if is_float { " AS FLOAT" } else { " AS NUMERIC" });
        if let Some((before, after)) = digits(b) {
            p.text(&format!("({before}, {after})"));
        }
        p.text(")");
    }

    fn divide_floor(&self, p: &mut Printer, a: &Expr, b: &Expr) {
        let whole = |e: &Expr| match e {
            Expr::Column { data, .. } => *data == Data::Integer,
            Expr::Param(text) => text.chars().all(|c| c.is_ascii_digit()),
            _ => false,
        };
        let floor = !(whole(a) && whole(b));
        if floor {
            p.text("FLOOR(");
        }
        p.expr(a);
        p.text(" / ");
        p.expr(b);
        if floor {
            p.text(")");
        }
    }

    fn like(&self, p: &mut Printer, like: Like) {
        p.expr(like.value);
        p.text(match (like.not, like.ignore_case) {
            (false, false) => " LIKE ",
            (true, false) => " NOT LIKE ",
            (false, true) => " ILIKE ",
            (true, true) => " NOT ILIKE ",
        });
        if matches!(like.how, Match::Contains | Match::Ends) {
            p.text("'%' || ");
        }
        p.expr(like.pattern);
        if matches!(like.how, Match::Contains | Match::Starts) {
            p.text(" || '%'");
        }
    }

    fn regex(&self, not: bool) -> &'static str {
        if not { " !~ " } else { " ~ " }
    }

    fn page(&self, p: &mut Printer, limit: Option<&Expr>, offset: Option<&Expr>) {
        match limit {
            Some(limit) => {
                p.text(" LIMIT ");
                p.expr(limit);
            }
            None if offset.is_some() => p.text(" LIMIT ALL"),
            None => {}
        }
        if let Some(offset) = offset {
            p.text(" OFFSET ");
            p.expr(offset);
        }
    }

    fn lock(&self, p: &mut Printer, lock: &Lock) {
        p.text(if lock.read {
            " FOR SHARE"
        } else {
            " FOR UPDATE"
        });
        locked(p, lock);
    }

    fn cast(&self, ty: &str, args: &[String]) -> Option<String> {
        Some(match ty {
            "String" | "Unicode" | "VARCHAR" | "str" => sized("VARCHAR", args),
            "Text" | "UnicodeText" | "TEXT" => "TEXT".into(),
            "Integer" | "INTEGER" | "int" => "INTEGER".into(),
            "BigInteger" | "BIGINT" => "BIGINT".into(),
            "SmallInteger" => "SMALLINT".into(),
            "Numeric" | "NUMERIC" | "DECIMAL" => sized("NUMERIC", args),
            "Float" | "FLOAT" => "FLOAT".into(),
            "Boolean" => "BOOLEAN".into(),
            "Date" | "DATE" => "DATE".into(),
            "DateTime" | "TIMESTAMP" => "TIMESTAMP WITHOUT TIME ZONE".into(),
            "Time" => "TIME WITHOUT TIME ZONE".into(),
            "JSON" | "JSONB" | "UUID" => ty.into(),
            "Uuid" => "UUID".into(),
            _ => return None,
        })
    }

    fn function<'a>(&self, name: &'a str) -> &'a str {
        name
    }

    fn updates_several(&self) -> bool {
        false
    }

    fn returns(&self) -> bool {
        true
    }
}

fn locked(p: &mut Printer, lock: &Lock) {
    if !lock.of.is_empty() {
        p.text(" OF ");
        for (i, name) in lock.of.iter().enumerate() {
            if i > 0 {
                p.text(", ");
            }
            p.name(name);
        }
    }
    if lock.nowait {
        p.text(" NOWAIT");
    }
    if lock.skip {
        p.text(" SKIP LOCKED");
    }
}

const MYSQL: &str = "\
    accessible add admin all alter analyze and array as asc asensitive before between bigint \
    binary blob both by call cascade case change char character check collate column \
    condition constraint continue convert create cross cube cume_dist current_date \
    current_time current_timestamp current_user cursor database databases day_hour \
    day_microsecond day_minute day_second dec decimal declare default delayed delete \
    dense_rank desc describe deterministic distinct distinctrow div double drop dual each \
    else elseif empty enclosed escaped except exists exit explain false fetch first_value \
    float float4 float8 for force foreign from fulltext function general generated get \
    get_master_public_key grant group grouping groups having high_priority hour_microsecond \
    hour_minute hour_second if ignore ignore_server_ids in index infile inner inout \
    insensitive insert int int1 int2 int3 int4 int8 integer intersect interval into \
    io_after_gtids io_before_gtids is iterate join json_table key keys kill lag last_value \
    lateral lead leading leave left like limit linear lines load localtime localtimestamp \
    lock long longblob longtext loop low_priority master_bind master_heartbeat_period \
    master_ssl_verify_server_cert match maxvalue mediumblob mediumint mediumtext member \
    middleint minute_microsecond minute_second mod modifies natural no_write_to_binlog not \
    nth_value ntile null numeric of on optimize optimizer_costs option optionally or order \
    out outer outfile over parallel parse_gcol_expr partition percent_rank persist \
    persist_only precision primary procedure purge qualify range rank read read_write reads \
    real recursive references regexp release rename repeat replace require resignal restrict \
    return revoke right rlike role row row_number rows schema schemas second_microsecond \
    select sensitive separator set show signal slow smallint spatial specific sql \
    sql_after_gtids sql_before_gtids sql_big_result sql_calc_found_rows sql_small_result \
    sqlexception sqlstate sqlwarning ssl starting stored straight_join system table \
    terminated then tinyblob tinyint tinytext to trailing trigger true undo union unique \
    unlock unsigned update usage use using utc_date utc_time utc_timestamp values varbinary \
    varchar varcharacter varying virtual when where while window with write xor year_month \
    zerofill";

const POSTGRESQL: &str = "\
    all analyse analyze and any array as asc asymmetric authorization between binary both \
    case cast check collate column constraint create cross current_catalog current_date \
    current_role current_schema current_time current_timestamp current_user default \
    deferrable desc distinct do else end except false fetch for foreign freeze from full \
    grant group having ilike in initially inner intersect into is isnull join leading left \
    like limit localtime localtimestamp natural new not notnull null of off offset old on \
    only or order outer over overlaps placing primary references returning right select \
    session_user similar some symmetric table then to trailing true union unique user using \
    variadic verbose when where window with";

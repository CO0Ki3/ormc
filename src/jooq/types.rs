//! The types of columns and values, as far as they show in the SQL.
//!
//! A database such as PostgreSQL cannot tell every type of a parameter, so jOOQ writes
//! `cast(? as uuid)` for some of them.

use crate::names::last;
use crate::program::{Arg, Expr, ExprKind, Literal, TypeRef};
use crate::report::Dialect;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    pub base: Base,
    /// `(6)` or `(10, 2)`, or nothing.
    pub size: String,
    pub is_array: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Base {
    Varchar,
    Char,
    Clob,
    Boolean,
    Tinyint,
    Smallint,
    Integer,
    Bigint,
    Numeric,
    Decimal,
    Double,
    Real,
    Float,
    Date,
    Time,
    Timestamp,
    TimeWithZone,
    TimestampWithZone,
    Instant,
    Uuid,
    Json,
    Jsonb,
    Xml,
    Blob,
    Interval,
    /// By its schema and its name.
    Enum(Option<String>, String),
    /// jOOQ takes the type of the value for it, since nothing else says one.
    Object,
    /// There is a type, but the source does not say which one.
    Unknown,
    /// No value but a table.
    Rows,
}

use Base::*;

/// The names in `SQLDataType`, and those of a column in SQL.
const NAMES: [(&str, Base); 86] = [
    ("VARCHAR", Varchar),
    ("NVARCHAR", Varchar),
    ("LONGVARCHAR", Varchar),
    ("LONGNVARCHAR", Varchar),
    ("CHARACTER VARYING", Varchar),
    ("VARCHAR2", Varchar),
    ("CITEXT", Varchar),
    ("CHAR", Char),
    ("NCHAR", Char),
    ("BPCHAR", Char),
    ("CHARACTER", Char),
    ("CLOB", Clob),
    ("NCLOB", Clob),
    ("TEXT", Clob),
    ("TINYTEXT", Clob),
    ("MEDIUMTEXT", Clob),
    ("LONGTEXT", Clob),
    ("BOOLEAN", Boolean),
    ("BOOL", Boolean),
    ("BIT", Boolean),
    ("TINYINT", Tinyint),
    ("TINYINTUNSIGNED", Tinyint),
    ("SMALLINT", Smallint),
    ("SMALLINTUNSIGNED", Smallint),
    ("INT2", Smallint),
    ("SMALLSERIAL", Smallint),
    ("YEAR", Integer),
    ("INTEGER", Integer),
    ("INTEGERUNSIGNED", Integer),
    ("INT", Integer),
    ("INT4", Integer),
    ("SERIAL", Integer),
    ("SERIAL4", Integer),
    ("MEDIUMINT", Integer),
    ("BIGINT", Bigint),
    ("BIGINTUNSIGNED", Bigint),
    ("INT8", Bigint),
    ("BIGSERIAL", Bigint),
    ("SERIAL8", Bigint),
    ("NUMERIC", Numeric),
    ("NUMBER", Numeric),
    ("DECIMAL_INTEGER", Numeric),
    ("DECIMAL", Decimal),
    ("DEC", Decimal),
    ("DOUBLE", Double),
    ("DOUBLE PRECISION", Double),
    ("FLOAT8", Double),
    ("FLOAT", Float),
    ("REAL", Real),
    ("FLOAT4", Real),
    ("DATE", Date),
    ("LOCALDATE", Date),
    ("TIME", Time),
    ("LOCALTIME", Time),
    ("TIME WITHOUT TIME ZONE", Time),
    ("TIMESTAMP", Timestamp),
    ("LOCALDATETIME", Timestamp),
    ("DATETIME", Timestamp),
    ("TIMESTAMP WITHOUT TIME ZONE", Timestamp),
    ("TIMEWITHTIMEZONE", TimeWithZone),
    ("OFFSETTIME", TimeWithZone),
    ("TIME WITH TIME ZONE", TimeWithZone),
    ("TIMETZ", TimeWithZone),
    ("TIMESTAMPWITHTIMEZONE", TimestampWithZone),
    ("OFFSETDATETIME", TimestampWithZone),
    ("TIMESTAMP WITH TIME ZONE", TimestampWithZone),
    ("TIMESTAMPTZ", TimestampWithZone),
    ("INSTANT", Instant),
    ("UUID", Uuid),
    ("JSON", Json),
    ("JSONB", Jsonb),
    ("XML", Xml),
    ("BLOB", Blob),
    ("BYTEA", Blob),
    ("BINARY", Blob),
    ("VARBINARY", Blob),
    ("LONGVARBINARY", Blob),
    ("TINYBLOB", Blob),
    ("MEDIUMBLOB", Blob),
    ("LONGBLOB", Blob),
    ("INTERVAL", Interval),
    ("INTERVALDAYTOSECOND", Interval),
    ("INTERVALYEARTOMONTH", Interval),
    ("INTERVALYEARTOSECOND", Interval),
    ("OTHER", Object),
    ("ROWID", Unknown),
];

/// What jOOQ takes for the values of these classes.
const CLASSES: [(&str, Base); 38] = [
    ("String", Varchar),
    ("Boolean", Boolean),
    ("boolean", Boolean),
    ("Byte", Tinyint),
    ("byte", Tinyint),
    ("Short", Smallint),
    ("short", Smallint),
    ("Integer", Integer),
    ("Int", Integer),
    ("int", Integer),
    ("Long", Bigint),
    ("long", Bigint),
    ("BigDecimal", Numeric),
    ("BigInteger", Decimal),
    ("Double", Double),
    ("double", Double),
    ("Float", Real),
    ("float", Real),
    ("UByte", Tinyint),
    ("UShort", Smallint),
    ("UInteger", Integer),
    ("ULong", Bigint),
    ("LocalDate", Date),
    ("Date", Date),
    ("LocalTime", Time),
    ("Time", Time),
    ("LocalDateTime", Timestamp),
    ("Timestamp", Timestamp),
    ("OffsetDateTime", TimestampWithZone),
    ("OffsetTime", TimeWithZone),
    ("Instant", Instant),
    ("UUID", Uuid),
    ("Uuid", Uuid),
    ("JSON", Json),
    ("JSONB", Jsonb),
    ("XML", Xml),
    ("YearToSecond", Interval),
    ("Object", Object),
];

impl From<Base> for Type {
    fn from(base: Base) -> Type {
        Type {
            base,
            size: String::new(),
            is_array: false,
        }
    }
}

impl Type {
    pub fn named(name: &str) -> Option<Type> {
        let name = name.to_uppercase();
        let found = NAMES.iter().find(|(known, _)| *known == name);
        found.map(|(_, base)| base.clone().into())
    }

    /// The type of the values of a class, as `cast(Long.class)` means it.
    pub fn of_class(name: &str) -> Option<Type> {
        let name = last(name);
        if matches!(name, "byte[]" | "ByteArray") {
            return Some(Blob.into());
        }
        if let Some(of) = name.strip_suffix("[]") {
            let one = Type::of_class(of)?;
            return Some(Type {
                is_array: true,
                ..one
            });
        }
        let found = CLASSES.iter().find(|(known, _)| *known == name);
        found.map(|(_, base)| base.clone().into())
    }

    pub fn of_type(ty: &TypeRef) -> Option<Type> {
        Type::of_class(&ty.name)
    }

    pub fn is(&self, base: Base) -> bool {
        self.base == base && !self.is_array
    }

    pub fn is_text(&self) -> bool {
        matches!(self.base, Varchar | Char | Clob) && !self.is_array
    }

    /// Whether a text can be compared with it as it is, or nobody knows better.
    pub fn may_be_text(&self) -> bool {
        self.is_text() || self.is_open()
    }

    pub fn is_time(&self) -> bool {
        matches!(
            self.base,
            Date | Time | Timestamp | TimeWithZone | TimestampWithZone | Instant
        )
    }

    /// Whether neither the column nor jOOQ says a type.
    pub fn is_open(&self) -> bool {
        matches!(self.base, Object | Unknown)
    }

    pub fn is_json(&self) -> bool {
        matches!(self.base, Json | Jsonb) && !self.is_array
    }

    /// Whether PostgreSQL gets a parameter of this type with a cast.
    pub fn needs_cast(&self) -> bool {
        self.is_array
            || self.is_time()
            || matches!(
                self.base,
                Uuid | Json | Jsonb | Xml | Double | Real | Float | Interval | Enum(..)
            )
    }

    /// The name behind `as` in a cast, if the type is known. A name of the database gets its
    /// quotes from the function.
    pub fn cast_name(&self, dialect: Dialect, quote: &dyn Fn(&str) -> String) -> Option<String> {
        let size = &self.size;
        let name = match dialect {
            Dialect::PostgreSql => match &self.base {
                Varchar => format!("varchar{size}"),
                Char => format!("char{size}"),
                Clob => "text".into(),
                Boolean => "boolean".into(),
                Tinyint | Smallint => "smallint".into(),
                Integer => "int".into(),
                Bigint => "bigint".into(),
                Numeric => format!("numeric{size}"),
                Decimal => format!("decimal{size}"),
                Double | Float => "double precision".into(),
                Real => "real".into(),
                Date => "date".into(),
                Time => format!("time{size}"),
                Timestamp => format!("timestamp{size}"),
                TimeWithZone => format!("time{size} with time zone"),
                TimestampWithZone | Instant => format!("timestamp{size} with time zone"),
                Uuid => "uuid".into(),
                Json => "json".into(),
                Jsonb => "jsonb".into(),
                Xml => "xml".into(),
                Blob => "bytea".into(),
                Interval => "interval".into(),
                Enum(Some(schema), name) => format!("{}.{}", quote(schema), quote(name)),
                Enum(None, name) => quote(name),
                Object | Unknown | Rows => return None,
            },
            Dialect::MySql => match &self.base {
                Varchar | Char => format!("char{size}"),
                Clob | Enum(..) | Uuid => "char".into(),
                Boolean => "unsigned".into(),
                Tinyint | Smallint | Integer | Bigint => "signed".into(),
                Numeric | Decimal | Double | Real | Float => format!("decimal{size}"),
                Date => "date".into(),
                Time => format!("time{size}"),
                Timestamp => format!("datetime{size}"),
                TimeWithZone => format!("time{size} with time zone"),
                TimestampWithZone => format!("timestamp{size} with time zone"),
                Instant => "instant".into(),
                Json | Jsonb => "json".into(),
                Blob => "binary".into(),
                Xml | Interval | Object | Unknown | Rows => return None,
            },
        };
        Some(match self.is_array {
            true => format!("{name}[]"),
            false => name,
        })
    }

    /// `SQLDataType.VARCHAR(20).nullable(false)`. `named` finds the type of an enum.
    pub fn of_code(e: &Expr, named: &dyn Fn(&str) -> Option<Type>) -> Type {
        let (object, name, args): (Option<&Expr>, &str, &[Arg]) = match &e.kind {
            ExprKind::Member { object, name, .. } => (Some(object), name, &[]),
            ExprKind::Call {
                object, name, args, ..
            } => (object.as_deref(), name, args),
            ExprKind::Name(name) => (None, name, &[]),
            ExprKind::TypeLiteral(ty) => {
                let known = Type::of_type(ty).or_else(|| named(&ty.name));
                return known.unwrap_or(Unknown.into());
            }
            _ => return Unknown.into(),
        };
        let inner = || object.map_or(Unknown.into(), |of| Type::of_code(of, named));
        let is_class = name.chars().all(|c| !c.is_lowercase());
        if is_class && let Some(mut ty) = Type::named(name) {
            let numbers = args.iter().filter_map(|a| match &a.value.kind {
                ExprKind::Literal(Literal::Number(n)) => Some(n.as_str()),
                _ => None,
            });
            let numbers: Vec<_> = numbers.collect();
            // The length of a text without an end is left out.
            if !numbers.is_empty() && numbers != ["2147483647"] {
                ty.size = format!("({})", numbers.join(", "));
            }
            return ty;
        }
        match name {
            "array" | "getArrayDataType" | "getArrayType" => Type {
                is_array: true,
                ..inner()
            },
            "asEnumDataType" => {
                let class = args.first().and_then(|a| match &a.value.kind {
                    ExprKind::TypeLiteral(ty) => named(&ty.name),
                    // `Status::class.java`
                    ExprKind::Member { object, .. } => match &object.kind {
                        ExprKind::TypeLiteral(ty) => named(&ty.name),
                        _ => None,
                    },
                    _ => None,
                });
                class.unwrap_or(Unknown.into())
            }
            // They change what Java gets, and not what the database has.
            "nullable"
            | "null_"
            | "notNull"
            | "identity"
            | "defaultValue"
            | "default_"
            | "asConvertedDataType"
            | "readonly"
            | "generatedAlwaysAs"
            | "stored"
            | "virtual"
            | "length"
            | "precision"
            | "scale"
            | "hidden"
            | "collation"
            | "characterSet"
            | "generatedByDefaultAsIdentity" => inner(),
            _ => Unknown.into(),
        }
    }

    /// `varchar(20)` or `timestamp(3) with time zone`, as a table in SQL has it.
    pub fn of_sql(text: &str) -> Type {
        let text = text.trim().to_uppercase();
        let is_array = text.ends_with("[]");
        let text = text.trim_end_matches("[]");
        let (name, size) = match (text.find('('), text.find(')')) {
            (Some(open), Some(close)) if open < close => {
                let name = format!("{}{}", text[..open].trim(), &text[close + 1..]);
                let size: Vec<_> = text[open + 1..close].split(',').map(str::trim).collect();
                (name, format!("({})", size.join(", ")))
            }
            _ => (text.to_string(), String::new()),
        };
        let name = name
            .trim_end_matches(" UNSIGNED")
            .trim_end_matches(" ZEROFILL");
        // `tinyint(1)` is what MySQL has for true and false.
        if name == "TINYINT" && size == "(1)" {
            return Boolean.into();
        }
        let mut ty = Type::named(name.trim()).unwrap_or(Unknown.into());
        if ty.is_time() || matches!(ty.base, Varchar | Char | Numeric | Decimal) {
            ty.size = size;
        }
        // The generator writes the precision that PostgreSQL has without one.
        let is_exact = matches!(ty.base, Time | Timestamp | TimeWithZone | TimestampWithZone);
        if is_exact && ty.size.is_empty() {
            ty.size = "(6)".into();
        }
        ty.is_array = is_array;
        ty
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_of_sql() {
        let quote = |name: &str| format!("\"{name}\"");
        for (text, want) in [
            ("varchar(20)", "varchar(20)"),
            ("character varying(20)", "varchar(20)"),
            ("timestamp(3) with time zone", "timestamp(3) with time zone"),
            ("timestamptz", "timestamp(6) with time zone"),
            ("numeric(10,2)", "numeric(10, 2)"),
            ("bigint unsigned", "bigint"),
            ("uuid", "uuid"),
            ("text[]", "text[]"),
            ("tinyint(1)", "boolean"),
            ("int(11)", "int"),
        ] {
            let name = Type::of_sql(text).cast_name(Dialect::PostgreSql, &quote);
            assert_eq!(name.as_deref(), Some(want), "{text}");
        }
        assert!(Type::of_sql("order_status").is(Unknown));
    }
}

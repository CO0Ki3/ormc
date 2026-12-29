//! What GORM and its drivers write differently for each database.

pub trait Dialect {
    /// Around names.
    fn quote(&self) -> char;

    /// What stands for the parameter with this number, counted from 1.
    fn parameter(&self, number: usize) -> String;

    /// Whether a changed row comes back with the statement.
    fn returns(&self) -> bool;

    /// Whether an update or a delete can have an order and a limit.
    fn limits_changes(&self) -> bool;

    /// `ON DUPLICATE KEY UPDATE` instead of `ON CONFLICT`
    fn duplicate_key(&self) -> bool;
}

pub struct MySql;

impl Dialect for MySql {
    fn quote(&self) -> char {
        '`'
    }

    fn parameter(&self, _number: usize) -> String {
        "?".into()
    }

    fn returns(&self) -> bool {
        false
    }

    fn limits_changes(&self) -> bool {
        true
    }

    fn duplicate_key(&self) -> bool {
        true
    }
}

pub struct PostgreSql;

impl Dialect for PostgreSql {
    fn quote(&self) -> char {
        '"'
    }

    fn parameter(&self, number: usize) -> String {
        format!("${number}")
    }

    fn returns(&self) -> bool {
        true
    }

    fn limits_changes(&self) -> bool {
        false
    }

    fn duplicate_key(&self) -> bool {
        false
    }
}

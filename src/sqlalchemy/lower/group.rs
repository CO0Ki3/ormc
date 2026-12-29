//! Parentheses. SQLAlchemy sets them when it puts an expression into another one, by
//! comparing how strongly the two operators bind.

use crate::sqlalchemy::query::{Match, Modifier, Op};
use crate::sqlalchemy::sql::Expr;

/// What an expression becomes a part of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Against {
    Op(Op),
    And,
    Or,
    /// The only condition of a `where`.
    Condition,
    Comma,
    Minus,
    Custom,
    Nothing,
}

const WEAKEST: i32 = -100;

fn strength(op: Op) -> i32 {
    match op {
        Op::Mul | Op::Div | Op::FloorDiv | Op::Rem => 8,
        Op::Add | Op::Sub => 7,
        Op::Concat | Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge | Op::Is | Op::IsNot => 5,
    }
}

/// How strongly the operator of an expression binds, if it has one.
fn binds(e: &Expr) -> Option<i32> {
    Some(match e {
        Expr::Binary(op, ..) => strength(*op),
        Expr::Concat(_) | Expr::In { .. } | Expr::InQuery { .. } | Expr::Between { .. } => 5,
        Expr::Regex(..) | Expr::Not(_) => 5,
        Expr::Like {
            how: Match::Like, ..
        } => 5,
        Expr::Like { .. } => WEAKEST,
        Expr::Custom(..) => 0,
        Expr::Minus(_) => 8,
        Expr::And(items) if !items.is_empty() => 3,
        Expr::Or(items) if !items.is_empty() => 2,
        Expr::Exists(_) => 0,
        Expr::Modified(Modifier::Asc | Modifier::Desc, _) => 3,
        Expr::Modified(Modifier::Distinct, _) => 5,
        _ => return None,
    })
}

/// Whether `a op b op c` means the same in any order.
fn is_even(e: &Expr, against: Against) -> bool {
    matches!(
        (e, against),
        (Expr::Binary(Op::Add, ..), Against::Op(Op::Add))
            | (Expr::Binary(Op::Mul, ..), Against::Op(Op::Mul))
            | (Expr::Concat(_), Against::Op(Op::Concat))
            | (Expr::And(_), Against::And)
            | (Expr::Or(_), Against::Or)
    )
}

pub fn group(e: Expr, against: Against) -> Expr {
    let Some(own) = binds(&e) else {
        // A column that stands for a condition.
        let conditions = [Against::And, Against::Or, Against::Condition];
        if conditions.contains(&against) && is_boolean(&e) {
            return Expr::Is(Box::new(e), true);
        }
        return e;
    };
    let other = match against {
        Against::Op(op) => strength(op),
        Against::And => 3,
        Against::Or => 2,
        Against::Condition => -10,
        Against::Comma => -1,
        Against::Minus => 8,
        Against::Custom => 0,
        Against::Nothing => i32::MAX,
    };
    match own <= other && !is_even(&e, against) {
        true => Expr::Group(Box::new(e)),
        false => e,
    }
}

fn is_boolean(e: &Expr) -> bool {
    use crate::sqlalchemy::model::Data;
    matches!(
        e,
        Expr::Column {
            data: Data::Boolean,
            ..
        }
    )
}

/// `and_()` without conditions, which leaves no trace.
pub fn is_empty(e: &Expr) -> bool {
    matches!(e, Expr::And(items) | Expr::Or(items) if items.is_empty())
}

fn list(all: Vec<Expr>, is_and: bool) -> Expr {
    let make = |items| match is_and {
        true => Expr::And(items),
        false => Expr::Or(items),
    };
    let ends = |e: &Expr| matches!((e, is_and), (Expr::False, true) | (Expr::True, false));
    let nothing = |e: &Expr| matches!((e, is_and), (Expr::True, true) | (Expr::False, false));
    if all.is_empty() {
        return make(vec![]);
    }
    if let Some(one) = all.iter().find(|e| ends(e)) {
        return one.clone();
    }
    let constant = all.iter().find(|e| nothing(e)).cloned();
    let mut rest: Vec<Expr> = all
        .into_iter()
        .filter(|e| !nothing(e) && !is_empty(e))
        .collect();
    match (rest.len(), constant) {
        (0, Some(constant)) => constant,
        (0, None) => make(vec![]),
        (1, _) => group(rest.remove(0), Against::Condition),
        _ => {
            let against = if is_and { Against::And } else { Against::Or };
            let mut items = vec![];
            for e in rest {
                match group(e, against) {
                    Expr::And(inner) if is_and => items.extend(inner),
                    Expr::Or(inner) if !is_and => items.extend(inner),
                    e => items.push(e),
                }
            }
            make(items)
        }
    }
}

pub fn and(all: Vec<Expr>) -> Expr {
    list(all, true)
}

pub fn or(all: Vec<Expr>) -> Expr {
    list(all, false)
}

pub fn negate(e: Expr) -> Expr {
    match e {
        Expr::Binary(op, a, b) => {
            let op = match op {
                Op::Eq => Op::Ne,
                Op::Ne => Op::Eq,
                Op::Lt => Op::Ge,
                Op::Le => Op::Gt,
                Op::Gt => Op::Le,
                Op::Ge => Op::Lt,
                Op::Is => Op::IsNot,
                Op::IsNot => Op::Is,
                _ => return Expr::Not(Box::new(Expr::Group(Box::new(Expr::Binary(op, a, b))))),
            };
            Expr::Binary(op, a, b)
        }
        Expr::In { value, items, not } => Expr::In {
            value,
            items,
            not: !not,
        },
        Expr::InQuery { value, query, not } => Expr::InQuery {
            value,
            query,
            not: !not,
        },
        Expr::Between {
            value,
            from,
            to,
            not,
        } => Expr::Between {
            value,
            from,
            to,
            not: !not,
        },
        Expr::Like {
            value,
            pattern,
            how,
            ignore_case,
            escape,
            not,
        } => Expr::Like {
            value,
            pattern,
            how,
            ignore_case,
            escape,
            not: !not,
        },
        Expr::Regex(a, b, not) => Expr::Regex(a, b, !not),
        Expr::Is(e, yes) => Expr::Is(e, !yes),
        Expr::Group(e) => negate(*e),
        Expr::Not(e) => match *e {
            Expr::Group(e) => *e,
            e => e,
        },
        Expr::True => Expr::False,
        Expr::False => Expr::True,
        e if is_boolean(&e) => Expr::Is(Box::new(e), false),
        e if is_empty(&e) => e,
        e => Expr::Not(Box::new(group(e, Against::Nothing))),
    }
}

//! The query IR as text, for people who want to see it.

use super::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query};
use crate::guard::Guard;
use crate::program::Literal;
use std::fmt::{self, Display, Formatter};

impl Display for Query {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let verb = format!("{:?}", self.verb).to_lowercase();
        write!(f, "{verb} query")?;
        self.clauses.iter().try_for_each(|c| write!(f, "\n  {c}"))
    }
}

impl Display for Clause {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        // Every condition gets a line, since each can depend on something else.
        let (word, e) = match &self.kind {
            ClauseKind::Where(e) => ("where", e),
            ClauseKind::Having(e) => ("having", e),
            kind => return write!(f, "{kind}{}", when(&self.guard)),
        };
        let mut items = vec![];
        operands(e, &mut items);
        if let [one] = items[..] {
            return write!(f, "{word} {}{}", Line(one), when(&self.guard));
        }
        write!(f, "{word} all of{}", when(&self.guard))?;
        items
            .iter()
            .try_for_each(|e| write!(f, "\n    {}", Line(e)))
    }
}

/// What `and` joins, without what adds nothing.
fn operands<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Call(Op::And, items) => items.iter().for_each(|e| operands(e, out)),
        Expr::Call(Op::Or, items) if items.len() == 1 => operands(&items[0], out),
        Expr::Nothing => {}
        e => out.push(e),
    }
}

fn when(guard: &Guard) -> String {
    match *guard == Guard::ALWAYS {
        true => String::new(),
        false => format!("    if {guard}"),
    }
}

/// An expression that has a line of its own, with its condition at the end.
struct Line<'a>(&'a Expr);

impl Display for Line<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self.0 {
            Expr::Choice(items) => match &items[..] {
                [(guard, e)] | [(guard, e), (_, Expr::Nothing)] => {
                    write!(f, "{e}{}", when(guard))
                }
                [(guard, Expr::Nothing), (_, e)] => {
                    write!(f, "{e}{}", when(&guard.clone().negate()))
                }
                _ => write!(f, "{}", self.0),
            },
            e => write!(f, "{e}"),
        }
    }
}

fn list(items: &[Expr]) -> String {
    let items: Vec<_> = items.iter().map(Expr::to_string).collect();
    items.join(", ")
}

impl Display for ClauseKind {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            ClauseKind::Select(items) => write!(f, "select {}", list(items)),
            ClauseKind::Distinct => write!(f, "distinct"),
            ClauseKind::From(Expr::Var(var)) => write!(f, "from {}: {}", var.name, var.entity),
            ClauseKind::From(e) => write!(f, "from {e}"),
            ClauseKind::Join {
                kind,
                target,
                alias,
            } => {
                let kind = match kind {
                    JoinKind::Inner => "inner",
                    JoinKind::Left => "left",
                    JoinKind::Right => "right",
                };
                write!(f, "{kind} join ")?;
                match target {
                    Expr::Var(var) => write!(f, "{}", var.entity)?,
                    e => write!(f, "{e}")?,
                }
                match alias {
                    Some(var) => write!(f, " as {}: {}", var.name, var.entity),
                    None => Ok(()),
                }
            }
            ClauseKind::On(e) => write!(f, "on {e}"),
            ClauseKind::Fetch => write!(f, "fetch the last join"),
            ClauseKind::Where(e) => write!(f, "where {e}"),
            ClauseKind::GroupBy(items) => write!(f, "group by {}", list(items)),
            ClauseKind::Having(e) => write!(f, "having {e}"),
            ClauseKind::OrderBy(items) => write!(f, "order by {}", list(items)),
            ClauseKind::Limit(e) => write!(f, "limit {e}"),
            ClauseKind::Offset(e) => write!(f, "offset {e}"),
            ClauseKind::Set(a, b) => write!(f, "set {a} = {b}"),
            ClauseKind::Lock(mode) => write!(f, "lock {mode}"),
            ClauseKind::Graph {
                entity,
                paths,
                only,
            } => {
                let rest = if *only {
                    ", and nothing else at once"
                } else {
                    ""
                };
                write!(f, "fetch {} with {entity}{rest}", paths.join(", "))
            }
            ClauseKind::Hole(why) => write!(f, "<unknown: {why}>"),
        }
    }
}

impl Display for Expr {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Expr::Var(var) => write!(f, "{}", var.name),
            Expr::Path(e, name) => write!(f, "{e}.{name}"),
            Expr::Param(text) => write!(f, "param({text})"),
            Expr::Literal(literal) => write!(f, "param({})", literal_text(literal)),
            Expr::Inline(literal) => write!(f, "{}", literal_text(literal)),
            Expr::Constant(name) => write!(f, "{name}"),
            Expr::Call(op, items) => {
                let sign = match op {
                    Op::And => "and",
                    Op::Or => "or",
                    Op::Eq => "=",
                    Op::Ne => "<>",
                    Op::Lt => "<",
                    Op::Le => "<=",
                    Op::Gt => ">",
                    Op::Ge => ">=",
                    Op::In => "in",
                    Op::NotIn => "not in",
                    Op::Like => "like",
                    Op::Add => "+",
                    Op::Sub => "-",
                    Op::Mul => "*",
                    Op::Div => "/",
                    _ => {
                        let mut name = format!("{op:?}");
                        name[..1].make_ascii_lowercase();
                        return write!(f, "{name}({})", list(items));
                    }
                };
                let items: Vec<_> = items.iter().map(|e| inside(e, *op)).collect();
                write!(f, "{}", items.join(&format!(" {sign} ")))
            }
            Expr::Function(name, items) => write!(f, "{name}({})", list(items)),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => {
                let nulls = match nulls_first {
                    Some(true) => " nulls first",
                    Some(false) => " nulls last",
                    None => "",
                };
                let way = if *descending { " desc" } else { "" };
                write!(f, "{value}{way}{nulls}")
            }
            Expr::Case {
                branches,
                otherwise,
                ..
            } => {
                write!(f, "case")?;
                for (test, value) in branches {
                    write!(f, " when {test} then {value}")?;
                }
                match otherwise {
                    Some(e) => write!(f, " else {e} end"),
                    None => write!(f, " end"),
                }
            }
            Expr::Query(query) => {
                let text = query.to_string().replace('\n', "\n      ");
                write!(f, "({text})")
            }
            Expr::Choice(items) => {
                write!(f, "one of {{")?;
                for (i, (guard, e)) in items.iter().enumerate() {
                    let start = if i == 0 { " " } else { "; " };
                    match *guard == Guard::ALWAYS {
                        true => write!(f, "{start}else {e}")?,
                        false => write!(f, "{start}{e} if {guard}")?,
                    }
                }
                write!(f, " }}")
            }
            Expr::Tuple(items) => write!(f, "({})", list(items)),
            Expr::Nothing => write!(f, "nothing"),
            Expr::Again(_, others) => write!(f, "the same {others}"),
            Expr::Hole(why) => write!(f, "<unknown: {why}>"),
        }
    }
}

/// An operand, in parentheses if it has an operator of another kind.
fn inside(e: &Expr, around: Op) -> String {
    match e {
        Expr::Call(op @ (Op::And | Op::Or), items) if *op != around && items.len() > 1 => {
            format!("({e})")
        }
        e => e.to_string(),
    }
}

fn literal_text(literal: &Literal) -> String {
    match literal {
        Literal::Null => "null".into(),
        Literal::Bool(b) => b.to_string(),
        Literal::Number(n) => n.clone(),
        Literal::Text(text) => format!("{text:?}"),
    }
}

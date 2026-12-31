//! Follows the code with symbols instead of values.
//!
//! Both sides of a branch are followed, one after the other. What happens on a
//! side is recorded together with the condition that leads there. Nothing is
//! ever run, and what cannot be followed becomes an unknown value with a reason.

use crate::guard::{Atom, Guard, Test, allow, exhausted, left, taken};
use crate::names::{Callee, Names, Type, is_last, last, parent};
use crate::program::*;
use crate::report::{Dialect, Load, Statement};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

/// A query that is sent to the database.
pub struct Sent {
    /// `OrderQueries.search`
    pub function: String,
    pub span: Span,
    /// Sent only if this holds.
    pub guard: Guard,
    pub query: Box<dyn Statements>,
}

/// A query with conditions still open.
pub trait Statements {
    fn atoms(&self, out: &mut BTreeSet<Atom>);

    /// The conditions of its parts, which can be about less than all of its questions when
    /// it is known that it is sent.
    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        let mut atoms = BTreeSet::new();
        self.atoms(&mut atoms);
        atoms.into_iter().for_each(|atom| see(&Guard::from(atom)));
    }

    /// Adds what an annotation around the query asks for. Few libraries need it.
    fn lock(&mut self, _mode: &str) {}

    /// Whether there is such a statement at all. Some databases need one more.
    fn exists(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> bool {
        true
    }

    /// Which associations of its rows it takes along, as paths, and when.
    fn fetched(&self) -> Vec<(Guard, String)> {
        vec![]
    }

    /// The only database it is for, if the code says so.
    fn database(&self) -> Option<&'static str> {
        None
    }

    /// Whether it is the same query. Only for libraries whose queries come from thousands of
    /// callers, as in tests.
    fn same(&self, _other: &dyn Statements) -> bool {
        false
    }

    /// What `same` compares.
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        None
    }

    /// The query as the library keeps it, as text for people.
    fn ir(&self) -> String {
        String::new()
    }

    /// The tree of the statement for these answers, as `{:#?}` prints it.
    fn tree(&self, _yes: &BTreeSet<Atom>) -> String {
        String::new()
    }

    /// The statement as a file has it, if it is from one.
    fn text(&self) -> Option<&crate::oir::sql::Text> {
        None
    }

    /// The statement if exactly these questions are answered with yes.
    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement;

    /// What somebody who reads the statement should know, one line each.
    fn notes(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> Vec<String> {
        vec![]
    }

    /// The method that sends it, such as `Carts.save`, if nobody wrote a query for it.
    fn call(&self) -> Option<&str> {
        None
    }

    /// How often the statement is sent, in words, if that is not once.
    fn first(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> String {
        String::new()
    }

    /// When it is sent, in words, if no line of the code sends it.
    fn head(&self) -> Option<&str> {
        None
    }

    /// Whether it is a query, which makes a session write first what the query needs.
    fn is_query(&self) -> bool {
        true
    }

    /// The query alone, if its rows are deleted one by one after it.
    fn rows(&self) -> Option<Rc<dyn Statements>> {
        None
    }

    /// The tables that it needs, which tells whether what waits has to be written first.
    fn reach(&self, _yes: &BTreeSet<Atom>) -> Reach {
        Reach::Unknown
    }

    /// What the ORM loads by itself right after that statement.
    fn loads(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> Vec<Load> {
        vec![]
    }
}

/// The tables that a query needs.
#[derive(Clone, Debug, PartialEq)]
pub enum Reach {
    Tables(BTreeSet<String>),
    /// Nobody looks at its text, so it could need all of them.
    All,
    Unknown,
}

/// Done to one alternative of a value.
type Work<'w, 'p, L> = &'w mut dyn FnMut(&mut Interpreter<'p, L>, Val<'p, L>) -> Val<'p, L>;
type Val<'p, L> = Value<'p, <L as Library<'p>>::Part>;
pub type Args<'p, P> = Vec<(Option<String>, Value<'p, P>)>;

/// What an ORM and the language around it mean. The interpreter follows the code of the
/// program and asks this for everything that has no source.
///
/// A new ORM implements it with values of its own, and does not have to change the
/// interpreter. The functions of a language that several ORMs share go into a file like
/// `jvm.rs`.
pub trait Library<'p>: Sized {
    /// A value that only the library knows, such as a query that is being built. If it
    /// changes in place, keep it in the library and let the value be its number.
    type Part: Clone;

    /// Whether the code is a script. Then what is left out is `undefined`, for which
    /// `Value::Unit` stands, code outside of functions runs, members of `this` are only
    /// found with it in front, and the library looks up every name that is no variable.
    const SCRIPT: bool = false;

    // ---- where to look

    /// Whether functions in this file can make a query on their own.
    fn relevant(me: &Interpreter<'p, Self>, file: &'p File) -> bool;

    /// Whether a function in this file is only followed for a few steps when somebody calls
    /// it. It is `own` if it is reported on its own as well.
    fn is_aside(me: &Interpreter<'p, Self>, file: &'p File, _own: bool) -> bool {
        !me.is_relevant(file)
    }

    /// Steps to work out the conditions of the function that is followed next.
    fn budget(_me: &Interpreter<'p, Self>) -> usize {
        Self::TANGLE
    }

    /// A function is about to be followed on its own.
    fn begin(_me: &mut Interpreter<'p, Self>, _callee: Callee<'p>, _owner: Option<Type<'p>>) {}

    /// If a function that was too large can be followed again with less to look at, this
    /// makes it so and gives what stands for the rest. It is asked until it gives nothing.
    fn simplify(
        _me: &mut Interpreter<'p, Self>,
        _callee: Callee<'p>,
    ) -> Option<Vec<Box<dyn Statements>>> {
        None
    }

    /// Forgets everything before the next function is followed.
    fn reset(&mut self);

    /// What was made before a loop with an unknown number of rounds must not simply
    /// change inside of it. Loops can be nested.
    fn enter_loop(&mut self);
    fn leave_loop(&mut self);

    // ---- values

    /// A parameter or a field of which only the type is known.
    fn typed(
        me: &Interpreter<'p, Self>,
        file: &File,
        ty: &TypeRef,
        text: &str,
    ) -> Option<Val<'p, Self>>;

    /// Whether a value of this type can be null.
    fn nullable(file: &File, ty: &TypeRef) -> bool;

    /// The code that it stands for, for conditions and parameters.
    fn text(me: &Interpreter<'p, Self>, part: &Self::Part) -> String;

    /// Whether it ends up in a query. False for what only makes queries.
    fn is_part(_part: &Self::Part) -> bool {
        true
    }

    /// When a value counts as true, if that is not what its text says.
    fn truth(_me: &Interpreter<'p, Self>, _value: &Val<'p, Self>) -> Option<Guard> {
        None
    }

    /// When a value is null, if that is not all to ask about it.
    fn null(_me: &Interpreter<'p, Self>, _value: &Val<'p, Self>) -> Option<Guard> {
        None
    }

    /// When two values are equal, if the language has rules of its own.
    fn equal(_me: &Interpreter<'p, Self>, _a: &Val<'p, Self>, _b: &Val<'p, Self>) -> Option<Guard> {
        None
    }

    /// An operator with a part on one side.
    fn operator(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &Val<'p, Self>,
        right: &Val<'p, Self>,
    ) -> Option<Val<'p, Self>>;

    /// A text that is put together from others, if the library cares for its pieces.
    fn concat(_me: &Interpreter<'p, Self>, _parts: &[Val<'p, Self>]) -> Option<Val<'p, Self>> {
        None
    }

    /// A call that was followed only in part, since it takes too long.
    fn gave_up(_me: &mut Interpreter<'p, Self>, _callee: Callee<'p>) {}

    /// An object was made, by code that has its source.
    fn made(_me: &mut Interpreter<'p, Self>, _object: &Object<'p, Self::Part>) {}

    /// Code without source gets an object, and may change what is in it.
    fn leaves(_me: &mut Interpreter<'p, Self>, _object: &Object<'p, Self::Part>) {}

    /// The end of a function that is reported on its own, and what it gives back. Without
    /// a function it is the value of a variable outside of them.
    fn finish(_me: &mut Interpreter<'p, Self>, _callee: Option<Callee<'p>>, _value: Val<'p, Self>) {
    }

    /// `-x` and `!x`
    fn unary(
        me: &mut Interpreter<'p, Self>,
        op: UnaryOp,
        part: &Self::Part,
    ) -> Option<Val<'p, Self>>;

    // ---- names

    /// A name that is no variable or field. It may still be a type of the program.
    fn name(me: &mut Interpreter<'p, Self>, name: &str, file: &'p File) -> Option<Val<'p, Self>>;

    /// `member` of the type `of`, because an import says so. It is `direct` if the import
    /// has this name and does not end with a star.
    fn imported(
        me: &mut Interpreter<'p, Self>,
        file: &'p File,
        of: &str,
        member: &str,
        direct: bool,
    ) -> Option<Val<'p, Self>>;

    /// A name inside of a function whose `this` is a part, if the part has it.
    fn own_member(
        me: &mut Interpreter<'p, Self>,
        part: &Self::Part,
        name: &str,
    ) -> Option<Val<'p, Self>>;

    fn member(me: &mut Interpreter<'p, Self>, part: &Self::Part, name: &str) -> Val<'p, Self>;

    /// The same with where the code asks for it. Only needed if that sends a query.
    fn member_at(
        me: &mut Interpreter<'p, Self>,
        part: &Self::Part,
        name: &str,
        _span: Span,
    ) -> Val<'p, Self> {
        Self::member(me, part, name)
    }

    /// Whether the library has a member, whatever the program has with the same name.
    fn has_library_member(
        _me: &Interpreter<'p, Self>,
        _object: &Val<'p, Self>,
        _name: &str,
    ) -> bool {
        false
    }

    /// Whether an object has a member from a class without source.
    fn inherits(
        _me: &Interpreter<'p, Self>,
        _object: &Object<'p, Self::Part>,
        _name: &str,
    ) -> bool {
        false
    }

    /// A member of any value, before all others are asked.
    fn property(
        _me: &mut Interpreter<'p, Self>,
        _object: &Val<'p, Self>,
        _name: &str,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// What `object?.` goes on with, if a value can stand for both cases.
    fn safe(_me: &Interpreter<'p, Self>, _object: &Val<'p, Self>) -> Option<Val<'p, Self>> {
        None
    }

    /// The arguments that `...value` stands for.
    fn all_of(
        _me: &mut Interpreter<'p, Self>,
        _value: &Val<'p, Self>,
    ) -> Option<Args<'p, Self::Part>> {
        None
    }

    /// The element that stands for all of them, if a loop over `values` has an unknown
    /// number of rounds although they are known otherwise.
    fn each_of(_me: &Interpreter<'p, Self>, _values: &Val<'p, Self>) -> Option<Val<'p, Self>> {
        None
    }

    /// A member of a type without an object.
    fn static_member(me: &mut Interpreter<'p, Self>, ty: &str, name: &str)
    -> Option<Val<'p, Self>>;

    // ---- calls

    /// Whether a value certainly has a method, so that no extension function is meant.
    fn has_member(me: &Interpreter<'p, Self>, object: &Val<'p, Self>, name: &str) -> bool;

    /// A property of a value that only its text tells.
    fn symbol_member(
        _me: &mut Interpreter<'p, Self>,
        _text: &str,
        _name: &str,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// A call without an object of what the type of `this` has without source.
    fn own_call(
        _me: &mut Interpreter<'p, Self>,
        _this: &Object<'p, Self::Part>,
        _name: &str,
        _args: &[(Option<String>, Val<'p, Self>)],
        _span: Span,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// A call with an object, unless an extension function of the program is meant.
    fn call(
        me: &mut Interpreter<'p, Self>,
        object: Val<'p, Self>,
        name: &str,
        args: Args<'p, Self::Part>,
        span: Span,
    ) -> Val<'p, Self>;

    /// A call without an object, of a function that is not in the program.
    fn call_function(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        args: Args<'p, Self::Part>,
        file: &'p File,
        ty: Option<Type<'p>>,
        span: Span,
    ) -> Val<'p, Self>;

    /// A call of `super` that no superclass in the program answers.
    fn call_super(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        args: &Args<'p, Self::Part>,
        span: Span,
    ) -> Option<Val<'p, Self>>;

    /// `new T(...)`, before the types of the program are asked.
    fn construct(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: &Args<'p, Self::Part>,
        file: &'p File,
    ) -> Option<Val<'p, Self>>;

    /// `new T(...)` of a type that is not in the program.
    fn construct_unknown(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: Args<'p, Self::Part>,
        span: Span,
    ) -> Val<'p, Self>;

    /// Code without source gets the part, and may change it.
    fn escape(me: &mut Interpreter<'p, Self>, part: &Self::Part, to: &str, span: Span);

    /// Stands for all that a function sends, if it cannot be followed to its end.
    fn too_large(&self, why: &str, span: Span) -> Box<dyn Statements> {
        self.hole(why, span)
    }

    /// Whether an argument stands for this one and all after it, as in `f(...args)`.
    fn is_open(_value: &Val<'p, Self>) -> bool {
        false
    }

    /// The value of a field, if the library knows it already.
    fn field(
        _me: &mut Interpreter<'p, Self>,
        _field: &'p Field,
        _file: &'p File,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// What a call of a function gives that was followed to its end. `text` is the call.
    fn result(
        _me: &mut Interpreter<'p, Self>,
        _callee: Callee<'p>,
        value: Val<'p, Self>,
        _text: impl FnOnce(&Interpreter<'p, Self>) -> String,
    ) -> Val<'p, Self> {
        value
    }

    /// A query of which nothing is known but the reason for that.
    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements>;

    // ---- what only some languages and libraries need

    /// A question whether a value is in a longer list than this stays one question.
    const MANY: usize = usize::MAX;

    /// A loop over a longer list than this is followed once, as if its length was not known.
    const ROUNDS: usize = usize::MAX;

    /// Steps for a call of a function that is followed on its own as well, and as many for
    /// its conditions. Only what it gives back is of interest then.
    const BESIDE: usize = usize::MAX;

    /// Steps to work out the conditions of one function.
    const TANGLE: usize = TANGLE;

    /// Steps for a whole program, of which one for a condition counts a fifth. What comes
    /// after them is followed with a quarter of the steps, so that a very large program ends
    /// as well.
    const PLENTY: usize = usize::MAX;

    /// Whether a loop starts with the values that a round before may have left, a value is
    /// known from the place in a round where it is computed, and what is in a loop depends
    /// on its test.
    const CAREFUL: bool = false;

    /// Whether something that is not understood can be null, if the library does not say it.
    const ASKS_NULL: bool = false;

    /// How much there is to say besides what is sent.
    fn said(_me: &Interpreter<'p, Self>) -> usize {
        0
    }

    /// A function was followed another time. What is said about it from a number on takes the
    /// place of what was said before, or is forgotten.
    fn choose(_me: &mut Interpreter<'p, Self>, _old: Range<usize>, _from: usize, _is_new: bool) {}

    /// Whether a private function is followed on its own if nobody who calls it could be
    /// followed as far as that, and what a function sends counts until it gets too hard.
    const LEFTOVERS: bool = false;

    /// Whether a function that calls itself is followed again.
    const RECURSES: bool = true;

    /// Whether the code shows all that an object has when it is made, so that a field without a
    /// value has the one of its type.
    const FIELDS: bool = false;

    /// Whether nothing goes on after a call of a function that throws, unless somebody catches
    /// it.
    fn fails(_me: &Interpreter<'p, Self>) -> bool {
        false
    }

    /// Whether a statement is reported without what has to hold before it, if that rules out all
    /// of its cases. Two different things can have the same name in conditions, and then the
    /// code before says something about the wrong one.
    const DOUBTS: bool = false;

    /// Whether a variable of a function counts before a member of what `this` is in a lambda, as
    /// in Kotlin.
    const LOCALS_FIRST: bool = false;

    /// Whether what a property sends is reported with its own name, and not in every function
    /// that reads it. A function that reads it has as many steps for that as for a call.
    const APART: bool = false;

    /// Whether a function of the program can get these arguments. If not, one of the library
    /// with the same name is meant: `fun transaction(id: Int)` is not `transaction { }`.
    fn accepts(
        _me: &Interpreter<'p, Self>,
        _callee: &Callee<'p>,
        _args: &[(Option<String>, Val<'p, Self>)],
    ) -> bool {
        true
    }

    /// Whether a function that a function of the program gets and never runs, as far as anybody
    /// can tell, runs an unknown number of times. The other one may have no code here.
    const RUNS_LEFT: bool = false;

    /// Whether an object has this function, and somebody can run it later.
    fn keeps(_me: &Interpreter<'p, Self>, _function: &Val<'p, Self>) -> bool {
        false
    }

    /// Whether a value has something in it that other functions can have put there.
    fn is_filled(value: &Val<'p, Self>) -> bool {
        matches!(value, Value::List(_))
    }

    /// The function with this name that extends `object`, if there are several.
    fn extension(
        _me: &Interpreter<'p, Self>,
        _object: &Val<'p, Self>,
        _name: &str,
        _args: usize,
        _file: &'p File,
        found: Option<Callee<'p>>,
    ) -> Option<Callee<'p>> {
        found
    }

    /// `all += one`, where `all` has this value: what it is after that. Without an answer it
    /// is `all = all + one`, which leaves the list as it was.
    fn grown(
        _me: &mut Interpreter<'p, Self>,
        _list: &Val<'p, Self>,
        _added: &Val<'p, Self>,
        _span: Span,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// A call of a function that is not in the program, whose result nobody uses, where `this`
    /// is something that it can change.
    fn may_change(_me: &mut Interpreter<'p, Self>, _this: &Val<'p, Self>, _name: &str) {}

    /// Whether reading a property can send a query, and which ones do.
    const LOADS: bool = false;

    fn loads(_me: &Interpreter<'p, Self>, _object: &Object<'p, Self::Part>, _name: &str) -> bool {
        false
    }

    /// Whether a function that needs no default values comes before one that does.
    const EXACT: bool = false;

    /// Whether a part of the library has a type with this name.
    fn is_a(_part: &Self::Part, _ty: &str) -> bool {
        false
    }

    /// Whether a function that another one gives back can run after the end of that one.
    const OUTLIVES: bool = false;

    /// Whether `super.all()` is what the library does for `this`.
    const SUPER_IS_OWN: bool = false;

    /// Whether the library is asked for `grown`.
    const GROWS: bool = false;

    /// Whether `load(id)` can call a function in the property `load` of `this`.
    const CALLS_FIELDS: bool = false;

    /// Whether two functions in the text of a question are told apart, as in
    /// `!code.any { it.isDigit() } && !code.any { it.isLetter() }`. Scripts always do.
    const TELLS_LAMBDAS: bool = false;

    /// Whether a `try` that is a value runs all its handlers and `finally` as well.
    const WHOLE_TRY: bool = false;

    /// Whether a private function outside of types is only found in its own file.
    const PRIVATE: bool = false;

    /// Whether another file can give a variable a value that was null or that starts with
    /// something else.
    const FROM_ELSEWHERE: bool = false;

    /// Whether the code in `init { }` of a type is followed as a function of its own.
    const INIT: bool = false;

    /// Whether a type is one of the program, and nothing that the library knows itself.
    fn is_plain(_me: &Interpreter<'p, Self>, _ty: Type<'p>) -> bool {
        true
    }

    /// Whether code without source can give a part of a query back that it gets as `value`.
    fn taints(me: &Interpreter<'p, Self>, value: &Val<'p, Self>) -> bool {
        me.is_part(value)
    }

    /// Whether what a constructor sends is reported.
    const CONSTRUCTORS: bool = false;

    /// Whether code has to write `this` for its members, and a name alone means none.
    const EXPLICIT: bool = false;

    /// Whether objects have members in capitals, as in `table.STATUS`, where `table` is a field.
    /// Otherwise that looks like a type in a package.
    const CAPITALS: bool = false;

    /// Whether the library has to know this file at all.
    fn reads(_file: &File) -> bool {
        true
    }

    /// Functions that a type inherits and that mean something else in it. They are
    /// followed once more, as if the type had them.
    fn inherited(_me: &Interpreter<'p, Self>, _ty: Type<'p>) -> Vec<Callee<'p>> {
        vec![]
    }

    /// Whether the functions of a type only mean something in the types that inherit them.
    fn is_template(_me: &Interpreter<'p, Self>, _ty: Type<'p>) -> bool {
        false
    }

    /// What `this` is when a function is followed on its own, if not an object.
    fn this(
        _me: &Interpreter<'p, Self>,
        _function: &'p Function,
        _ty: Type<'p>,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// What is known of a parameter when a function is followed on its own.
    fn parameter(
        _me: &mut Interpreter<'p, Self>,
        _file: &'p File,
        _param: &'p Param,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// Gives the arguments the names of the parameters, where the language has rules of
    /// its own for that.
    fn arguments(
        _me: &mut Interpreter<'p, Self>,
        _callee: Callee<'p>,
        args: Args<'p, Self::Part>,
    ) -> Args<'p, Self::Part> {
        args
    }

    /// The elements of a value with a star, if a known list is not all that it can be.
    fn spread(
        _me: &mut Interpreter<'p, Self>,
        _value: &Val<'p, Self>,
    ) -> Option<Vec<(Guard, Val<'p, Self>)>> {
        None
    }

    /// Whether a public function means something else with this argument than on its own.
    fn is_specific(me: &Interpreter<'p, Self>, value: &Val<'p, Self>) -> bool {
        me.is_part(value)
    }

    /// A call of a value that is no function of the program, if the library follows it
    /// itself or if it changes what it gets.
    fn call_value(
        _me: &mut Interpreter<'p, Self>,
        _function: &Val<'p, Self>,
        _args: &Args<'p, Self::Part>,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// Code without source, of which this is the name, gets the result of a function.
    fn gives_back(
        _me: &mut Interpreter<'p, Self>,
        _result: &Val<'p, Self>,
        _name: &str,
        _span: Span,
    ) {
    }

    /// When code without source, of which this is the name, runs a function that it gets.
    fn runs(
        _me: &mut Interpreter<'p, Self>,
        _name: &str,
        _function: &Val<'p, Self>,
        _span: Span,
    ) -> Guard {
        Guard::ALWAYS
    }

    /// A function without source runs for `this`, and may change it.
    fn runs_for(_me: &mut Interpreter<'p, Self>, _this: &Val<'p, Self>, _function: &str) {}

    /// The value of a parameter of a lambda that the call does not give.
    fn missing(_name: &str) -> Option<Val<'p, Self>> {
        None
    }

    /// `a.b.c`, where no variable has the name `a`.
    fn path(
        _me: &mut Interpreter<'p, Self>,
        _path: &str,
        _file: &'p File,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// A member of an object, before its fields are asked.
    fn object_member(
        _me: &mut Interpreter<'p, Self>,
        _object: &Object<'p, Self::Part>,
        _name: &str,
        _span: Span,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// `object[index]`
    fn index(
        _me: &mut Interpreter<'p, Self>,
        _object: &Val<'p, Self>,
        _index: &Val<'p, Self>,
        _span: Span,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// `object[index] = value`
    fn set_index(
        _me: &mut Interpreter<'p, Self>,
        _object: &Val<'p, Self>,
        _index: &Val<'p, Self>,
        _value: Val<'p, Self>,
    ) {
    }

    /// What is known of the elements that code without source gives to a function, if `text`
    /// is what it does with them.
    fn element_of(_me: &mut Interpreter<'p, Self>, _text: &str) -> Option<Val<'p, Self>> {
        None
    }

    /// A function made this from each element for something without source, whose result has
    /// this text.
    fn gives(_me: &mut Interpreter<'p, Self>, _text: &str, _value: &Val<'p, Self>) {}

    /// A loop adds this to a list, nobody knows how often.
    fn filled(_me: &mut Interpreter<'p, Self>, _list: usize, _value: &Val<'p, Self>) {}

    /// The element that stands for all, if loops have filled the list.
    fn filled_with(_me: &Interpreter<'p, Self>, _list: usize) -> Option<Val<'p, Self>> {
        None
    }

    /// A field of an object gets a value.
    fn assigned(
        _me: &mut Interpreter<'p, Self>,
        _object: &Object<'p, Self::Part>,
        _name: &str,
        _value: &Val<'p, Self>,
    ) {
    }

    /// What a loop over a value gives, if its elements are not known one by one.
    fn elements(
        _me: &mut Interpreter<'p, Self>,
        _values: &Val<'p, Self>,
        _span: Span,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// One part instead of two, if the library can say in it when each of them counts. It
    /// is asked when a value is read, and `join` when a variable gets one.
    fn merge(
        _me: &Interpreter<'p, Self>,
        _guard: &Guard,
        _then: &Self::Part,
        _otherwise: &Self::Part,
    ) -> Option<Self::Part> {
        None
    }

    /// What a variable is worth in and after a loop with an unknown number of rounds that
    /// changes it. Only asked if the loops are `CAREFUL`.
    fn varies(
        _me: &mut Interpreter<'p, Self>,
        name: &str,
        _old: &Val<'p, Self>,
        _span: Span,
    ) -> Val<'p, Self> {
        unknown(format!("{name} changes in a loop"))
    }

    /// Whether a loop starts a list again that is already followed for all of its rounds.
    fn is_refilled(
        _me: &Interpreter<'p, Self>,
        _old: &Val<'p, Self>,
        _new: &Val<'p, Self>,
    ) -> bool {
        false
    }

    /// Makes uncertain what a loop changes in another way than by an assignment to a name.
    /// Only asked if the loops are `CAREFUL`.
    fn vary_parts(
        _me: &mut Interpreter<'p, Self>,
        _body: &'p [Stmt],
        _scope: &Rc<Scope<'p, Self::Part>>,
        _span: Span,
    ) {
    }

    /// What a variable is worth after such a loop, now that it is known what the loop
    /// gives it, if that is not what `varies` said.
    fn varied(
        _me: &mut Interpreter<'p, Self>,
        _name: &str,
        _before: &Val<'p, Self>,
        _new: &Val<'p, Self>,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// Whether `varied` is asked again when the same round changes a variable once more, with
    /// all that the round has done to it.
    const VARIES_AGAIN: bool = false;

    /// What a variable holds after an assignment that happens under this condition.
    fn join(
        _me: &mut Interpreter<'p, Self>,
        guard: Guard,
        new: Val<'p, Self>,
        old: Val<'p, Self>,
    ) -> Val<'p, Self> {
        choice(guard, new, old)
    }

    /// What a name of the module holds before a function gives it a value, if names are
    /// `EXPLICIT`.
    fn module_value(_me: &mut Interpreter<'p, Self>, name: &str, _file: &'p File) -> Val<'p, Self> {
        unknown(format!("{name} has its value from elsewhere"))
    }

    /// The value of a variable for which the code says a type.
    fn with_type(
        _me: &mut Interpreter<'p, Self>,
        _file: &'p File,
        _ty: &TypeRef,
        value: Val<'p, Self>,
    ) -> Val<'p, Self> {
        value
    }

    /// A member of `this` gets a value, if that is a part, as in `apply { status = "new" }`.
    fn assign_own(
        _me: &mut Interpreter<'p, Self>,
        _part: &Self::Part,
        _name: &str,
        _value: &Val<'p, Self>,
    ) {
    }

    /// Whether the library has done an assignment to something else than a name itself.
    fn assign(
        _me: &mut Interpreter<'p, Self>,
        _target: &'p Expr,
        _value: &Val<'p, Self>,
        _scope: &Rc<Scope<'p, Self::Part>>,
    ) -> bool {
        false
    }

    // ---- where a transaction starts and ends

    /// A function with source is about to run, for somebody who calls it. It is `own` if it is
    /// reported on its own as well.
    fn enter(
        _me: &mut Interpreter<'p, Self>,
        _callee: Callee<'p>,
        _this: &Option<Val<'p, Self>>,
        _own: bool,
    ) {
    }

    /// It has ended. Before, the code had thrown an error under this condition.
    fn leave(_me: &mut Interpreter<'p, Self>, _callee: Callee<'p>, _thrown: &Guard) {}

    /// The code throws this error.
    fn throws(_me: &mut Interpreter<'p, Self>, _error: &'p Expr, _file: &'p File) {}

    /// Something to compare with in `caught`, before the code in a `try` runs.
    fn trying(_me: &Interpreter<'p, Self>) -> usize {
        0
    }

    /// The code goes on after an error in this `try`.
    fn caught(_me: &mut Interpreter<'p, Self>, _before: usize, _span: Span) {}

    /// The next loop goes over this, or runs as often as this says.
    fn round(_me: &mut Interpreter<'p, Self>, _text: &str) {}

    /// The code in a loop has been followed.
    fn round_ends(_me: &mut Interpreter<'p, Self>) {}

    /// A query is about to be sent. Gives it back unless the library keeps it.
    fn sends(
        _me: &mut Interpreter<'p, Self>,
        query: Box<dyn Statements>,
        _span: Span,
    ) -> Option<Box<dyn Statements>> {
        Some(query)
    }

    /// A call of a method that several types of the program could have.
    fn call_open(
        _me: &mut Interpreter<'p, Self>,
        _object: &Object<'p, Self::Part>,
        _name: &str,
        _args: &Args<'p, Self::Part>,
        _span: Span,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// Code without source gets a value that is only known by its text.
    fn passes(_me: &mut Interpreter<'p, Self>, _text: &str) {}

    /// Whether a function that calls itself is followed again right here.
    fn recurses(_me: &mut Interpreter<'p, Self>, _callee: Callee<'p>) -> bool {
        Self::RECURSES
    }

    /// Whether a function is not followed here, since that takes too long.
    fn skips(_me: &mut Interpreter<'p, Self>, _callee: Callee<'p>) -> bool {
        false
    }

    /// Whether the function that was too large is worth another try, now that the library
    /// knows what to leave out.
    fn tries_again(_me: &mut Interpreter<'p, Self>) -> bool {
        false
    }

    /// Steps to follow one function with all that it calls.
    fn steps(_me: &Interpreter<'p, Self>) -> usize {
        STEPS
    }

    /// Whether a function is followed after all others. How many steps the conditions of a
    /// function need depends on what was followed before it, since that puts the questions in
    /// an order. So what is less important must not come first.
    fn is_late(_me: &Interpreter<'p, Self>, _function: &Function) -> bool {
        false
    }

    /// Whether a function is only as good as its callers. It is reported on its own only if
    /// none of them could be followed as far as that, see `LEFTOVERS`.
    fn needs_caller(function: &Function) -> bool {
        function.is_private
    }

    /// Whether a function can send anything. It costs time to follow those that cannot.
    fn can_send(_me: &Interpreter<'p, Self>, _file: &File, _function: &Function) -> bool {
        true
    }

    /// What a variable outside of functions holds that starts with this value.
    fn variable(
        _me: &mut Interpreter<'p, Self>,
        _file: &'p File,
        _field: &'p Field,
        value: Val<'p, Self>,
        _text: &str,
    ) -> Val<'p, Self> {
        value
    }

    /// Whether the value of a variable outside of functions can send something.
    fn can_send_value(_me: &Interpreter<'p, Self>, _file: &File, _field: &Field) -> bool {
        false
    }

    /// Whether something calls the function, if callers can be in other files than its own.
    fn is_called(_me: &Interpreter<'p, Self>, _file: &File, _function: &Function) -> Option<bool> {
        None
    }

    /// A call without an object that does not simply read its arguments, such as one that
    /// takes the address of a variable.
    fn call_unread(
        _me: &mut Interpreter<'p, Self>,
        _name: &str,
        _args: &'p [Arg],
        _scope: &Rc<Scope<'p, Self::Part>>,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// A value as another type, which most often is the same value.
    fn cast(
        _me: &mut Interpreter<'p, Self>,
        value: Val<'p, Self>,
        _ty: &'p TypeRef,
        _file: &'p File,
    ) -> Val<'p, Self> {
        value
    }

    /// Whether a value has a type, if both are known.
    fn is_type(
        _me: &mut Interpreter<'p, Self>,
        _value: &Val<'p, Self>,
        _ty: &'p TypeRef,
        _file: &'p File,
    ) -> Option<Guard> {
        None
    }

    /// `new T(...)` where more than the last part of the name matters.
    fn instance(
        _me: &mut Interpreter<'p, Self>,
        _ty: &'p TypeRef,
        _args: &Args<'p, Self::Part>,
        _file: &'p File,
    ) -> Option<Val<'p, Self>> {
        None
    }

    /// A variable gets a value from an expression, and the value may want to know its name.
    /// Some languages copy what they assign.
    fn declare(
        _me: &mut Interpreter<'p, Self>,
        _name: &str,
        value: Val<'p, Self>,
        _from: Option<&Expr>,
        _span: Span,
    ) -> Val<'p, Self> {
        value
    }

    /// Whether an assignment changes nothing, since the value changes in place.
    fn is_same(_old: &Val<'p, Self>, _new: &Val<'p, Self>) -> bool {
        false
    }

    /// An operator, before anything else is tried.
    fn binary(
        _me: &mut Interpreter<'p, Self>,
        _op: BinaryOp,
        _left: &Val<'p, Self>,
        _right: &Val<'p, Self>,
    ) -> Option<Val<'p, Self>> {
        None
    }
}

/// How the text of something unknown starts.
const UNKNOWN: &str = "unknown (";

#[derive(Clone)]
pub enum Value<'p, P> {
    Null,
    Unit,
    Bool(Guard),
    Literal(Literal),
    /// Only known when the code runs.
    Symbol(Symbol),
    /// What only the library knows.
    Part(P),
    /// A constant of an enum.
    Constant(String, Option<Type<'p>>),
    Object(Object<'p, P>),
    /// A list with known elements, in `Interpreter::lists`.
    List(usize),
    /// The name of a type, for its static members.
    Type(String),
    Function(Closure<'p, P>),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Value<'p, P>)>),
    Unknown(Why),
}

/// Why a value is not known, and what the code has done with it since. The report only says
/// why. But `orders.isEmpty()` and `orders.get(0).isPaid()` are different questions, even if
/// nothing is known about `orders`.
#[derive(Clone, Debug, PartialEq)]
pub struct Why {
    why: String,
    since: String,
}

impl Why {
    /// Whether it can be null, for all that is known.
    fn can_be_null(&self) -> bool {
        // What `new` makes never is, nor what is computed or collected, nor what these give.
        const MADE: [&str; 3] = ["the result of new ", "operator ", "Collectors."];
        const NEVER: [&str; 9] = [
            "and", "or", "not", "stream", "toList", "collect", "toString", "trim", "split",
        ];
        if self.why.ends_with(" of null") {
            return false;
        }
        let last = match self.since.rsplit_once('(') {
            Some((before, _)) if self.since.ends_with(')') => before,
            None if self.since.is_empty() => &self.why,
            _ => return true,
        };
        let is_made = self.since.is_empty() && MADE.iter().any(|m| self.why.starts_with(m));
        let name = last.rsplit(['.', ' ']).next().unwrap_or(last);
        !is_made && !NEVER.contains(&name)
    }

    /// The same after a member, a call or an index.
    pub fn then(&self, what: &str) -> Why {
        Why {
            why: self.why.clone(),
            since: clip(format!("{}{what}", self.since)),
        }
    }
}

impl std::ops::Deref for Why {
    type Target = String;

    fn deref(&self) -> &String {
        &self.why
    }
}

impl From<String> for Why {
    fn from(why: String) -> Why {
        Why {
            why,
            since: String::new(),
        }
    }
}

impl From<&str> for Why {
    fn from(why: &str) -> Why {
        why.to_string().into()
    }
}

#[derive(Clone, Debug)]
pub struct Symbol {
    /// The code that computes it.
    pub text: String,
    pub nullable: bool,
    /// The value that is certainly not null if this one is true.
    pub about: Option<String>,
}

#[derive(Clone)]
pub struct Object<'p, P> {
    pub ty: Type<'p>,
    pub text: String,
    pub nullable: bool,
    pub fields: Rc<RefCell<HashMap<String, Value<'p, P>>>>,
}

impl<P: Clone> Object<'_, P> {
    /// Another one with the same fields.
    pub fn again(&self, text: &str) -> Self {
        Object {
            text: text.into(),
            fields: Rc::new(RefCell::new(self.fields.borrow().clone())),
            ..self.clone()
        }
    }
}

#[derive(Clone)]
pub enum Closure<'p, P> {
    Lambda(&'p Lambda, Rc<Scope<'p, P>>),
    /// `Order::getId` or `this::find`
    Method(Option<Box<Value<'p, P>>>, String),
    /// A function that is written elsewhere, by its name.
    Named(Callee<'p>),
}

/// What has ended early, and with which value.
pub struct Frame<'p, P> {
    returns: RefCell<Vec<(Guard, Value<'p, P>)>>,
    /// `Never` in the beginning.
    left: RefCell<Option<Guard>>,
    /// Nobody is in it any more. Functions that it has given away can still run.
    ended: Cell<bool>,
}

impl<P> Default for Frame<'_, P> {
    fn default() -> Self {
        Frame {
            returns: RefCell::default(),
            left: RefCell::default(),
            ended: Cell::new(false),
        }
    }
}

impl<P> Frame<'_, P> {
    fn left(&self) -> Guard {
        self.left.borrow().clone().unwrap_or(Guard::NEVER)
    }

    fn leave(&self, guard: Guard) {
        let left = self.left().or(guard);
        *self.left.borrow_mut() = Some(left);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Function,
    Lambda,
    Block,
    /// An unknown number of rounds.
    Loop,
    /// All rounds of a loop whose values are known, and one of them.
    Rounds,
    Round,
    Plain,
}

pub struct Scope<'p, P> {
    vars: RefCell<HashMap<String, Value<'p, P>>>,
    outer: Option<Rc<Scope<'p, P>>>,
    /// What `this` is from here on.
    this: Option<Value<'p, P>>,
    kind: Kind,
    frame: Rc<Frame<'p, P>>,
    label: Option<String>,
    file: &'p File,
    /// The type whose code this is.
    ty: Option<Type<'p>>,
    /// `Interpreter::muted` where the code stands.
    muted: usize,
}

impl<'p, P> Scope<'p, P> {
    /// Where the code stands.
    pub fn file(&self) -> &'p File {
        self.file
    }

    pub fn set(&self, name: &str, value: Value<'p, P>) {
        self.vars.borrow_mut().insert(name.into(), value);
    }

    pub fn get(&self, name: &str) -> Option<Value<'p, P>>
    where
        P: Clone,
    {
        self.vars.borrow().get(name).cloned()
    }

    fn chain(self: &Rc<Self>) -> impl Iterator<Item = Rc<Scope<'p, P>>> {
        std::iter::successors(Some(self.clone()), |s| s.outer.clone())
    }
}

/// A loop around the code that is followed.
struct Loop {
    /// How many lists there were before it.
    lists: usize,
    path: Guard,
    line: u32,
    /// Which loop of this line it is, since a function can run more than once.
    number: usize,
}

impl Loop {
    /// That it has a round, which nobody knows.
    fn runs(&self) -> Guard {
        let name = at_line("the loop at", self.line, self.number);
        let runs = Test::Holds(format!("{name} runs"));
        Guard::atom(name, runs)
    }
}

/// A function in which it is a question whether something unknown is null.
struct Asked<'p> {
    callee: Callee<'p>,
    owner: Option<Type<'p>>,
    /// Which of those that are followed last it is.
    late: Option<usize>,
    /// Where that is what it sends, and what is said about it.
    sent: Range<usize>,
    said: Range<usize>,
}

/// Whether a statement is another one if something unknown is null.
fn is_about_nulls(one: &Sent) -> bool {
    let is_one = |atom: &Atom| atom.test == Test::Null && atom.subject.starts_with(UNKNOWN);
    crate::report::shape(one).iter().any(is_one)
}

/// The arguments of a call by the parameters, and its object.
type Given<'p, P> = (HashMap<String, Value<'p, P>>, Option<Value<'p, P>>);

/// A variable, with the scope that has it.
pub type Variable<'p, P> = (Rc<Scope<'p, P>>, Value<'p, P>);

/// A field of this name says that the code has made the object, and that nobody else had it. Go
/// has a mark of its own for that, which is another one.
pub const MADE: &str = "(made here)";
/// The condition under which the code has made an object.
const MADE_IF: &str = "(made if)";
const DEPTH: usize = 40;
pub const STEPS: usize = 20_000;
/// How many times these steps functions may take together that code without source gets.
const GIVEN: usize = 50;
/// More different ones at one place are no help to anybody.
const WAYS: usize = 1000;
/// A value with more alternatives than this is not known. Ordinary code stays far below it,
/// and where values are put together from others of this kind, there are soon millions.
pub const CASES: usize = 1000;
pub const TOO_MANY: &str = "too many cases to follow";
/// For a function in a file that has nothing to do with queries.
const ASIDE: usize = 300;
/// Steps to work out the conditions of one function.
const TANGLE: usize = 200_000;
/// Longer texts are cut, since each may contain the ones before it twice.
const TEXT: usize = 200;

pub struct Interpreter<'p, L: Library<'p>> {
    pub library: L,
    pub program: &'p Program,
    pub names: Names<'p>,
    pub lists: Vec<Vec<(Guard, Val<'p, L>)>>,
    pub sent: Vec<Sent>,
    /// What has to hold for the current statement to run.
    pub path: Guard,
    /// Lists older than these change in a loop with an unknown number of rounds.
    loops: Vec<Loop>,
    /// The line of the loop that starts next.
    next_loop: Option<u32>,
    /// What holds because the code would fail otherwise.
    pub given: Guard,
    /// Files that can make a part of a query, by their address.
    relevant: HashSet<*const File>,
    function: String,
    /// The functions that are followed right now, one in the other.
    running: Vec<&'p Function>,
    /// Fields whose first value is worked out right now.
    pub fields: Vec<&'p Field>,
    /// Private functions that were followed to their end from somewhere, by their address.
    reached: HashSet<*const Function>,
    /// The statement that is followed right now.
    line: Span,
    depth: usize,
    /// The functions without a name that were seen, by the line where they start.
    lambdas: RefCell<HashMap<Span, Vec<(&'p Lambda, String)>>>,
    /// The names in each of them.
    used: RefCell<HashMap<*const Lambda, Vec<&'p str>>>,
    /// The call that is followed right now.
    pub at: Span,
    steps: usize,
    /// The most steps for the function that is followed, and for its conditions.
    most: (usize, usize),
    /// Whether something unknown can be null, and whether anything has asked for that in the
    /// present function.
    asks_null: bool,
    /// The expression that is a statement by itself, or the last one of a function.
    statement: Option<&'p Expr>,
    /// Whether the call that is being followed is that one.
    is_unused: bool,
    has_asked: Cell<bool>,
    asked: Vec<Asked<'p>>,
    /// Whether a part of the function was too much.
    pub is_partly: bool,
    /// Steps for all functions so far.
    total: usize,
    /// Steps that conditions had taken before this interpreter started.
    before: usize,
    /// `steps` must not go beyond this.
    limit: usize,
    pub muted: usize,
    /// How many things there are for each name that comes from a line or a variable.
    names_at: HashMap<String, usize>,
    /// How many functions that are values were called until now.
    pub applied: usize,
    /// These functions, if that is of interest.
    ran: Vec<*const Lambda>,
    /// How many handlers are around that go on after an error.
    catching: usize,
    /// The fields that each file changes, by its address.
    changed: HashMap<*const File, HashMap<&'p str, Change<'p>>>,
    /// The names of what one file changes in another one, if that is of interest.
    set_elsewhere: std::cell::OnceCell<HashSet<&'p str>>,
    /// The property that is followed as a function of its own.
    own_field: Option<&'p Field>,
    /// Failures after which nothing goes on, since the handler throws again.
    rethrown: Vec<Atom>,
    /// When the function that is followed has ended with an error, if loops are `CAREFUL`.
    pub thrown: Guard,
    /// How much the function that is followed has sent at each place, and which numbers that
    /// has in `sent` by the condition.
    places: HashMap<Span, (usize, HashMap<Guard, Vec<usize>>)>,
    /// How many functions around this one were given to code without source.
    given_away: usize,
    /// Steps that all of these have taken together since the start, and those for
    /// conditions.
    given_steps: (usize, usize),
}

pub fn interpret<'p, L: Library<'p>>(program: &'p Program, library: L) -> Vec<Sent> {
    let files: Vec<&'p File> = program.files.iter().filter(|f| L::reads(f)).collect();
    let mut interpreter = Interpreter {
        library,
        program,
        names: Names::of(&files),
        lists: vec![],
        applied: 0,
        ran: vec![],
        names_at: HashMap::new(),
        sent: vec![],
        path: Guard::ALWAYS,
        loops: vec![],
        next_loop: None,
        given: Guard::ALWAYS,
        relevant: HashSet::new(),
        function: String::new(),
        running: vec![],
        fields: vec![],
        reached: HashSet::new(),
        line: Span::NOWHERE,
        depth: 0,
        lambdas: RefCell::default(),
        used: RefCell::default(),
        at: Span::NOWHERE,
        steps: 0,
        limit: STEPS,
        most: (STEPS, L::TANGLE),
        asks_null: false,
        statement: None,
        is_unused: false,
        has_asked: Cell::new(false),
        asked: vec![],
        is_partly: false,
        total: 0,
        before: taken(),
        muted: 0,
        catching: 0,
        thrown: Guard::NEVER,
        changed: HashMap::new(),
        set_elsewhere: std::cell::OnceCell::new(),
        own_field: None,
        rethrown: vec![],
        places: HashMap::new(),
        given_away: 0,
        given_steps: (0, 0),
    };
    let types = interpreter.names.types.clone();
    let direct = |f: &&'p File| L::relevant(&interpreter, f);
    let direct = files.iter().copied().filter(direct);
    let mut relevant: HashSet<*const File> = direct.map(|f| f as *const File).collect();
    for ty in &types {
        // What they inherit may be a query.
        let mut lineage = interpreter.names.lineage(*ty).into_iter();
        if lineage.any(|t| relevant.contains(&(t.file as *const File))) {
            relevant.insert(ty.file);
        }
    }
    interpreter.relevant = relevant;
    let mut types = types.into_iter().peekable();
    let mut skipped = vec![];
    // With the place in the report that is theirs.
    let mut late = vec![];
    for file in files {
        let mut owners = vec![None];
        // They are in the order of the files.
        while let Some(ty) = types.next_if(|t| std::ptr::eq(t.file, file)) {
            owners.push(Some(ty));
        }
        if !interpreter.relevant.contains(&(file as *const File)) {
            continue;
        }
        let mut called = None;
        for owner in owners.iter().flatten() {
            for field in &owner.decl.fields {
                if L::can_send_value(&interpreter, file, field) {
                    interpreter.entry_value(field, file, Some(*owner));
                }
            }
        }
        for owner in owners {
            let functions = owner.map_or(&file.functions, |ty| &ty.decl.functions);
            let is_template = owner.is_some_and(|ty| L::is_template(&interpreter, ty));
            for function in functions.iter().filter(|_| !is_template) {
                if !L::can_send(&interpreter, file, function) {
                    continue;
                }
                if L::needs_caller(function) {
                    let known = L::is_called(&interpreter, file, function);
                    let is_called = known.unwrap_or_else(|| {
                        let called = called.get_or_insert_with(|| called_names(file));
                        called.contains(function.name.as_str())
                    });
                    if is_called {
                        let owner = owner.map(|ty| ty.id);
                        skipped.push(Callee {
                            function,
                            file,
                            owner,
                        });
                        continue;
                    }
                }
                let callee = Callee {
                    function,
                    file,
                    owner: owner.map(|ty| ty.id),
                };
                if L::is_late(&interpreter, function) {
                    late.push((interpreter.sent.len(), callee));
                    continue;
                }
                interpreter.entry(callee, owner);
            }
            for ty in owner.iter().filter(|_| L::CONSTRUCTORS) {
                for function in &ty.decl.constructors {
                    if !L::can_send(&interpreter, file, function) {
                        continue;
                    }
                    let callee = Callee {
                        function,
                        file,
                        owner: Some(ty.id),
                    };
                    interpreter.entry(callee, owner);
                }
            }
            for ty in owner.iter().filter(|ty| {
                let mut above = ty.decl.super_args.iter();
                let made = ty.decl.constructors.iter().flat_map(|c| &c.params);
                let mut given = made.filter_map(|p| p.default.as_ref());
                let has_code = above.any(|a| is_code(&a.value)) || given.any(is_code);
                L::INIT && (has_code || !ty.decl.init.is_empty())
            }) {
                interpreter.entry_init(*ty);
            }
            if let Some(ty) = owner {
                for callee in L::inherited(&interpreter, ty) {
                    interpreter.entry(callee, owner);
                }
            }
        }
        for field in &file.fields {
            if L::can_send_value(&interpreter, file, field) {
                interpreter.entry_value(field, file, None);
            }
        }
    }
    let mut own = vec![];
    for (place, callee) in late {
        let before = interpreter.sent.len();
        let owner = callee.owner.map(|id| interpreter.names.types[id]);
        let asked = interpreter.asked.len();
        interpreter.entry(callee, owner);
        for one in &mut interpreter.asked[asked..] {
            one.late = Some(own.len());
            one.sent = one.sent.start - before..one.sent.end - before;
        }
        own.push((place, interpreter.sent.split_off(before)));
    }
    interpreter.ask_for_nulls(&mut own);
    let mut early = std::mem::take(&mut interpreter.sent).into_iter();
    let mut done = 0;
    for (place, own) in own {
        interpreter.sent.extend(early.by_ref().take(place - done));
        interpreter.sent.extend(own);
        done = place;
    }
    interpreter.sent.extend(early);
    for callee in skipped {
        let reached = |me: &Interpreter<'p, L>| {
            let function: *const Function = callee.function;
            me.reached.contains(&function)
        };
        if L::LEFTOVERS && !reached(&interpreter) {
            let owner = callee.owner.map(|id| interpreter.names.types[id]);
            interpreter.entry(callee, owner);
        }
    }
    allow(usize::MAX);
    interpreter.sent
}

/// What a file calls, and what it hands on as a value.
fn called_names(file: &File) -> HashSet<&str> {
    let mut names = HashSet::new();
    file.each(&mut |node| {
        if let Node::Expr(e) = node
            && let ExprKind::Call { name, .. } | ExprKind::MethodRef { name, .. } = &e.kind
        {
            names.insert(name.as_str());
        }
    });
    names
}

/// Where a round keeps what a variable was before it. No variable has a name like this.
fn first_of(name: &str) -> String {
    format!("{name} before the round")
}

/// How many things of one line have names of their own. Each name is a question more in the
/// conditions after it. With no limit, functions of 60 places in Go were too hard to follow that
/// were understood before, and this limit finds as much as that.
const NAMES: usize = 3;

/// `the result of line 7`, or `result 2 of line 7` for the second one.
pub fn at_line(what: &str, line: u32, number: usize) -> String {
    match what.rsplit_once(' ') {
        Some((name, word)) if number > 1 => {
            let name = name.trim_start_matches("the ").trim_start_matches("a ");
            format!("{name} {number} {word} line {line}")
        }
        _ => format!("{what} line {line}"),
    }
}

/// The start of a long text, and a number that tells it from others.
pub fn clip(text: String) -> String {
    if text.len() <= TEXT {
        return text;
    }
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let start: String = text.chars().take(TEXT / 2).collect();
    format!("{start}...#{:x}", hasher.finish() as u32)
}

pub fn symbol<'p, P>(text: impl Into<String>) -> Value<'p, P> {
    Value::Symbol(Symbol {
        text: clip(text.into()),
        nullable: true,
        about: None,
    })
}

pub fn unknown<'p, P>(why: impl Into<String>) -> Value<'p, P> {
    Value::Unknown(why.into().into())
}

impl<'p, L: Library<'p>> Interpreter<'p, L> {
    /// `owner` is the type that has the function, or inherits it.
    fn entry(&mut self, callee: Callee<'p>, owner: Option<Type<'p>>) {
        let function = callee.function;
        let Some(body) = &function.body else {
            return;
        };
        if L::SCRIPT && function.name == "(module)" {
            // One after the other, since a file can declare all pages of an application.
            for stmt in body {
                self.start(function.name.clone());
                let sent = self.sent.len();
                allow(self.most.1);
                let scope = self.top_scope(callee.file, None, None);
                self.stmts(std::slice::from_ref(stmt), &scope);
                self.end(sent, stmt.span);
            }
            return;
        }
        L::begin(self, callee, owner);
        let (sent, said) = (self.sent.len(), L::said(self));
        let mut is_done = self.follow(callee, owner);
        while !is_done && L::tries_again(self) {
            is_done = self.follow(callee, owner);
        }
        if is_done {
            if L::ASKS_NULL && self.has_asked.get() {
                self.asked.push(Asked {
                    callee,
                    owner,
                    late: None,
                    sent: sent..self.sent.len(),
                    said: said..L::said(self),
                });
            }
            return;
        }
        // Less of it may be possible.
        while let Some(holes) = L::simplify(self, callee) {
            self.sent.truncate(sent);
            for hole in holes {
                self.send(hole, callee.function.span);
            }
            if self.follow(callee, owner) {
                return;
            }
        }
    }

    /// Something unknown can be null, which was left out until here. Functions in which that
    /// is a question are followed again with it. What was found before stays if that is too
    /// much, or if something is missing then. This comes last, since the first question that
    /// is asked makes all others harder or easier.
    fn ask_for_nulls(&mut self, late: &mut [(usize, Vec<Sent>)]) {
        // From the end, so that the places of the others stay as they are.
        for asked in std::mem::take(&mut self.asked).into_iter().rev() {
            L::begin(self, asked.callee, asked.owner);
            let (end, said) = (self.sent.len(), L::said(self));
            self.asks_null = true;
            let is_done = self.follow(asked.callee, asked.owner) && !self.is_partly;
            self.asks_null = false;
            let new = self.sent.split_off(end);
            let all = match asked.late {
                Some(at) => &mut late[at].1,
                None => &mut self.sent,
            };
            let old = &all[asked.sent.clone()];
            let has = |all: &[Sent], one: &Sent| {
                let place = (one.span, &one.function);
                all.iter()
                    .any(|other| (other.span, &other.function) == place)
            };
            // A question that only stands in front of the same statements helps nobody.
            let is_other = |one: &Sent| !has(old, one) || is_about_nulls(one);
            let is_more = is_done
                && old.iter().all(|one| has(&new, one))
                && (new.len() > old.len() || new.iter().any(is_other));
            let count = new.len();
            if is_more {
                all.splice(asked.sent.clone(), new);
            }
            if is_more && asked.late.is_none() {
                for (place, _) in late.iter_mut().filter(|(at, _)| *at >= asked.sent.end) {
                    *place = *place + count - asked.sent.len();
                }
            }
            L::choose(self, asked.said, said, is_done);
        }
    }

    /// Whether the function could be followed to its end.
    fn follow(&mut self, callee: Callee<'p>, owner: Option<Type<'p>>) -> bool {
        let function = callee.function;
        let around = owner.map(|ty| &*ty.decl.name);
        // A method in Go stands outside of its type.
        let receiver = function.receiver.as_ref().filter(|_| L::EXPLICIT);
        self.start(match around.or(receiver.map(|ty| last(&ty.name))) {
            Some(around) => format!("{around}.{}", function.name),
            None => function.name.clone(),
        });
        let this = owner.map(|ty| {
            let this = L::this(self, function, ty);
            this.unwrap_or_else(|| self.object(ty, "this".into(), false))
        });
        let args = function.params.iter().map(|p| {
            if let Some(value) = L::parameter(self, callee.file, p) {
                return (p.name.clone(), value);
            }
            let ty = match (&p.ty, p.vararg) {
                (Some(ty), true) => Some(TypeRef {
                    name: "Array".into(),
                    args: vec![ty.clone()],
                    nullable: false,
                }),
                (ty, _) => ty.clone(),
            };
            let value = self.typed(callee.file, ty.as_ref(), &p.name);
            (p.name.clone(), value)
        });
        let vars: HashMap<_, _> = args.collect();
        let receiver = function.receiver.as_ref();
        let this = match receiver {
            Some(ty) => Some(self.typed(callee.file, Some(ty), "this")),
            None => this,
        };
        let sent = self.sent.len();
        self.has_asked.set(false);
        self.is_partly = false;
        allow(match self.most.0 == L::steps(self) {
            true => L::budget(self),
            false => self.most.1,
        });
        let value = self.run(callee, owner, this.clone(), vars);
        if L::INIT {
            let scope = self.top_scope(callee.file, owner, this);
            self.run_defaults(function, &scope);
        }
        L::finish(self, Some(callee), value);
        self.end(sent, function.span)
    }

    /// A variable outside of functions, whose value can have functions in it.
    fn entry_value(&mut self, field: &'p Field, file: &'p File, owner: Option<Type<'p>>) {
        // What is taken apart has no name of its own.
        self.start(match owner {
            Some(ty) => format!("{}.{}", ty.decl.name, field.name),
            None if field.name.starts_with('(') => "(module)".into(),
            None => field.name.clone(),
        });
        let sent = self.sent.len();
        allow(self.most.1);
        let value = match &field.init {
            // As a value for others it is muted, and here it is not.
            Some(init) if L::SCRIPT => {
                let this = owner.map(|ty| self.object(ty, "this".into(), false));
                let scope = self.top_scope(file, owner, this);
                self.eval(init, &scope)
            }
            _ => {
                self.own_field = Some(field);
                let value = self.field_value(field, file, owner, &field.name);
                self.own_field = None;
                value
            }
        };
        L::finish(self, None, value);
        self.end(sent, field.span);
    }

    /// `fun send(block: () -> Unit = { ... })`: the code that runs if nobody gives another one.
    fn run_defaults(&mut self, function: &'p Function, scope: &Rc<Scope<'p, L::Part>>) {
        for param in &function.params {
            if let Some(default) = param.default.as_ref().filter(|e| is_code(e)) {
                let code = self.eval(default, scope);
                self.opaque(&param.name, None, vec![(None, code)], default.span);
            }
        }
    }

    /// The code that runs when an object is made.
    fn entry_init(&mut self, ty: Type<'p>) {
        self.start(format!("{}.init", ty.decl.name));
        let sent = self.sent.len();
        allow(self.most.1);
        let this = L::is_plain(self, ty).then(|| self.object(ty, "this".into(), false));
        let Some(this) = this else {
            allow(usize::MAX);
            return;
        };
        let scope = self.top_scope(ty.file, Some(ty), Some(this));
        self.stmts(&ty.decl.init, &scope);
        // `class OrderSpec : StringSpec({ ... })`
        for arg in ty.decl.super_args.iter().filter(|a| is_code(&a.value)) {
            let function = self.eval(&arg.value, &scope);
            let base = ty.decl.supers.first().map_or("super", |s| last(&s.name));
            self.opaque(base, None, vec![(None, function)], arg.value.span);
        }
        for constructor in &ty.decl.constructors {
            self.run_defaults(constructor, &scope);
        }
        L::finish(self, None, Value::Unit);
        self.end(sent, ty.decl.span);
    }

    /// Forgets the function before.
    fn start(&mut self, function: String) {
        self.library.reset();
        self.ran.clear();
        self.names_at.clear();
        self.lists.clear();
        self.loops.clear();
        self.path = Guard::ALWAYS;
        self.given = Guard::ALWAYS;
        self.thrown = Guard::NEVER;
        self.catching = 0;
        self.rethrown.clear();
        self.places.clear();
        self.given_steps = (0, 0);
        self.steps = 0;
        let spent = self.total + (taken() - self.before) / 5;
        let part = if spent > L::PLENTY { 4 } else { 1 };
        self.most = (L::steps(self) / part, L::TANGLE / part);
        self.limit = self.most.0;
        self.function = function;
    }

    /// Says why, if a function was not followed to its end.
    fn end(&mut self, sent: usize, span: Span) -> bool {
        // Whatever is sent after such a `try` is only reached if it did not fail.
        for atom in &self.rethrown {
            for one in &mut self.sent[sent..] {
                let guard = one.guard.answered(atom, false);
                if guard != Guard::NEVER {
                    one.guard = guard;
                }
            }
        }
        let tangled = exhausted();
        if tangled && !L::LEFTOVERS {
            self.sent.truncate(sent);
        }
        allow(usize::MAX);
        let gave_up = self.steps > self.most.0 || tangled;
        if gave_up {
            let why = match tangled {
                true => "too many conditions to follow",
                false => "too much code to follow",
            };
            self.given = Guard::ALWAYS;
            self.path = Guard::ALWAYS;
            let hole = self.library.too_large(why, span);
            self.send(hole, span);
        }
        !gave_up
    }

    /// Whether the function that is followed on its own has come to an end before its time.
    pub fn is_cut(&self) -> bool {
        self.is_long() || exhausted()
    }

    /// Whether that was since there is too much code.
    pub fn is_long(&self) -> bool {
        self.steps > self.most.0
    }

    pub fn is_relevant(&self, file: &'p File) -> bool {
        self.relevant.contains(&(file as *const File))
    }

    /// Where something is, or at least the statement that leads there.
    pub fn place(&self, span: Span) -> Span {
        match span == Span::NOWHERE {
            true => self.line,
            false => span,
        }
    }

    /// Follows a function that code without source gets, with steps of its own. What is
    /// in it does not have to share them with all others that are given away.
    pub fn afresh(
        &mut self,
        span: Span,
        work: impl FnOnce(&mut Self) -> Value<'p, L::Part>,
    ) -> Value<'p, L::Part> {
        // A test file can be one function with hundreds of others inside of it.
        let (taken, conditions) = self.given_steps;
        let is_much = taken > GIVEN * self.most.0 || conditions > GIVEN * self.most.1;
        if self.given_away >= 2 || self.muted > 0 || is_much {
            return work(self);
        }
        self.given_away += 1;
        let (steps, limit) = (self.steps, self.limit);
        (self.steps, self.limit) = (0, self.most.0);
        if self.given_away > 0 {
            self.given_steps.1 += self.most.1.saturating_sub(left());
        }
        allow(self.most.1);
        let mut value = work(self);
        self.given_steps.1 += self.most.1.saturating_sub(left());
        let tangled = exhausted();
        allow(self.most.1);
        if self.steps > self.most.0 || tangled {
            let why = match tangled {
                true => "too many conditions to follow",
                false => "too much code to follow",
            };
            let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
            self.is_partly = true;
            self.send_unknown(why, span);
            self.path = path;
            value = unknown(why);
        }
        self.given_steps.0 += self.steps;
        (self.steps, self.limit) = (steps, limit);
        self.given_away -= 1;
        value
    }

    /// Does something as if no function was being followed.
    pub fn on_its_own<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
        let loops = std::mem::take(&mut self.loops);
        let (steps, limit, depth) = (self.steps, self.limit, self.depth);
        (self.steps, self.limit, self.depth) = (0, self.most.0, 0);
        self.muted += 1;
        let value = work(self);
        self.muted -= 1;
        (self.steps, self.limit, self.depth) = (steps, limit, depth);
        (self.path, self.loops) = (path, loops);
        value
    }

    /// The value of code that stands outside of functions.
    pub fn eval_outside(&mut self, value: &'p Expr, file: &'p File) -> Value<'p, L::Part> {
        let scope = self.top_scope(file, None, None);
        self.eval(value, &scope)
    }

    fn top_scope(
        &self,
        file: &'p File,
        ty: Option<Type<'p>>,
        this: Option<Value<'p, L::Part>>,
    ) -> Rc<Scope<'p, L::Part>> {
        Rc::new(Scope {
            vars: RefCell::default(),
            outer: None,
            this,
            kind: Kind::Function,
            frame: Rc::default(),
            label: None,
            file,
            ty,
            muted: self.muted,
        })
    }

    /// Runs the code of `set(value) { ... }` for an object.
    pub fn run_setter(
        &mut self,
        setter: &'p [Stmt],
        ty: Type<'p>,
        this: Value<'p, L::Part>,
        value: Value<'p, L::Part>,
    ) {
        if self.depth >= DEPTH {
            return;
        }
        self.run_setter_in(setter, ty.file, Some(ty), this, value);
    }

    /// The same for `var Order.label: String`, which can stand outside of all classes.
    pub fn run_setter_in(
        &mut self,
        setter: &'p [Stmt],
        file: &'p File,
        ty: Option<Type<'p>>,
        this: Value<'p, L::Part>,
        value: Value<'p, L::Part>,
    ) {
        let scope = self.top_scope(file, ty, Some(this));
        scope.vars.borrow_mut().insert("value".into(), value);
        self.depth += 1;
        self.stmts(setter, &scope);
        self.depth -= 1;
    }

    /// What is there if nothing was given.
    fn nothing() -> Value<'p, L::Part> {
        match L::SCRIPT {
            true => Value::Unit,
            false => Value::Null,
        }
    }

    /// Something unknown sends a query.
    pub fn send_unknown(&mut self, why: &str, span: Span) {
        let hole = self.library.hole(why, span);
        self.send(hole, span);
    }

    pub fn object(&self, ty: Type<'p>, text: String, nullable: bool) -> Value<'p, L::Part> {
        Value::Object(Object {
            ty,
            text,
            nullable,
            fields: Rc::default(),
        })
    }

    /// A value of which only the type is known.
    pub fn typed(&self, file: &File, ty: Option<&TypeRef>, text: &str) -> Value<'p, L::Part> {
        let Some(ty) = ty else {
            return symbol(text);
        };
        if let Some(value) = L::typed(self, file, ty, text) {
            return value;
        }
        let nullable = L::nullable(file, ty);
        if let Some(ty) = self.names.type_within(file, &ty.name)
            && !matches!(ty.decl.kind, TypeKind::Object)
        {
            let ty = self.names.implementation(ty).unwrap_or(ty);
            return self.object(ty, text.into(), nullable);
        }
        Value::Symbol(Symbol {
            text: text.into(),
            nullable,
            about: None,
        })
    }

    // ---- functions

    fn run(
        &mut self,
        callee: Callee<'p>,
        ty: Option<Type<'p>>,
        this: Option<Value<'p, L::Part>>,
        vars: HashMap<String, Value<'p, L::Part>>,
    ) -> Value<'p, L::Part> {
        let Some(body) = &callee.function.body else {
            return unknown(format!("{} has no body", callee.function.name));
        };
        // With another function to call, it does something else the second time.
        let is_other = L::SCRIPT && vars.values().any(|v| matches!(v, Value::Function(_)));
        let running = self.running.iter();
        let times = running
            .filter(|f| std::ptr::eq(**f, callee.function))
            .count();
        let is_again = times > if is_other { 2 } else { 0 };
        if is_again && !L::recurses(self, callee) || L::skips(self, callee) {
            return symbol(format!("{}(...)", callee.function.name));
        }
        if self.depth >= DEPTH {
            return unknown(format!("{} calls itself", callee.function.name));
        }
        // Names inside mean what they mean where the function is written.
        let ty = callee.owner.map(|id| self.names.types[id]).or(ty);
        let scope = Rc::new(Scope {
            vars: RefCell::new(vars),
            outer: None,
            this,
            kind: Kind::Function,
            frame: Rc::default(),
            label: None,
            file: callee.file,
            ty,
            muted: self.muted,
        });
        self.depth += 1;
        self.running.push(callee.function);
        self.stmts(body, &scope);
        scope.frame.ended.set(true);
        self.running.pop();
        if L::LEFTOVERS
            && L::needs_caller(callee.function)
            && self.muted == 0
            && self.steps <= self.limit
            && !exhausted()
            && self.path.possible()
        {
            self.reached.insert(callee.function);
        }
        self.depth -= 1;
        returned(&scope.frame)
    }

    /// The arguments of a function in a script by its parameters. What is not given is
    /// `undefined`, and `(...rest) => ...` has all that is left.
    fn script_args(
        &mut self,
        params: &[String],
        mut args: Vec<Value<'p, L::Part>>,
    ) -> Vec<Value<'p, L::Part>> {
        let open = args.iter().position(|v| L::is_open(v));
        let count = params.len();
        if let Some(rest) = params.last()
            && rest.starts_with("...")
        {
            let rest = args.split_off(args.len().min(count - 1));
            args.resize(count - 1, Value::Unit);
            args.push(self.list(rest));
        }
        args.resize(count.max(args.len()), Value::Unit);
        for i in open.unwrap_or(count)..count {
            if !params[i].starts_with("...") {
                args[i] = symbol(params[i].clone());
            }
        }
        args
    }

    /// Calls a function whose source is there.
    pub fn call(
        &mut self,
        callee: Callee<'p>,
        this: Option<Value<'p, L::Part>>,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
    ) -> Value<'p, L::Part> {
        let vars = self.bind(&callee.function.params, args, callee, &this);
        // What a public function sends on its own is reported as its own query.
        let own = !L::needs_caller(callee.function)
            && !vars.values().any(|v| L::is_specific(self, v))
            && !matches!(this, Some(ref v) if L::is_specific(self, v));
        // It can also get a function with queries in it, such as `(limit) => db.select()...`.
        let matters =
            |v: &Value<'p, L::Part>| self.is_part(v) || L::SCRIPT && L::is_specific(self, v);
        let aside = L::is_aside(self, callee.file, own) && !vars.values().any(matters);
        // For its text, which takes long to make and is mostly not needed.
        let given = (vars.clone(), this.clone());
        let limit = self.limit;
        if aside {
            self.limit = limit.min(self.steps + ASIDE);
        }
        let beside = own && L::BESIDE < usize::MAX;
        let (budget, before) = (L::BESIDE.min(left()), left());
        if beside {
            self.limit = self.limit.min(self.steps + L::BESIDE);
            allow(budget);
        }
        self.muted += own as usize;
        let thrown = self.thrown.clone();
        L::enter(self, callee, &this, own);
        let ran = self.ran.len();
        let value = self.run(callee, None, this, vars);
        L::leave(self, callee, &thrown);
        if L::RUNS_LEFT && self.steps <= self.limit {
            let mut left: Vec<_> = given
                .0
                .iter()
                .filter(|(_, v)| !self.has_run(v, ran))
                .collect();
            // The order of a map is another one each time.
            left.sort_by_key(|(name, _)| *name);
            let left: Vec<_> = left.into_iter().map(|(_, v)| (None, v.clone())).collect();
            if !left.is_empty() {
                self.enter_loop();
                self.opaque(&callee.function.name, None, left, Span::NOWHERE);
                self.leave_loop();
            }
        }
        if self.catching == 0 && L::fails(self) && self.thrown != thrown {
            let given = self.given.clone().and(self.thrown.clone().negate());
            // If nothing goes on, something was not understood on the way.
            if given.clone().and(self.path.clone()).possible() {
                self.given = given;
            }
        }
        self.muted -= own as usize;
        let mut gave_up = (aside || beside) && self.steps > self.limit;
        gave_up |= beside && exhausted();
        let text = match gave_up {
            true => self.call_text(callee, &given),
            false => String::new(),
        };
        if beside {
            allow(before - (budget - left()));
        }
        // The order of a map is another one each time, and where a function is given up
        // depends on what was worked out before.
        let mut changed: Vec<(&String, &Value<'p, L::Part>)> = vec![];
        if gave_up {
            changed.extend(&given.0);
            changed.sort_by_key(|(name, _)| *name);
        }
        let changed = changed.into_iter().map(|(_, value)| value);
        let changed: Vec<_> = changed.chain(given.1.iter().filter(|_| gave_up)).collect();
        if beside {
            self.forget(changed.iter().map(|value| (*value).clone()).collect());
        }
        if gave_up {
            for value in changed {
                if let Value::Object(object) = self.settle(value.clone()) {
                    if L::FIELDS {
                        object.fields.borrow_mut().remove(MADE);
                    }
                    L::leaves(self, &object);
                }
            }
        }
        self.limit = limit;
        if gave_up {
            L::gave_up(self, callee);
            return symbol(text);
        }
        let text = |me: &Self| me.call_text(callee, &given);
        L::result(self, callee, value, text)
    }

    /// `(1, name)`
    pub fn arguments(&self, args: &Args<'p, L::Part>) -> String {
        let args: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        format!("({})", args.join(", "))
    }

    /// What comes out if a method of an unknown value is called.
    pub fn unknown_after(
        &self,
        why: &Why,
        name: &str,
        args: &Args<'p, L::Part>,
    ) -> Value<'p, L::Part> {
        Value::Unknown(why.then(&format!(".{name}{}", self.arguments(args))))
    }

    /// A call with its arguments and its object.
    fn call_text(&self, callee: Callee<'p>, (vars, this): &Given<'p, L::Part>) -> String {
        // The order of a map is another one each time.
        let mut names: Vec<&String> = vars.keys().collect();
        let place = |name: &String| callee.function.params.iter().position(|p| p.name == *name);
        names.sort_by_key(|name| (place(name).unwrap_or(usize::MAX), *name));
        let texts: Vec<_> = names.iter().map(|n| self.text(&vars[*n])).collect();
        let object = this.as_ref().map(|this| self.text(this));
        let object = object.map_or(String::new(), |o| format!("{o}."));
        format!("{object}{}({})", callee.function.name, texts.join(", "))
    }

    /// Code that was followed only in part may have changed these.
    fn forget(&mut self, values: Vec<Value<'p, L::Part>>) {
        for value in values {
            match value {
                Value::Object(object) => object.fields.borrow_mut().clear(),
                Value::List(id) => {
                    let new = unknown("a list that a function changes");
                    self.lists[id].push((self.path.clone(), new));
                }
                _ => {}
            }
        }
    }

    fn bind(
        &mut self,
        params: &'p [Param],
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
        callee: Callee<'p>,
        this: &Option<Value<'p, L::Part>>,
    ) -> HashMap<String, Value<'p, L::Part>> {
        let args = L::arguments(self, callee, args);
        let mut vars = HashMap::new();
        let mut positional = vec![];
        for (name, value) in args {
            match name {
                Some(name) => {
                    vars.insert(name, value);
                }
                None => positional.push(value),
            }
        }
        let open = positional.iter().position(|v| L::is_open(v));
        let mut positional = positional.into_iter().peekable();
        for (i, param) in params.iter().enumerate() {
            if vars.contains_key(&param.name) {
                continue;
            }
            let rest = params.len() - i - 1;
            let value = if open.is_some_and(|open| i >= open) && !param.vararg {
                self.typed(callee.file, param.ty.as_ref(), &param.name)
            } else if param.vararg {
                let count = positional.len().saturating_sub(rest);
                let values: Vec<_> = positional.by_ref().take(count).collect();
                match &values[..] {
                    // An array can stand for all of them.
                    [one @ (Value::List(_) | Value::Unknown(_))] if !L::SCRIPT => one.clone(),
                    _ => self.list(values),
                }
            } else if let Some(value) = positional
                .next()
                .filter(|v| !(L::SCRIPT && param.default.is_some() && matches!(v, Value::Unit)))
            {
                value
            } else if let Some(default) = &param.default {
                let scope = Rc::new(Scope {
                    vars: RefCell::new(vars.clone()),
                    outer: None,
                    this: this.clone(),
                    kind: Kind::Plain,
                    frame: Rc::default(),
                    label: None,
                    file: callee.file,
                    ty: callee.owner.map(|id| self.names.types[id]),
                    muted: self.muted,
                });
                self.eval(default, &scope)
            } else if L::SCRIPT {
                Value::Unit
            } else {
                unknown(format!("no argument for {}", param.name))
            };
            vars.insert(param.name.clone(), value);
        }
        vars
    }

    pub fn list(&mut self, values: Vec<Value<'p, L::Part>>) -> Value<'p, L::Part> {
        let values = values.into_iter().map(|v| (Guard::ALWAYS, v)).collect();
        self.guarded_list(values)
    }

    pub fn guarded_list(&mut self, values: Vec<(Guard, Value<'p, L::Part>)>) -> Value<'p, L::Part> {
        self.lists.push(values);
        Value::List(self.lists.len() - 1)
    }

    /// Whether a value is, or can lead to, a part of a query.
    pub fn is_part(&self, value: &Value<'p, L::Part>) -> bool {
        match value {
            Value::Part(part) => L::is_part(part),
            Value::Function(_) => true,
            Value::Unknown(_) => true,
            Value::List(id) => self.lists[*id].iter().any(|(_, v)| self.is_part(v)),
            Value::Choice(items) => items.iter().any(|(_, v)| self.is_part(v)),
            _ => false,
        }
    }

    /// Calls a function value.
    pub fn apply(
        &mut self,
        function: &Value<'p, L::Part>,
        args: Vec<Value<'p, L::Part>>,
    ) -> Value<'p, L::Part> {
        self.apply_with(function, None, args, None)
    }

    /// `this` is what the names inside of `apply { }` belong to.
    pub fn apply_with(
        &mut self,
        function: &Value<'p, L::Part>,
        this: Option<Value<'p, L::Part>>,
        args: Vec<Value<'p, L::Part>>,
        name: Option<&str>,
    ) -> Value<'p, L::Part> {
        self.applied += 1;
        let function = self.settle(function.clone());
        if L::SCRIPT && matches!(function, Value::Choice(_)) {
            return self.each(function, &mut |me, function| {
                me.apply_with(&function, this.clone(), args.clone(), name)
            });
        }
        match function {
            // A function of the library, given on as a value.
            Value::Part(_) if L::SCRIPT => {
                let args = args.into_iter().map(|v| (None, v)).collect();
                L::call(self, function, "invoke", args, Span::NOWHERE)
            }
            Value::Function(Closure::Lambda(lambda, outer)) => {
                if self.depth >= DEPTH {
                    return unknown("functions call each other without end");
                }
                if L::RUNS_LEFT {
                    self.ran.push(lambda);
                }
                let mut vars = HashMap::new();
                match &lambda.params {
                    Some(params) => {
                        if L::SCRIPT {
                            let args = self.script_args(params, args);
                            let names =
                                params.iter().map(|p| p.trim_start_matches('.').to_string());
                            vars.extend(names.zip(args));
                        } else {
                            let rest = params.iter().skip(args.len());
                            let rest = rest.filter_map(|p| Some((p.clone(), L::missing(p)?)));
                            vars.extend(rest);
                            vars.extend(params.iter().cloned().zip(args));
                        }
                    }
                    None => vars.extend(args.into_iter().next().map(|v| ("it".to_string(), v))),
                }
                let scope = Rc::new(Scope {
                    vars: RefCell::new(vars),
                    this,
                    kind: if lambda.is_function {
                        Kind::Function
                    } else {
                        Kind::Lambda
                    },
                    frame: Rc::default(),
                    label: lambda.label.clone().or(name.map(String::from)),
                    file: outer.file,
                    ty: outer.ty,
                    muted: outer.muted,
                    outer: Some(outer),
                });
                // Its statements belong to the function that it stands in.
                let muted = self.muted;
                if L::EXPLICIT {
                    self.muted = muted.min(scope.muted);
                }
                self.depth += 1;
                let last = self.block_value(&lambda.body, &scope);
                self.depth -= 1;
                self.muted = muted;
                if lambda.is_function {
                    scope.frame.ended.set(true);
                    returned(&scope.frame)
                } else {
                    let mut returns = scope.frame.returns.take();
                    if returns.is_empty() {
                        return last;
                    }
                    returns.push((Guard::ALWAYS, last));
                    Value::Choice(returns)
                }
            }
            Value::Function(Closure::Method(object, name)) => {
                // `f.call` of itself, for example, where no code is evaluated in between.
                self.steps += L::SCRIPT as usize;
                if self.depth >= DEPTH || self.steps > self.limit {
                    return unknown("functions call each other without end");
                }
                let at = match L::SCRIPT {
                    true => self.at,
                    false => Span::NOWHERE,
                };
                let args = args.into_iter().map(|v| (None, v)).collect();
                self.depth += 1;
                let value = self.call_method(object.map(|o| *o), &name, args, at);
                self.depth -= 1;
                value
            }
            Value::Function(Closure::Named(callee)) => {
                let args = args.into_iter().map(|v| (None, v)).collect();
                self.call(callee, None, args)
            }
            Value::Unknown(why) => {
                let args = args.into_iter().map(|v| (None, v)).collect();
                Value::Unknown(why.then(&self.arguments(&args)))
            }
            // A function that comes from the caller.
            other => {
                let args = args.into_iter().map(|v| (None, v)).collect();
                if let Some(value) = L::call_value(self, &other, &args) {
                    return value;
                }
                if let Some(this) = &this {
                    let text = self.text(&other);
                    L::runs_for(self, this, &text);
                }
                self.opaque(&self.text(&other), None, args, Span::NOWHERE)
            }
        }
    }

    /// Calls `Order::getId` or `this::find`.
    fn call_method(
        &mut self,
        object: Option<Value<'p, L::Part>>,
        name: &str,
        mut args: Args<'p, L::Part>,
        at: Span,
    ) -> Value<'p, L::Part> {
        match object {
            Some(Value::Type(ty)) if name != "new" => {
                // `Order::getId` takes the object as its first argument, a static method does
                // not.
                if let Some(found) = self.type_anywhere(&ty) {
                    if let Some(callee) = self.names.method(found, name, args.len()) {
                        return self.call(callee, None, args);
                    }
                    if let Some(callee) = self.names.method(found, name, 1)
                        && name != "compareTo"
                        && self.takes_element(callee.function, &args)
                    {
                        args.truncate(1);
                        return self.call(callee, None, args);
                    }
                }
                if args.is_empty() {
                    return unknown(format!("{name} without an object"));
                }
                let object = args.remove(0).1;
                // Whoever calls it with an element gives an index or nothing as well, which a
                // method without parameters does not take.
                if L::CONSTRUCTORS
                    && let Value::Object(o) = &object
                    && self.names.method(o.ty, name, args.len()).is_none()
                    && self.names.method(o.ty, name, 0).is_some()
                {
                    args.clear();
                }
                L::call(self, object, name, args, at)
            }
            Some(object) => {
                if let Value::Type(ty) = &object
                    && let Some(found) = self.type_anywhere(ty)
                {
                    let mut all = found.decl.constructors.iter();
                    if all.any(|c| self.takes_element(c, &args)) {
                        args.truncate(1);
                    }
                }
                L::call(self, object, name, args, at)
            }
            None => unknown(format!("the function {name}")),
        }
    }

    /// Whoever has an element gives an index as well, for a function that wants it. This one
    /// only takes the element.
    fn takes_element(&self, function: &Function, args: &Args<'p, L::Part>) -> bool {
        let [(_, Value::Object(element)), _, ..] = &args[..] else {
            return false;
        };
        let [param] = &function.params[..] else {
            return false;
        };
        let is_it = |ty: &TypeRef| {
            let lineage = self.names.lineage(element.ty);
            lineage.iter().any(|t| t.decl.name == last(&ty.name))
        };
        L::CONSTRUCTORS && param.ty.as_ref().is_some_and(is_it)
    }

    pub fn type_anywhere(&self, name: &str) -> Option<Type<'p>> {
        self.names.first_named(name)
    }

    // ---- statements

    /// What has to hold for the next statement to run.
    fn alive(&self, scope: &Rc<Scope<'p, L::Part>>) -> Guard {
        let mut guard = self.path.clone();
        if L::OUTLIVES {
            // What stands in a lambda, or in the function around all of them.
            let mut own = Guard::ALWAYS;
            for scope in scope.chain() {
                own = own.and(scope.frame.left().negate());
                if scope.kind == Kind::Function && scope.frame.ended.get() {
                    return guard;
                }
                if matches!(scope.kind, Kind::Function | Kind::Lambda) {
                    guard = guard.and(std::mem::replace(&mut own, Guard::ALWAYS));
                }
                if scope.kind == Kind::Function {
                    break;
                }
            }
            return guard.and(own);
        }
        for scope in scope.chain() {
            guard = guard.and(scope.frame.left().negate());
            if scope.kind == Kind::Function {
                break;
            }
        }
        guard
    }

    fn stmts(&mut self, stmts: &'p [Stmt], scope: &Rc<Scope<'p, L::Part>>) {
        for stmt in stmts {
            if self.steps > self.limit || exhausted() {
                return;
            }
            let alive = self.alive(scope);
            if !alive.possible() {
                return;
            }
            let path = std::mem::replace(&mut self.path, alive);
            let line = std::mem::replace(&mut self.line, stmt.span);
            self.stmt(stmt, scope);
            self.line = line;
            self.path = path;
        }
    }

    /// Runs statements that may be the value of a block.
    fn block_value(
        &mut self,
        stmts: &'p [Stmt],
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> Value<'p, L::Part> {
        let Some((last, first)) = stmts.split_last() else {
            return Value::Unit;
        };
        self.stmts(first, scope);
        let alive = self.alive(scope);
        if !alive.possible() {
            return Value::Unit;
        }
        let path = std::mem::replace(&mut self.path, alive);
        self.line = last.span;
        let ends = matches!(&last.kind, StmtKind::Try { .. } if L::WHOLE_TRY);
        let before = ends.then(|| self.left(scope));
        let value = match &last.kind {
            StmtKind::Expr(e) => {
                // `names.map { format(it) }` uses it, and `Orders.insert { fill(it) }` does not.
                const EACH: [&str; 5] = ["also", "forEach", "forEachIndexed", "onEach", "repeat"];
                let lambda = scope.chain().find(|s| s.kind != Kind::Plain);
                let is_unused = lambda.is_some_and(|s| {
                    s.kind == Kind::Lambda
                        && (s.this.is_some()
                            || s.label.as_deref().is_some_and(|name| EACH.contains(&name)))
                });
                self.statement = is_unused.then_some(e);
                self.eval(e, scope)
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                let cond = self.eval(cond, scope);
                let cond = self.truth(&cond);
                let then = self.under(cond.clone(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(then, &inner)
                });
                let otherwise = self.under(cond.clone().negate(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(otherwise, &inner)
                });
                choice(cond, then, otherwise)
            }
            StmtKind::Try { body, handlers, .. } if handlers.iter().all(|h| only_throws(h)) => {
                let inner = self.nested(scope, Kind::Plain);
                let (left, before) = (self.left(&inner), self.before_try(body, scope));
                let value = self.block_value(body, &inner);
                self.before_throw(&before, handlers, last.span, scope, left);
                value
            }
            StmtKind::Try { body, handlers, .. } => {
                let fails = Guard::from(throws(last.span));
                let before = self.before_try(body, scope);
                let trying = L::trying(self);
                self.catching += 1;
                let normal = self.under(fails.clone().negate(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(body, &inner)
                });
                self.catching -= 1;
                L::caught(self, trying, last.span);
                self.stopped(&before, last.span, None);
                let failed = self.under(fails.clone(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    let value = me.block_value(&handlers[0], &inner);
                    for handler in handlers[1..].iter().filter(|_| L::WHOLE_TRY) {
                        let inner = me.nested(scope, Kind::Plain);
                        me.stmts(handler, &inner);
                    }
                    value
                });
                choice(fails, failed, normal)
            }
            _ => {
                self.stmt(last, scope);
                Value::Unit
            }
        };
        if let (StmtKind::Try { finally, .. }, Some(before)) = (&last.kind, before)
            && !finally.is_empty()
        {
            // It runs however the body ends.
            let after = self.left(scope);
            self.set_left(scope, before);
            let inner = self.nested(scope, Kind::Plain);
            self.stmts(finally, &inner);
            let last = self.left(scope);
            let all = after.into_iter().zip(last).map(|(a, b)| a.or(b));
            self.set_left(scope, all.collect());
        }
        self.path = path;
        value
    }

    /// What handlers do that throw at the end, such as to write down a failure. Nothing
    /// goes on after them, so the code after the `try` does not depend on it. They run
    /// although the code in it has returned, so they start from what had ended `before`.
    fn before_throw(
        &mut self,
        values: &Before<'p, L::Part>,
        handlers: &'p [Vec<Stmt>],
        span: Span,
        scope: &Rc<Scope<'p, L::Part>>,
        before: Vec<Guard>,
    ) {
        if handlers.iter().all(|h| h.len() == 1) {
            return;
        }
        let around = self.nested(scope, Kind::Plain);
        let after = self.left(&around);
        self.set_left(&around, before);
        // A function that is called again and again fails at the same place.
        if !self.rethrown.contains(&throws(span)) {
            self.rethrown.push(throws(span));
        }
        for handler in handlers.iter().filter(|h| h.len() > 1) {
            let inner = self.nested(scope, Kind::Plain);
            self.stopped(values, span, Some(&inner));
            // What it assigns is gone with it.
            let mut names = BTreeSet::new();
            assigned(handler, &mut names);
            for name in names {
                let old = scope
                    .chain()
                    .find_map(|s| s.vars.borrow().get(name).cloned());
                if let Some(old) = old {
                    let mut own = inner.vars.borrow_mut();
                    own.entry(name.into()).or_insert(old);
                }
            }
            self.under(Guard::from(throws(span)), |me| {
                me.stmts(&handler[..handler.len() - 1], &inner);
                Value::Unit
            });
        }
        self.set_left(&around, after);
    }

    /// What the variables have before a `try` that it gives another value and then goes on.
    fn before_try(&self, body: &'p [Stmt], scope: &Rc<Scope<'p, L::Part>>) -> Before<'p, L::Part> {
        // If the last statement throws, it has given no value.
        let certain = match body.split_last() {
            Some((last, rest)) if matches!(last.kind, StmtKind::Assign { .. }) => rest,
            _ => body,
        };
        let mut names = BTreeSet::new();
        assigned(certain, &mut names);
        let mut out = vec![];
        for name in names {
            for s in scope.chain() {
                if let Some(old) = s.vars.borrow().get(name).cloned() {
                    out.push((name, s.clone(), old));
                    break;
                }
            }
        }
        out
    }

    /// A `try` can stop at any of its statements. So in the handler, and after it, a variable
    /// has the value from `before` or the new one. It goes into `inside` if it only counts
    /// there.
    fn stopped(
        &mut self,
        before: &Before<'p, L::Part>,
        span: Span,
        inside: Option<&Rc<Scope<'p, L::Part>>>,
    ) {
        let fails = Guard::from(throws(span));
        for (name, scope, old) in before {
            let Some(now) = scope.vars.borrow().get(*name).cloned() else {
                continue;
            };
            // What it is if nothing fails.
            let path = self.path.clone();
            self.path = path.clone().and(fails.clone().negate());
            let new = self.settle(now.clone());
            self.path = path.clone();
            let text = format!("{name} has its new value where line {} throws", span.line);
            let given = Guard::atom(*name, Test::Holds(text));
            match inside {
                Some(inside) => {
                    let any = choice(given, new, old.clone());
                    inside.vars.borrow_mut().insert(name.to_string(), any)
                }
                None => {
                    // One place for the new value, so that it stays one object. Where the
                    // code does not get here, the old one is there.
                    let is_new = path.and(fails.clone().negate().or(given));
                    let value = choice(is_new, new, old.clone());
                    scope.vars.borrow_mut().insert(name.to_string(), value)
                }
            };
        }
    }

    fn nested(&self, outer: &Rc<Scope<'p, L::Part>>, kind: Kind) -> Rc<Scope<'p, L::Part>> {
        Rc::new(Scope {
            vars: RefCell::default(),
            outer: Some(outer.clone()),
            this: None,
            kind,
            frame: Rc::default(),
            label: None,
            file: outer.file,
            ty: outer.ty,
            muted: outer.muted,
        })
    }

    /// Does something under one more condition, unless it cannot hold.
    pub fn under(
        &mut self,
        guard: Guard,
        work: impl FnOnce(&mut Self) -> Value<'p, L::Part>,
    ) -> Value<'p, L::Part> {
        let path = self.path.clone().and(guard);
        if !path.possible() {
            return Value::Unit;
        }
        let before = std::mem::replace(&mut self.path, path);
        let value = work(self);
        self.path = before;
        value
    }

    fn stmt(&mut self, stmt: &'p Stmt, scope: &Rc<Scope<'p, L::Part>>) {
        match &stmt.kind {
            StmtKind::Let { name, init, ty } => {
                let value = match (init, ty) {
                    (Some(init), _) => self.eval(init, scope),
                    // Assigned later.
                    (None, _) => Self::nothing(),
                };
                let value = match ty {
                    Some(ty) => L::with_type(self, scope.file, ty, value),
                    None => value,
                };
                let value = L::declare(self, name, value, init.as_ref(), stmt.span);
                scope.vars.borrow_mut().insert(name.clone(), value);
            }
            StmtKind::Assign {
                target,
                value: from,
            } => {
                // Both have the same place if the code has them only once.
                if L::GROWS
                    && let ExprKind::Binary { op, left, right } = &from.kind
                    && *op == BinaryOp::Add
                    && left.span == target.span
                    && matches!(left.kind, ExprKind::Name(_) | ExprKind::Member { .. })
                    && let old = self.eval(left, scope)
                    && let Value::List(_) | Value::Part(_) = &old
                {
                    let added = self.eval(right, scope);
                    let added = self.settle(added);
                    if let Some(new) = L::grown(self, &old, &added, target.span) {
                        if !L::is_same(&old, &new) {
                            self.assign(target, new, scope);
                        }
                        return;
                    }
                }
                let value = self.eval(from, scope);
                let name = match &target.kind {
                    ExprKind::Name(name) => name,
                    _ => "(a part)",
                };
                let value = L::declare(self, name, value, Some(from), target.span);
                self.assign(target, value, scope);
            }
            StmtKind::Expr(e) => {
                self.statement = Some(e);
                self.eval(e, scope);
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                let cond = self.eval(cond, scope);
                let cond = self.truth(&cond);
                for (guard, side) in [(cond.clone(), then), (cond.negate(), otherwise)] {
                    self.under(guard, |me| {
                        let inner = me.nested(scope, Kind::Plain);
                        me.stmts(side, &inner);
                        Value::Unit
                    });
                }
            }
            StmtKind::Each {
                name,
                values: list,
                body,
            } => {
                let values = self.eval(list, scope);
                let values = self.settle(values);
                let filled = match values {
                    Value::List(id) => L::filled_with(self, id),
                    _ => None,
                };
                if let Some(element) = L::each_of(self, &values) {
                    self.vary(scope, None, body, stmt.span);
                    self.rounds(scope, |me, round| {
                        round.vars.borrow_mut().insert(name.clone(), element);
                        me.stmts(body, round);
                    });
                    return;
                }
                match values {
                    Value::List(id) if filled.is_none() && self.lists[id].len() <= L::ROUNDS => {
                        let (all, kind) = match L::CAREFUL {
                            true => (self.nested(scope, Kind::Rounds), Kind::Round),
                            false => (scope.clone(), Kind::Plain),
                        };
                        for (guard, value) in self.lists[id].clone() {
                            // One of the elements can stand for any number of them.
                            if L::SCRIPT {
                                let alone = vec![(guard.clone(), value.clone())];
                                let alone = self.guarded_list(alone);
                                if let Some(element) = L::each_of(self, &alone) {
                                    self.under(guard, |me| {
                                        me.vary(&all, None, body, stmt.span);
                                        me.rounds(&all, |me, round| {
                                            round.vars.borrow_mut().insert(name.clone(), element);
                                            me.stmts(body, round);
                                        });
                                        Value::Unit
                                    });
                                    continue;
                                }
                            }
                            self.under(guard, |me| {
                                let round = me.nested(&all, kind);
                                let value = L::declare(me, name, value, Some(list), stmt.span);
                                round.vars.borrow_mut().insert(name.clone(), value);
                                me.stmts(body, &round);
                                Value::Unit
                            });
                        }
                    }
                    values => {
                        let element = filled.or_else(|| L::elements(self, &values, stmt.span));
                        let element = element
                            .unwrap_or_else(|| symbol(format!("each of {}", self.text(&values))));
                        self.vary(scope, None, body, stmt.span);
                        let text = format!("for each of {}", self.text(&values));
                        L::round(self, &text);
                        self.next_loop = Some(stmt.span.line);
                        self.rounds(scope, |me, round| {
                            round.vars.borrow_mut().insert(name.clone(), element);
                            me.stmts(body, round);
                        });
                    }
                }
            }
            StmtKind::While {
                test,
                body,
                at_least_once,
            } => {
                self.vary(scope, test.as_ref(), body, stmt.span);
                L::round(self, "in each round of a loop");
                self.next_loop = Some(stmt.span.line);
                self.rounds(scope, |me, round| {
                    if *at_least_once {
                        me.stmts(body, round);
                        test.iter().for_each(|test| drop(me.eval(test, round)));
                        return;
                    }
                    let test = test.as_ref().map(|test| me.eval(test, round));
                    if let Some(test) = test
                        && L::CAREFUL
                    {
                        let holds = me.truth(&test);
                        me.under(holds, |me| {
                            me.stmts(body, round);
                            Value::Unit
                        });
                    } else {
                        me.stmts(body, round);
                    }
                });
            }
            StmtKind::Return { value, from } => {
                let value = match value {
                    Some(value) => self.eval(value, scope),
                    None => Value::Unit,
                };
                let target = self.target(from, scope);
                target
                    .frame
                    .returns
                    .borrow_mut()
                    .push((self.path.clone(), value));
                self.leave(scope, &target);
            }
            StmtKind::Throw(error) => {
                L::throws(self, error, scope.file);
                if L::CONSTRUCTORS {
                    // Its text can ask the database for a name.
                    self.eval(error, scope);
                }
                if L::CAREFUL {
                    self.thrown = self.thrown.clone().or(self.path.clone());
                }
                let target = self.target(&Exit::Function, scope);
                self.leave(scope, &target);
            }
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                let inner = self.nested(scope, Kind::Plain);
                let values = self.before_try(body, scope);
                let before = self.left(&inner);
                if handlers.iter().all(|h| only_throws(h)) {
                    self.stmts(body, &inner);
                    self.before_throw(&values, handlers, stmt.span, scope, before.clone());
                } else {
                    let fails = Guard::from(throws(stmt.span));
                    let trying = L::trying(self);
                    self.catching += 1;
                    self.under(fails.clone().negate(), |me| {
                        me.stmts(body, &inner);
                        Value::Unit
                    });
                    self.catching -= 1;
                    L::caught(self, trying, stmt.span);
                    self.stopped(&values, stmt.span, None);
                    self.under(fails, |me| {
                        for handler in handlers {
                            let inner = me.nested(scope, Kind::Plain);
                            me.stmts(handler, &inner);
                        }
                        Value::Unit
                    });
                }
                // It runs however the body ends.
                let after = self.left(&inner);
                self.set_left(&inner, before);
                self.stmts(finally, &inner);
                let last = self.left(&inner);
                let all = after.into_iter().zip(last).map(|(a, b)| a.or(b));
                self.set_left(&inner, all.collect());
            }
            StmtKind::Break(_) | StmtKind::Continue(_) => {
                // The rest of this round. An unrolled loop has no scope of its own kind, if
                // the library does not care.
                let mut target = scope.clone();
                for s in scope.chain() {
                    target = s.clone();
                    if matches!(s.kind, Kind::Loop | Kind::Round) || s.outer.is_none() {
                        break;
                    }
                }
                if target.kind == Kind::Round {
                    if let (StmtKind::Break(_), Some(all)) = (&stmt.kind, &target.outer) {
                        target = all.clone();
                    }
                    self.leave(scope, &target);
                    return;
                }
                if target.kind == Kind::Loop {
                    self.leave(scope, &target);
                } else {
                    scope.frame.leave(self.path.clone());
                }
            }
            StmtKind::Unknown(_) => {}
        }
    }

    /// Makes the variables uncertain that a loop changes.
    fn vary(
        &mut self,
        scope: &Rc<Scope<'p, L::Part>>,
        test: Option<&'p Expr>,
        body: &'p [Stmt],
        span: Span,
    ) {
        if !L::CAREFUL {
            return;
        }
        let mut names = BTreeSet::new();
        test.iter().for_each(|e| assigned_by(e, &mut names));
        assigned(body, &mut names);
        for name in names {
            self.vary_name(name, scope, span);
        }
        L::vary_parts(self, body, scope, span);
    }

    /// The same for a function that runs any number of times.
    pub fn vary_called(&mut self, function: &Value<'p, L::Part>, span: Span) {
        if let Value::Function(Closure::Lambda(lambda, scope)) = function {
            self.vary(scope, None, &lambda.body, span);
        }
    }

    /// The variables with a plain value that a function changes, and that value.
    pub fn changed_by(
        &self,
        function: &Value<'p, L::Part>,
    ) -> Vec<(String, Variable<'p, L::Part>)> {
        let Value::Function(Closure::Lambda(lambda, scope)) = function else {
            return vec![];
        };
        let mut names = BTreeSet::new();
        assigned(&lambda.body, &mut names);
        let found = names.into_iter().filter_map(|name| {
            let variable = Self::variable(name, scope)?;
            let is_plain = matches!(variable.1, Value::Bool(_) | Value::Literal(_));
            is_plain.then(|| (name.to_string(), variable))
        });
        found.collect()
    }

    /// An `object : Answer { ... }` with several functions changes variables around it
    /// whenever somebody calls them.
    fn changed_elsewhere(&mut self, span: Span, scope: &Rc<Scope<'p, L::Part>>) {
        let types = scope.file.types.iter();
        let own = types.filter(|t| t.span == span && t.name.starts_with("object "));
        let mut names = BTreeSet::new();
        for body in own
            .flat_map(|t| &t.functions)
            .filter_map(|f| f.body.as_ref())
        {
            assigned(body, &mut names);
        }
        for name in names {
            if let Some((s, old)) = Self::variable(name, scope) {
                let text = format!("{name}, which an object changes");
                let new = match self.is_part(&old) {
                    true => unknown(text),
                    false => symbol(text),
                };
                s.vars.borrow_mut().insert(name.into(), new);
            }
        }
    }

    /// The variables that a function changes, with what they are worth.
    pub fn assigned_in(
        &self,
        function: &Value<'p, L::Part>,
    ) -> Vec<(String, Variable<'p, L::Part>)> {
        let Value::Function(Closure::Lambda(lambda, scope)) = function else {
            return vec![];
        };
        let mut names = BTreeSet::new();
        assigned(&lambda.body, &mut names);
        let found = names.into_iter();
        let found = found.filter_map(|n| Some((n.to_string(), Self::variable(n, scope)?)));
        found.collect()
    }

    /// Gives a variable around a loop another value.
    fn set_around(round: &Rc<Scope<'p, L::Part>>, name: &str, value: Value<'p, L::Part>) {
        let mut outer = round.chain().skip(1);
        if let Some(outer) = outer.find(|s| s.vars.borrow().contains_key(name)) {
            outer.vars.borrow_mut().insert(name.into(), value);
        }
    }

    pub fn vary_name(&mut self, name: &str, scope: &Rc<Scope<'p, L::Part>>, span: Span) {
        if let Some((s, old)) = Self::variable(name, scope) {
            // A function that runs twice has two variables of this name.
            let count = self.names_at.entry(format!("{name} in a loop"));
            let count = count.or_default();
            *count = (*count + 1).min(NAMES);
            let shown = match *count {
                1 => name.to_string(),
                n => format!("{name} {n}"),
            };
            let new = L::varies(self, &shown, &old, span);
            s.vars.borrow_mut().insert(name.into(), new);
        }
    }

    /// The scope that has a variable, and what is in it.
    pub fn variable(name: &str, scope: &Rc<Scope<'p, L::Part>>) -> Option<Variable<'p, L::Part>> {
        scope.chain().find_map(|s| {
            let value = s.vars.borrow().get(name).cloned()?;
            Some((s, value))
        })
    }

    /// When the code has left each scope up to the function.
    fn left(&self, scope: &Rc<Scope<'p, L::Part>>) -> Vec<Guard> {
        scope.chain().map(|s| s.frame.left()).collect()
    }

    fn set_left(&self, scope: &Rc<Scope<'p, L::Part>>, left: Vec<Guard>) {
        for (scope, left) in scope.chain().zip(left) {
            *scope.frame.left.borrow_mut() = Some(left);
        }
    }

    /// An unknown number of rounds: followed once, with all changes to the outside unknown.
    fn rounds(
        &mut self,
        scope: &Rc<Scope<'p, L::Part>>,
        work: impl FnOnce(&mut Self, &Rc<Scope<'p, L::Part>>),
    ) {
        self.enter_loop();
        let round = self.nested(scope, Kind::Loop);
        work(self, &round);
        self.leave_loop();
    }

    /// How many things with this name there are at a line until now, with this one.
    pub fn next_at(&mut self, what: &str, line: u32) -> usize {
        let name = at_line(what, line, 1);
        let count = self.names_at.entry(name).or_default();
        *count = (*count + 1).min(NAMES);
        *count
    }

    /// The number of the last one, for what it is asked again.
    pub fn last_at(&self, what: &str, line: u32) -> usize {
        self.names_at
            .get(&at_line(what, line, 1))
            .map_or(1, |count| *count)
    }

    /// A name for what happens at a line, such as `the result of line 7`. A function that is
    /// called twice gives two results, and another file has a line 7 as well. With one name,
    /// what is known of the first one would rule out cases of the second.
    pub fn name_at(&mut self, what: &str, line: u32) -> String {
        let number = self.next_at(what, line);
        at_line(what, line, number)
    }

    pub fn enter_loop(&mut self) {
        let line = self.next_loop.take().unwrap_or(self.at.line);
        let number = self.next_at("the loop at", line);
        self.loops.push(Loop {
            lists: self.lists.len(),
            path: self.path.clone(),
            line,
            number,
        });
        self.library.enter_loop();
    }

    pub fn leave_loop(&mut self) {
        L::round_ends(self);
        self.loops.pop();
        self.library.leave_loop();
    }

    /// Whether a list is older than a loop that is being followed.
    pub fn is_outside(&self, list: usize) -> bool {
        self.loops.last().is_some_and(|l| list < l.lists)
    }

    /// Whether it was made in the round of the loop around the current one, if any.
    pub fn is_near(&self, list: usize) -> bool {
        let around = self.loops.iter().rev().nth(1);
        around.is_none_or(|l| list >= l.lists)
    }

    /// The path to the first loop that is younger than a list.
    pub fn before_loops(&self, list: usize) -> Guard {
        let mut younger = self.loops.iter().filter(|l| list < l.lists);
        let path = younger.next().map(|l| &l.path);
        path.unwrap_or(&self.path).clone()
    }

    /// Whether the loops that are younger than a list have a round, which nobody knows.
    pub fn loops_run(&self, list: usize) -> Guard {
        let younger = self.loops.iter().filter(|l| list < l.lists);
        younger.map(Loop::runs).fold(Guard::ALWAYS, Guard::and)
    }

    /// Whether the loop that is being followed has a round.
    pub fn loop_runs(&self) -> Guard {
        self.loops.last().map_or(Guard::ALWAYS, Loop::runs)
    }

    fn target(&self, from: &Exit, scope: &Rc<Scope<'p, L::Part>>) -> Rc<Scope<'p, L::Part>> {
        let found = scope.chain().find(|s| match from {
            Exit::Function => s.kind == Kind::Function,
            Exit::Block => s.kind == Kind::Block,
            Exit::Label(label) => s.label.as_ref() == Some(label),
        });
        found
            .or_else(|| scope.chain().find(|s| s.kind == Kind::Function))
            .unwrap_or_else(|| scope.clone())
    }

    /// Nothing between here and there goes on.
    fn leave(&self, scope: &Rc<Scope<'p, L::Part>>, target: &Rc<Scope<'p, L::Part>>) {
        for s in scope.chain() {
            s.frame.leave(self.path.clone());
            if Rc::ptr_eq(&s, target) {
                break;
            }
        }
    }

    pub fn assign(
        &mut self,
        target: &'p Expr,
        value: Value<'p, L::Part>,
        scope: &Rc<Scope<'p, L::Part>>,
    ) {
        match &target.kind {
            ExprKind::Name(name) => {
                let mut in_loop = false;
                for s in scope.chain() {
                    let old = s.vars.borrow().get(name).cloned();
                    if L::CAREFUL && s.kind == Kind::Loop && old.is_none() {
                        // For the rest of this round. The loop has made the variable
                        // around it uncertain already.
                        let around = s.chain().find_map(|s| s.vars.borrow().get(name).cloned());
                        let Some(around) = around else {
                            break;
                        };
                        if L::is_same(&around, &value) {
                            return;
                        }
                        if let Some(after) = L::varied(self, name, &around, &value) {
                            Self::set_around(&s, name, after);
                        }
                        if L::VARIES_AGAIN {
                            let first = first_of(name);
                            s.vars.borrow_mut().insert(first, around.clone());
                        }
                        let new = L::join(self, self.path.clone(), value, around);
                        s.vars.borrow_mut().insert(name.clone(), new);
                        return;
                    }
                    if let Some(old) = old {
                        let plain = |v: &Value<'p, L::Part>| {
                            matches!(
                                v,
                                Value::Null
                                    | Value::Unit
                                    | Value::Bool(_)
                                    | Value::Literal(_)
                                    | Value::Symbol(_)
                            )
                        };
                        let new = if L::is_same(&old, &value)
                            || in_loop && L::is_refilled(self, &old, &value)
                        {
                            old
                        } else if in_loop && L::SCRIPT && plain(&old) && plain(&value) {
                            symbol(format!("{name} after some rounds"))
                        } else if in_loop {
                            unknown(format!("{name} changes in a loop"))
                        } else {
                            L::join(self, self.path.clone(), value, old)
                        };
                        // The same round has changed it before, and both are in the new value.
                        let first = s.vars.borrow().get(&first_of(name)).cloned();
                        if let (Some(first), Some(round)) = (first, self.loops.last()) {
                            let start = round.path.clone();
                            let path = std::mem::replace(&mut self.path, start);
                            if let Some(after) = L::varied(self, name, &first, &new) {
                                Self::set_around(&s, name, after);
                            }
                            self.path = path;
                        }
                        s.vars.borrow_mut().insert(name.clone(), new);
                        return;
                    }
                    in_loop |= s.kind == Kind::Loop;
                }
                if L::EXPLICIT {
                    // A name of the module. From here on, it has this value.
                    if let Some(root) = scope.chain().last() {
                        let old = match self.path == Guard::ALWAYS {
                            true => Value::Unit,
                            false => L::module_value(self, name, scope.file),
                        };
                        let new = L::join(self, self.path.clone(), value, old);
                        root.vars.borrow_mut().insert(name.clone(), new);
                    }
                    return;
                }
                match self.this(scope) {
                    Some(Value::Object(object)) => {
                        L::assigned(self, &object, name, &value);
                        self.set_field(&object, name, value);
                    }
                    Some(Value::Part(part)) => L::assign_own(self, &part, name, &value),
                    _ => {}
                }
            }
            _ if L::assign(self, target, &value, scope) => {}
            ExprKind::Member { object, name, .. } => {
                let object = self.eval(object, scope);
                if L::SCRIPT {
                    let object = self.settle(object.clone());
                    if !matches!(object, Value::Object(_)) {
                        let key = Value::Literal(Literal::Text(name.clone()));
                        L::set_index(self, &object, &key, value);
                        return;
                    }
                }
                // `cart` can be one that was found or a new one.
                self.each(object, &mut |me, object| {
                    if let Value::Object(object) = object {
                        L::assigned(me, &object, name, &value);
                        me.set_field(&object, name, value.clone());
                    }
                    Value::Unit
                });
            }
            ExprKind::Index { object, index } => {
                let object = self.eval(object, scope);
                let index = self.eval(index, scope);
                let object = self.settle(object);
                L::set_index(self, &object, &index, value);
            }
            _ => {}
        }
    }

    /// Gives a field another value, if the present statement runs.
    pub fn set_field(
        &mut self,
        object: &Object<'p, L::Part>,
        name: &str,
        value: Value<'p, L::Part>,
    ) {
        let old = object.fields.borrow().get(name).cloned();
        let old = match old {
            None if L::FIELDS && !self.is_always(object) => {
                let one = Value::Object(object.clone());
                // The order of conditions is that in which they are first asked for.
                let is_all = L::LOADS && {
                    let is_there = self.is_null(&one).negate();
                    is_there.and(self.path.clone().negate()) == Guard::NEVER
                };
                if is_all {
                    None
                } else if L::LOADS && L::loads(self, object, name) {
                    // To read the old value would send a query, which the code does not do.
                    return;
                } else {
                    Some(self.member(&one, name))
                }
            }
            old => old,
        };
        let new = match old {
            Some(old) => choice(self.path.clone(), value, old),
            None => value,
        };
        object.fields.borrow_mut().insert(name.into(), new);
    }

    /// Whether the present statement runs whenever there is such an object. If the code has made
    /// it under a condition, there is none without that.
    fn is_always(&self, object: &Object<'p, L::Part>) -> bool {
        let made = match object.fields.borrow().get(MADE_IF) {
            Some(Value::Choice(items)) => items[0].0.clone(),
            _ => Guard::ALWAYS,
        };
        made == self.path || made.and(self.path.clone().negate()) == Guard::NEVER
    }

    /// The value of a field that nobody gave one.
    pub fn unset(field: &Field, file: &File) -> Value<'p, L::Part> {
        let ty = field.ty.as_ref().map_or("", |ty| last(&ty.name));
        match ty {
            _ if !file.path.ends_with(".java") => Value::Null,
            "long" | "int" | "short" | "byte" | "double" | "float" => {
                Value::Literal(Literal::Number("0".into()))
            }
            "boolean" => Value::Literal(Literal::Bool(false)),
            _ => Value::Null,
        }
    }

    // ---- values

    pub fn this(&self, scope: &Rc<Scope<'p, L::Part>>) -> Option<Value<'p, L::Part>> {
        scope.chain().find_map(|s| s.this.clone())
    }

    /// Without the alternatives that are impossible here.
    pub fn settle(&self, value: Value<'p, L::Part>) -> Value<'p, L::Part> {
        let Value::Choice(items) = value else {
            return value;
        };
        let mut flat: Vec<(Guard, Value<'p, L::Part>)> = vec![];
        // None of those before.
        let mut rest = Guard::ALWAYS;
        for (guard, value) in items {
            let here = rest.clone().and(guard.clone());
            if !self.path.agrees(&here) {
                continue;
            }
            rest = rest.and(guard.clone().negate());
            match value {
                Value::Choice(inner) => {
                    let inner = inner.into_iter();
                    flat.extend(inner.map(|(g, v)| (guard.clone().and(g), v)));
                }
                value => flat.push((guard, value)),
            }
            if !self.path.agrees(&rest) {
                break;
            }
        }
        if flat.len() > CASES {
            return unknown(TOO_MANY);
        }
        let again = flat.iter().any(|(_, v)| matches!(v, Value::Choice(_)));
        match flat.len() {
            0 => Value::Unit,
            1 if again => self.settle(flat.remove(0).1),
            1 => flat.remove(0).1,
            _ if again => self.settle(Value::Choice(flat)),
            _ => match self.merged(&flat) {
                Some(part) => Value::Part(part),
                None => Value::Choice(flat),
            },
        }
    }

    /// All alternatives as one part, if the library knows how.
    fn merged(&self, items: &[(Guard, Value<'p, L::Part>)]) -> Option<L::Part> {
        let mut items = items.iter().rev();
        let (_, Value::Part(last)) = items.next()? else {
            return None;
        };
        items.try_fold(last.clone(), |rest, (guard, value)| match value {
            Value::Part(part) => L::merge(self, guard, part, &rest),
            _ => None,
        })
    }

    /// Does the same with every alternative.
    pub fn each(&mut self, value: Value<'p, L::Part>, work: Work<'_, 'p, L>) -> Value<'p, L::Part> {
        match self.settle(value) {
            Value::Choice(items) => {
                let mut out = vec![];
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard.clone());
                    let new = self.under(here, |me| work(me, value));
                    out.push((guard, new));
                }
                Value::Choice(out)
            }
            value => work(self, value),
        }
    }

    pub fn is_null(&self, value: &Value<'p, L::Part>) -> Guard {
        if let Some(null) = L::null(self, value) {
            return null;
        }
        match value {
            Value::Null | Value::Unit => Guard::ALWAYS,
            Value::Symbol(s) if s.nullable => Guard::atom(&s.text, Test::Null),
            Value::Object(o) if o.nullable => Guard::atom(&o.text, Test::Null),
            Value::Unknown(why) if L::ASKS_NULL && why.can_be_null() => {
                self.has_asked.set(true);
                match self.asks_null {
                    true => Guard::atom(self.text(value), Test::Null),
                    false => Guard::NEVER,
                }
            }
            Value::Choice(items) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.is_null(value)));
                    before = before.or(guard.clone());
                }
                found
            }
            _ => Guard::NEVER,
        }
    }

    pub fn truth(&self, value: &Value<'p, L::Part>) -> Guard {
        if let Some(truth) = L::truth(self, value) {
            return truth;
        }
        match value {
            Value::Bool(guard) => guard.clone(),
            Value::Literal(Literal::Bool(b)) if *b => Guard::ALWAYS,
            Value::Literal(Literal::Bool(_)) => Guard::NEVER,
            Value::Symbol(s) => {
                let subject = s.about.as_ref().unwrap_or(&s.text);
                Guard::atom(subject, Test::Holds(s.text.clone()))
            }
            Value::Choice(items) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.truth(value)));
                    before = before.or(guard.clone());
                }
                found
            }
            other => {
                let text = self.text(other);
                Guard::atom(&text, Test::Holds(text.clone()))
            }
        }
    }

    /// The code that a value stands for, for conditions and parameters.
    pub fn text(&self, value: &Value<'p, L::Part>) -> String {
        clip(match value {
            Value::Null => "null".into(),
            Value::Unit => "nothing".into(),
            Value::Bool(guard) => guard.to_string(),
            Value::Literal(Literal::Text(text)) => format!("{text:?}"),
            Value::Literal(Literal::Number(n)) => n.clone(),
            Value::Literal(Literal::Bool(b)) => b.to_string(),
            Value::Literal(Literal::Null) => "null".into(),
            Value::Symbol(s) => s.text.clone(),
            Value::Object(o) => o.text.clone(),
            Value::Constant(name, _) | Value::Type(name) => name.clone(),
            Value::Part(part) => L::text(self, part),
            Value::List(id) => {
                let items: Vec<_> = self.lists[*id].iter().map(|(_, v)| self.text(v)).collect();
                format!("[{}]", items.join(", "))
            }
            Value::Function(Closure::Lambda(lambda, scope)) => self.lambda_text(lambda, scope),
            Value::Function(Closure::Named(callee)) => callee.function.name.clone(),
            Value::Function(Closure::Method(..)) => "a function".into(),
            Value::Choice(items) => {
                // A case that gives nothing has thrown an error.
                let gives = |v: &Value<'p, L::Part>| !L::CONSTRUCTORS || !matches!(v, Value::Unit);
                let some = items.iter().filter(|(_, v)| gives(v));
                let some: Vec<_> = some.map(|(_, v)| self.text(v)).collect();
                match some.is_empty() {
                    true => "nothing".into(),
                    false => some.join(" or "),
                }
            }
            Value::Unknown(Why { why, since }) => format!("{UNKNOWN}{why}){since}"),
        })
    }

    pub fn equal(&self, a: &Value<'p, L::Part>, b: &Value<'p, L::Part>) -> Guard {
        if !matches!((a, b), (Value::Choice(_), _) | (_, Value::Choice(_)))
            && let Some(equal) = L::equal(self, a, b)
        {
            return equal;
        }
        match (a, b) {
            (Value::Choice(items), other) | (other, Value::Choice(items)) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.equal(value, other)));
                    before = before.or(guard.clone());
                }
                found
            }
            (Value::Null, other) | (other, Value::Null) => self.is_null(other),
            (Value::Object(o), Value::Type(name)) | (Value::Type(name), Value::Object(o))
                if o.ty.decl.constants.iter().any(|c| c.name == *name) =>
            {
                Guard::atom(&o.text, Test::Is(name.clone()))
            }
            (Value::Literal(a), Value::Literal(b)) if a == b => Guard::ALWAYS,
            (Value::Literal(_), Value::Literal(_)) => Guard::NEVER,
            (Value::Constant(a, _), Value::Constant(b, _)) if a == b => Guard::ALWAYS,
            (Value::Constant(..), Value::Constant(..)) => Guard::NEVER,
            (Value::Literal(Literal::Bool(b)), other)
            | (other, Value::Literal(Literal::Bool(b))) => {
                let truth = self.truth(other);
                if *b { truth } else { truth.negate() }
            }
            (fixed @ (Value::Constant(..) | Value::Literal(_)), other)
            | (other, fixed @ (Value::Constant(..) | Value::Literal(_))) => {
                Guard::atom(self.text(other), Test::Is(self.text(fixed)))
            }
            _ => {
                let text = format!("{} == {}", self.text(a), self.text(b));
                Guard::atom(&text, Test::Holds(text.clone()))
            }
        }
    }

    pub fn eval(&mut self, expr: &'p Expr, scope: &Rc<Scope<'p, L::Part>>) -> Value<'p, L::Part> {
        self.steps += 1;
        self.total += 1;
        if self.steps > self.limit || exhausted() {
            return unknown("too much code to follow");
        }
        match &expr.kind {
            ExprKind::Name(name) => self.name(name, scope),
            ExprKind::This(None) => self.this(scope).unwrap_or_else(|| symbol("this")),
            ExprKind::This(Some(label)) => {
                let named = |s: &Rc<Scope<'p, L::Part>>| {
                    s.this.is_some()
                        && (s.label.as_ref() == Some(label)
                            || s.outer.is_none() && s.ty.is_some_and(|t| t.decl.name == *label))
                };
                let found = scope.chain().find(named).and_then(|s| s.this.clone());
                found.unwrap_or_else(|| symbol(format!("this@{label}")))
            }
            ExprKind::Super(_) => self.this(scope).unwrap_or_else(|| symbol("super")),
            ExprKind::Literal(Literal::Null) => Value::Null,
            ExprKind::Literal(literal) => Value::Literal(literal.clone()),
            ExprKind::Member { object, name, safe } => {
                if let Some(value) = self.qualified(expr, scope) {
                    return value;
                }
                let object = self.eval(object, scope);
                let (safe, span) = (*safe, expr.span);
                self.each(object, &mut |me, object| match object {
                    Value::Null | Value::Unit if safe => Self::nothing(),
                    object if safe && let Some(object) = L::safe(me, &object) => {
                        me.member(&object, name)
                    }
                    object => {
                        let null = me.is_null(&object);
                        let value = me.under(null.clone().negate(), |me| {
                            me.member_at(&object, name, span)
                        });
                        if safe {
                            choice(null, Self::nothing(), value)
                        } else {
                            value
                        }
                    }
                })
            }
            ExprKind::Call {
                object,
                name,
                args,
                safe,
            } => {
                let Some(object) = object else {
                    if let Some(value) = L::call_unread(self, name, args, scope) {
                        return value;
                    }
                    let is_statement = self.statement.is_some_and(|e| std::ptr::eq(e, expr));
                    let args = self.args(args, scope);
                    self.at = expr.span;
                    self.is_unused = is_statement;
                    return self.call_name(name, args, scope, expr.span);
                };
                let is_super = matches!(object.kind, ExprKind::Super(_));
                let object = match self.qualified(object, scope) {
                    Some(value) => value,
                    None => self.eval(object, scope),
                };
                if is_super {
                    let args = self.args(args, scope);
                    self.at = expr.span;
                    return self.call_super(name, args, scope, expr.span);
                }
                let safe = *safe;
                self.each(object, &mut |me, object| match object {
                    Value::Null | Value::Unit if safe => Self::nothing(),
                    object if safe && let Some(object) = L::safe(me, &object) => {
                        let args = me.args(args, scope);
                        me.at = expr.span;
                        me.call_on(object, name, args, scope, expr.span)
                    }
                    object => {
                        let null = if safe {
                            me.is_null(&object)
                        } else {
                            Guard::NEVER
                        };
                        let value = me.under(null.clone().negate(), |me| {
                            // Extensions take null as well, and can end with it.
                            let args = me.args(args, scope);
                            me.at = expr.span;
                            me.call_on(object, name, args, scope, expr.span)
                        });
                        choice(null, Self::nothing(), value)
                    }
                })
            }
            ExprKind::New { ty, args } => {
                let args = self.args(args, scope);
                if let Some(value) = L::instance(self, ty, &args, scope.file) {
                    return value;
                }
                self.construct(&ty.name, args, scope.file, expr.span)
            }
            ExprKind::Index { object, index } => {
                let object = self.eval(object, scope);
                let index = self.eval(index, scope);
                // In a script the elements before it may not be there.
                if !L::SCRIPT
                    && let (Value::List(id), Value::Literal(Literal::Number(n))) = (&object, &index)
                    && let Some((_, value)) =
                        n.parse().ok().and_then(|n: usize| self.lists[*id].get(n))
                {
                    return value.clone();
                }
                if let Some(value) = L::index(self, &object, &index, expr.span) {
                    return value;
                }
                if let Value::Part(_) = &object {
                    // `root["name"]` in Kotlin.
                    return L::call(self, object, "get", vec![(None, index)], expr.span);
                }
                symbol(format!("{}[{}]", self.text(&object), self.text(&index)))
            }
            ExprKind::Unary { op, value } => {
                let value = self.eval(value, scope);
                if let Value::Part(part) = &value
                    && let Some(value) = L::unary(self, *op, part)
                {
                    return value;
                }
                match op {
                    UnaryOp::Not => Value::Bool(self.truth(&value).negate()),
                    UnaryOp::Minus => match value {
                        Value::Literal(Literal::Number(n)) => {
                            Value::Literal(Literal::Number(format!("-{n}")))
                        }
                        value => self.computed(format!("-{}", self.text(&value))),
                    },
                }
            }
            ExprKind::Binary { op, left, right } => self.binary(*op, left, right, scope),
            ExprKind::Coalesce(left, right) => {
                let left = self.eval(left, scope);
                let left = self.settle(left);
                let null = self.is_null(&left);
                let right = self.under(null.clone(), |me| me.eval(right, scope));
                let right = match right {
                    // It left the function instead.
                    Value::Unit if null.clone().and(self.alive(scope)) == Guard::NEVER => {
                        left.clone()
                    }
                    right => right,
                };
                let value = choice(null, right, left);
                self.settle(value)
            }
            ExprKind::Cond {
                cond,
                then,
                otherwise,
            } => {
                let cond = self.eval(cond, scope);
                let cond = self.truth(&cond);
                let then = self.under(cond.clone(), |me| me.eval(then, scope));
                let otherwise = self.under(cond.clone().negate(), |me| me.eval(otherwise, scope));
                choice(cond, then, otherwise)
            }
            ExprKind::Block(stmts) => {
                let inner = self.nested(scope, Kind::Block);
                self.exhaustive(stmts, &inner);
                let last = self.block_value(stmts, &inner);
                let mut returns = inner.frame.returns.take();
                if returns.is_empty() {
                    return last;
                }
                returns.push((Guard::ALWAYS, last));
                Value::Choice(returns)
            }
            ExprKind::Lambda(lambda) => Value::Function(Closure::Lambda(lambda, scope.clone())),
            ExprKind::MethodRef { object, name } => {
                let object = object.as_ref().map(|o| Box::new(self.eval(o, scope)));
                let object = object.or_else(|| self.this(scope).map(Box::new));
                Value::Function(Closure::Method(object, name.clone()))
            }
            ExprKind::Template(parts) => {
                let parts: Vec<_> = parts.iter().map(|part| self.eval(part, scope)).collect();
                let parts: Vec<_> = parts.into_iter().map(|part| self.settle(part)).collect();
                if let Some(value) = L::concat(self, &parts) {
                    return value;
                }
                let mut text = String::new();
                let mut fixed = true;
                for part in parts {
                    match part {
                        Value::Literal(Literal::Text(t)) => text.push_str(&t),
                        value => {
                            fixed = false;
                            text.push_str(&format!("{{{}}}", self.text(&value)));
                        }
                    }
                }
                if fixed {
                    Value::Literal(Literal::Text(text))
                } else {
                    self.computed(format!("{text:?}"))
                }
            }
            ExprKind::Array(items) => {
                let items = items.iter().map(|e| self.eval(e, scope)).collect();
                self.list(items)
            }
            ExprKind::Cast { value, ty, .. } => {
                let value = self.eval(value, scope);
                L::cast(self, value, ty, scope.file)
            }
            ExprKind::IsType { value, ty, name } => {
                let value = self.eval(value, scope);
                let text = self.text(&value);
                let known = L::is_type(self, &value, ty, scope.file);
                if let Some(name) = name {
                    let value = L::cast(self, value, ty, scope.file);
                    scope.vars.borrow_mut().insert(name.clone(), value);
                }
                if let Some(known) = known {
                    return Value::Bool(known);
                }
                Value::Bool(Guard::atom(&text, Test::Holds(format!("{text} is {ty}"))))
            }
            ExprKind::TypeLiteral(ty) => Value::Type(format!("{} class", ty.name)),
            ExprKind::Diverge(stmt) => {
                self.stmt(stmt, scope);
                Value::Unit
            }
            ExprKind::Unknown(what) => {
                if L::CALLS_FIELDS && what == "object literal" {
                    self.changed_elsewhere(expr.span, scope);
                }
                unknown(what)
            }
        }
    }

    /// A `when` or `switch` with a value and without `else` names all cases there are.
    fn exhaustive(&mut self, stmts: &'p [Stmt], scope: &Rc<Scope<'p, L::Part>>) {
        let Some(mut last) = stmts.last() else {
            return;
        };
        let mut none = Guard::ALWAYS;
        while let StmtKind::If {
            cond, otherwise, ..
        } = &last.kind
        {
            // A subject that is computed first gets its name later.
            if stmts.len() > 1 {
                return;
            }
            let cond = self.eval(cond, scope);
            none = none.and(self.truth(&cond).negate());
            match otherwise.last() {
                Some(next) => last = next,
                None => {
                    let failed = self.path.clone().and(none);
                    self.given = self.given.clone().and(failed.negate());
                    return;
                }
            }
        }
    }

    /// Computed from others when the code runs, and never null.
    pub fn computed(&self, text: String) -> Value<'p, L::Part> {
        Value::Symbol(Symbol {
            text: clip(text),
            nullable: false,
            about: None,
        })
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        left: &'p Expr,
        right: &'p Expr,
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> Value<'p, L::Part> {
        let left = self.eval(left, scope);
        if matches!(op, BinaryOp::And | BinaryOp::Or) {
            let left = self.truth(&left);
            // The right side only runs if the left one does not decide.
            let needed = if op == BinaryOp::And {
                left.clone()
            } else {
                left.clone().negate()
            };
            let mut truth = Guard::NEVER;
            self.under(needed, |me| {
                let right = me.eval(right, scope);
                truth = me.truth(&right);
                Value::Unit
            });
            return Value::Bool(match op {
                BinaryOp::And => left.and(truth),
                _ => left.or(truth),
            });
        }
        let right = self.eval(right, scope);
        let (left, right) = (self.settle(left), self.settle(right));
        if let Some(value) = L::binary(self, op, &left, &right) {
            return value;
        }
        let parts = self.is_part(&left) || self.is_part(&right);
        if parts && let Some(value) = L::operator(self, op, &left, &right) {
            return value;
        }
        match op {
            BinaryOp::Eq => return Value::Bool(self.equal(&left, &right)),
            BinaryOp::Ne => return Value::Bool(self.equal(&left, &right).negate()),
            _ => {}
        }
        if parts {
            return unknown("an operator on a part of a query");
        }
        let sign = match op {
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
            BinaryOp::In => "in",
            BinaryOp::NotIn => "not in",
            BinaryOp::Range => "..",
            BinaryOp::RangeUntil => "..<",
            BinaryOp::And | BinaryOp::Or | BinaryOp::Eq | BinaryOp::Ne => unreachable!(),
        };
        if let (Value::Literal(Literal::Text(a)), Value::Literal(Literal::Text(b)), "+") =
            (&left, &right, sign)
        {
            return Value::Literal(Literal::Text(format!("{a}{b}")));
        }
        if op == BinaryOp::Add
            && let Some(value) = L::concat(self, &[left.clone(), right.clone()])
        {
            return value;
        }
        if let (BinaryOp::In | BinaryOp::NotIn, Value::List(id)) = (op, &right)
            && self.lists[*id].len() <= L::MANY
        {
            let items = self.lists[*id].clone();
            let found = items.iter().fold(Guard::NEVER, |found, (guard, item)| {
                found.or(guard.clone().and(self.equal(&left, item)))
            });
            return Value::Bool(match op {
                BinaryOp::In => found,
                _ => found.negate(),
            });
        }
        let text = format!("{} {sign} {}", self.text(&left), self.text(&right));
        match op {
            BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge
            | BinaryOp::In
            | BinaryOp::NotIn => Value::Bool(Guard::atom(self.text(&left), Test::Holds(text))),
            _ => self.computed(text),
        }
    }

    pub fn args(
        &mut self,
        args: &'p [Arg],
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> Vec<(Option<String>, Value<'p, L::Part>)> {
        let mut out = vec![];
        for arg in args {
            let value = self.eval(&arg.value, scope);
            let value = self.settle(value);
            if arg.spread
                && let Some(all) = L::all_of(self, &value)
            {
                out.extend(all);
                continue;
            }
            let items = match &value {
                _ if !arg.spread => None,
                value => match (L::spread(self, value), value) {
                    (None, Value::List(id)) => Some(self.lists[*id].clone()),
                    (items, _) => items,
                },
            };
            match items {
                Some(items) => {
                    for (guard, value) in items {
                        // What is not in the array adds nothing.
                        out.push((None, choice(guard, value, Value::Null)));
                    }
                }
                None => out.push((arg.name.clone(), value)),
            }
        }
        out
    }

    // ---- names

    /// `a.b.QOrder.order` or `java.util.Objects`, where the first name is a package.
    fn qualified(
        &mut self,
        expr: &Expr,
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> Option<Value<'p, L::Part>> {
        if L::SCRIPT {
            return None;
        }
        fn path(expr: &Expr) -> Option<String> {
            match &expr.kind {
                ExprKind::Name(name) => Some(name.clone()),
                ExprKind::Member { object, name, .. } => Some(format!("{}.{name}", path(object)?)),
                _ => None,
            }
        }
        let path = path(expr)?;
        let first = path.split('.').next()?;
        let declared = || {
            let mut scopes = scope.chain();
            let types =
                std::iter::successors(scope.ty, |ty| ty.outer.map(|id| self.names.types[id]));
            scopes.any(|s| s.vars.borrow().contains_key(first))
                || L::CAPITALS
                    && (types
                        .into_iter()
                        .any(|ty| self.names.field(ty, first).is_some())
                        || self.names.top_field(scope.file, first).is_some())
        };
        let is_declared = path.contains('.') && declared();
        if path.contains('.')
            && !is_declared
            && let Some(value) = L::path(self, &path, scope.file)
        {
            return Some(value);
        }
        let upper = |s: &str| s.starts_with(char::is_uppercase);
        // Only a package starts a longer path with a name that nothing declares.
        if !path.contains('.') || upper(first) || !upper(last(&path)) || upper(last(parent(&path)))
        {
            return None;
        }
        (!is_declared && !path.split('.').rev().skip(1).any(upper))
            .then(|| Value::Type(last(&path).into()))
    }

    fn name(&mut self, name: &str, scope: &Rc<Scope<'p, L::Part>>) -> Value<'p, L::Part> {
        if L::LOCALS_FIRST
            && let Some((_, value)) = Self::variable(name, scope)
        {
            return self.settle(value);
        }
        for s in scope.chain() {
            let found = s.vars.borrow().get(name).cloned();
            if let Some(value) = found {
                return self.settle(value);
            }
            if !L::EXPLICIT
                && let Some(this) = &s.this
                && let Some(value) = self.own_member(this, name)
            {
                return value;
            }
        }
        if L::SCRIPT {
            return L::name(self, name, scope.file).unwrap_or_else(|| symbol(name));
        }
        let mut around = scope.ty.filter(|_| !L::EXPLICIT);
        while let Some(ty) = around {
            if ty.decl.constants.iter().any(|c| c.name == name) {
                return Value::Constant(name.into(), Some(ty));
            }
            if let Some((field, owner)) = self.names.field(ty, name) {
                return self.kept_value(field, owner.file, Some(owner), name);
            }
            around = ty.outer.map(|id| self.names.types[id]);
        }
        if let Some((field, file)) = self.names.top_field(scope.file, name)
            && field.receiver.is_none()
        {
            return self.kept_value(field, file, None, name);
        }
        if let Some(value) = self.imported(name, scope.file) {
            return value;
        }
        if let Some(value) = L::name(self, name, scope.file) {
            return value;
        }
        if name.starts_with(char::is_uppercase) {
            // `case PAID` leaves out the enum.
            let constant = name.len() > 1 && !name.contains(char::is_lowercase);
            return if constant && self.type_anywhere(name).is_none() {
                Value::Constant(name.into(), None)
            } else {
                Value::Type(name.into())
            };
        }
        symbol(name)
    }

    /// A member of what `this` is, if it certainly has one of this name.
    fn own_member(&mut self, this: &Value<'p, L::Part>, name: &str) -> Option<Value<'p, L::Part>> {
        match self.settle(this.clone()) {
            Value::Object(object) => {
                let known = object.fields.borrow().contains_key(name);
                let has = known || self.names.field(object.ty, name).is_some();
                (has || L::inherits(self, &object, name))
                    .then(|| self.member(&Value::Object(object), name))
            }
            Value::Part(part) => L::own_member(self, &part, name),
            _ => None,
        }
    }

    fn imported(&mut self, name: &str, file: &'p File) -> Option<Value<'p, L::Part>> {
        let named = |i: &&Import| {
            !i.wildcard
                && match &i.alias {
                    Some(alias) => alias == name,
                    None => is_last(&i.path, name),
                }
        };
        let direct = file.imports.iter().filter(named).map(|i| {
            // The generated types of some processors have a companion.
            let of = parent(&i.path);
            let of = of.strip_suffix(".Companion").unwrap_or(of);
            (last(of), last(&i.path), true)
        });
        let wildcard = file.imports.iter().filter(|i| i.wildcard);
        let candidates: Vec<(&str, &str, bool)> = direct
            .chain(wildcard.map(|i| (last(&i.path), name, false)))
            .collect();
        for (of, member, direct) in candidates {
            if let Some(value) = L::imported(self, file, of, member, direct) {
                return Some(value);
            }
            if of.starts_with(char::is_uppercase)
                && let Some(ty) = self.names.type_named(file, of)
            {
                if ty.decl.constants.iter().any(|c| c.name == member) {
                    return Some(Value::Constant(member.into(), Some(ty)));
                }
                if let Some((field, owner)) = self.names.field(ty, member) {
                    return Some(self.kept_value(field, owner.file, Some(owner), member));
                }
            }
        }
        None
    }

    pub fn field_value(
        &mut self,
        field: &'p Field,
        file: &'p File,
        ty: Option<Type<'p>>,
        text: &str,
    ) -> Value<'p, L::Part> {
        self.field_value_in(field, file, ty, text, None)
    }

    /// The same for the field of an object that is known.
    fn field_value_in(
        &mut self,
        field: &'p Field,
        file: &'p File,
        ty: Option<Type<'p>>,
        text: &str,
        this: Option<Value<'p, L::Part>>,
    ) -> Value<'p, L::Part> {
        if let Some(value) = L::field(self, field, file) {
            return value;
        }
        if self.depth >= DEPTH {
            return unknown(format!("{} depends on itself", field.name));
        }
        // `val id = if (id == 0) null else id`, where the constructor gets another `id`.
        if self.fields.iter().any(|one| std::ptr::eq(*one, field)) {
            return self.typed(file, field.ty.as_ref(), text);
        }
        if field.init.is_some() || field.getter.is_some() {
            let this = this.or_else(|| ty.map(|ty| self.object(ty, "this".into(), false)));
            self.fields.push(field);
            let value = self.field_of(field, file, ty, this);
            self.fields.pop();
            return match ty {
                Some(_) => value,
                None => L::variable(self, file, field, value, text),
            };
        }
        self.typed(file, field.ty.as_ref(), text)
    }

    /// The value of a field that was there before the function began. Its first value says
    /// little then if other functions change it.
    pub fn kept_value(
        &mut self,
        field: &'p Field,
        file: &'p File,
        ty: Option<Type<'p>>,
        text: &str,
    ) -> Value<'p, L::Part> {
        // Go has variables of its own for that.
        let can_change = field.init.is_some() && !file.path.ends_with(".go");
        let changed = match can_change && field.getter.is_none() {
            true => self.changes(file).get(field.name.as_str()).cloned(),
            false => None,
        };
        if L::FROM_ELSEWHERE && changed.is_none() && can_change && field.getter.is_none() {
            let is_null = |e: &Expr| matches!(e.kind, ExprKind::Literal(Literal::Null));
            let known = self
                .set_elsewhere
                .get_or_init(|| set_by_owner(self.program));
            if field.init.as_ref().is_some_and(is_null) || known.contains(field.name.as_str()) {
                return self.typed(file, field.ty.as_ref(), text);
            }
        }
        // `if _db is None: _db = connect()` makes it where it is first needed. What it is
        // then says more than that it is there.
        let makes_it = |me: &Self| {
            let body = me.running.last().and_then(|f| f.body.as_deref());
            let mut names = BTreeSet::new();
            assigned(body.unwrap_or(&[]), &mut names);
            names.contains(field.name.as_str())
        };
        let value = match changed {
            Some(Change::Assigned(values)) if !makes_it(self) => {
                self.value_from_elsewhere(field, &values, file, ty, text)
            }
            // What is no list can have code in it that sends something.
            Some(Change::Filled) => match self.field_value(field, file, ty, text) {
                value if L::is_filled(&value) => None,
                value => Some(value),
            },
            _ => Some(self.field_value(field, file, ty, text)),
        };
        value.unwrap_or_else(|| self.typed(file, field.ty.as_ref(), text))
    }

    /// `Session = None`, for which one function has `Session = sessionmaker()`. Until then
    /// it is null, and after it something that the library knows.
    fn value_from_elsewhere(
        &mut self,
        field: &'p Field,
        values: &[&'p Expr],
        file: &'p File,
        ty: Option<Type<'p>>,
        text: &str,
    ) -> Option<Value<'p, L::Part>> {
        let is_null = |e: &Expr| matches!(e.kind, ExprKind::Literal(Literal::Null));
        let mut given = values.iter().filter(|e| !is_null(e));
        let (Some(one), None) = (given.next(), given.next()) else {
            return None;
        };
        if !field.init.as_ref().is_some_and(is_null) || self.depth >= DEPTH {
            return None;
        }
        let scope = Rc::new(Scope {
            vars: RefCell::default(),
            outer: None,
            this: ty.map(|ty| self.object(ty, "this".into(), false)),
            kind: Kind::Function,
            frame: Rc::default(),
            label: None,
            file,
            ty,
            muted: self.muted,
        });
        self.depth += 1;
        self.muted += 1;
        let value = self.eval(one, &scope);
        self.muted -= 1;
        self.depth -= 1;
        let is_known = self.is_part(&value) || matches!(value, Value::Object(_));
        let missing = Guard::atom(text, Test::Null);
        is_known.then(|| choice(missing, Value::Null, value))
    }

    /// Whether the code of a file adds something to a field, or gives it another value.
    pub fn is_changed(&mut self, field: &Field, file: &'p File) -> bool {
        self.changes(file).contains_key(field.name.as_str())
    }

    /// The fields to which the code of a file does something.
    fn changes(&mut self, file: &'p File) -> &HashMap<&'p str, Change<'p>> {
        self.changed.entry(file).or_insert_with(|| changed(file))
    }

    /// What a field with a value or a getter gives if `this` is something else than an
    /// object of its type.
    pub fn field_of(
        &mut self,
        field: &'p Field,
        file: &'p File,
        ty: Option<Type<'p>>,
        this: Option<Value<'p, L::Part>>,
    ) -> Value<'p, L::Part> {
        if self.depth >= DEPTH {
            return unknown(format!("{} depends on itself", field.name));
        }
        let scope = self.top_scope(file, ty, this);
        self.depth += 1;
        let is_own = self.own_field.is_some_and(|own| std::ptr::eq(own, field));
        let apart = L::APART && !is_own && L::can_send_value(self, file, field);
        // In a script it is followed on its own as well.
        let muted = (L::SCRIPT || apart) as usize;
        self.muted += muted;
        let (limit, budget, before) = (self.limit, L::BESIDE.min(left()), left());
        if apart {
            self.limit = limit.min(self.steps + L::BESIDE);
            allow(budget);
        }
        let value = match (&field.init, &field.getter) {
            (_, Some(body)) => {
                self.stmts(body, &scope);
                returned(&scope.frame)
            }
            (Some(init), _) => self.eval(init, &scope),
            _ => unknown(format!("{} has no value", field.name)),
        };
        self.muted -= muted;
        self.depth -= 1;
        if apart {
            let gave_up = self.steps > self.limit || exhausted();
            allow(before - (budget - left()));
            self.limit = limit;
            if gave_up {
                return self.typed(file, field.ty.as_ref(), &field.name);
            }
        }
        value
    }

    pub fn member(&mut self, object: &Value<'p, L::Part>, name: &str) -> Value<'p, L::Part> {
        self.member_at(object, name, Span::NOWHERE)
    }

    fn member_at(
        &mut self,
        object: &Value<'p, L::Part>,
        name: &str,
        span: Span,
    ) -> Value<'p, L::Part> {
        if let Some(value) = L::property(self, object, name) {
            return value;
        }
        match object {
            Value::Object(o) => {
                if let Some(value) = L::object_member(self, o, name, span) {
                    return value;
                }
                if let Some(value) = o.fields.borrow().get(name) {
                    return value.clone();
                }
                if o.fields.borrow().contains_key(MADE)
                    && let Some((field, owner)) = self.names.field(o.ty, name)
                    && field.init.is_none()
                    && field.getter.is_none()
                {
                    return Self::unset(field, owner.file);
                }
                let text = match o.text.as_str() {
                    "this" => name.to_string(),
                    // `({ status }) => ...` in a script, where only the members have names.
                    "(0)" if L::SCRIPT => name.to_string(),
                    text => format!("{text}.{name}"),
                };
                // `filter.name` reads what `getName` would give.
                match self.names.field(o.ty, name) {
                    // The initial value of an object from outside may have changed.
                    Some((field, owner)) if o.text != "this" && field.getter.is_none() => {
                        self.typed(owner.file, field.ty.as_ref(), &text)
                    }
                    // A script has empty lists and the like to fill them later, and other
                    // files can do that as well.
                    Some((field, owner))
                        if L::SCRIPT && field.init.as_ref().is_some_and(is_start) =>
                    {
                        self.typed(owner.file, field.ty.as_ref(), &text)
                    }
                    Some((field, owner)) if L::SCRIPT && field.getter.is_some() => {
                        let this = Some(object.clone());
                        self.field_value_in(field, owner.file, Some(owner), &text, this)
                    }
                    Some((field, owner)) => self.kept_value(field, owner.file, Some(owner), &text),
                    None => symbol(text),
                }
            }
            Value::Type(ty) => self.static_member(ty, name),
            Value::Part(part) => L::member_at(self, part, name, span),
            Value::Constant(constant, Some(ty)) => {
                let args = ty.decl.constants.iter().find(|c| c.name == *constant);
                let index = ty
                    .decl
                    .constructors
                    .first()
                    .and_then(|c| c.params.iter().position(|p| p.name == name));
                match (args, index) {
                    (Some(constant), Some(i)) if constant.args.len() > i => {
                        let named = |a: &&Arg| a.name.as_deref() == Some(name);
                        let arg = constant
                            .args
                            .iter()
                            .find(named)
                            .unwrap_or(&constant.args[i]);
                        let scope = Rc::new(Scope {
                            vars: RefCell::default(),
                            outer: None,
                            this: None,
                            kind: Kind::Function,
                            frame: Rc::default(),
                            label: None,
                            file: ty.file,
                            ty: Some(*ty),
                            muted: self.muted,
                        });
                        self.eval(&arg.value, &scope)
                    }
                    _ => symbol(format!("{constant}.{name}")),
                }
            }
            Value::List(id) if matches!(name, "size" | "length") => {
                let all = self.lists[*id].iter().all(|(g, _)| *g == Guard::ALWAYS);
                match all {
                    true => Value::Literal(Literal::Number(self.lists[*id].len().to_string())),
                    false => symbol("size"),
                }
            }
            Value::Unknown(why) => Value::Unknown(why.then(&format!(".{name}"))),
            other => {
                let text = self.text(other);
                let known = L::symbol_member(self, &text, name);
                known.unwrap_or_else(|| symbol(format!("{text}.{name}")))
            }
        }
    }

    fn static_member(&mut self, ty: &str, name: &str) -> Value<'p, L::Part> {
        if let Some(value) = L::static_member(self, ty, name) {
            return value;
        }
        if let Some(found) = self.type_anywhere(ty) {
            if found.decl.constants.iter().any(|c| c.name == name) {
                return Value::Constant(name.into(), Some(found));
            }
            if let Some((field, owner)) = self.names.field(found, name) {
                return self.kept_value(field, owner.file, Some(owner), &format!("{ty}.{name}"));
            }
        }
        if name.starts_with(char::is_uppercase) {
            let shouting = name.chars().all(|c| !c.is_lowercase());
            // `Order.Status` is a type, `Status.PAID` a constant.
            if !shouting || self.type_anywhere(name).is_some() {
                return Value::Type(name.into());
            }
            return Value::Constant(name.into(), None);
        }
        symbol(format!("{ty}.{name}"))
    }

    // ---- calls

    fn call_name(
        &mut self,
        name: &str,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
        scope: &Rc<Scope<'p, L::Part>>,
        span: Span,
    ) -> Value<'p, L::Part> {
        // `super(id)` and `this(id, null)` in a constructor.
        if L::CONSTRUCTORS
            && matches!(name, "super" | "this")
            && let (Some(ty), Some(Value::Object(object))) = (scope.ty, self.this(scope))
        {
            let of = match name {
                "this" => Some(ty),
                _ => self.class_above(ty),
            };
            if let Some(of) = of {
                self.set_up(&object, of, args);
            }
            return Value::Unit;
        }
        for s in scope.chain() {
            let found = s.vars.borrow().get(name).cloned();
            if let Some(value) = found {
                if L::EXPLICIT && matches!(value, Value::Part(_) | Value::Type(_)) {
                    // A class can be in a variable like anything else.
                    return L::call(self, value, "invoke", args, span);
                }
                let args = args.into_iter().map(|(_, v)| v).collect();
                return self.apply(&value, args);
            }
            let Some(this) = s.this.as_ref().filter(|_| !L::EXPLICIT) else {
                continue;
            };
            match self.settle(this.clone()) {
                Value::Object(o) => {
                    let own = self.method_for(o.ty, name, &args);
                    if let Some(callee) = own.filter(|c| L::accepts(self, c, &args)) {
                        let this = Some(Value::Object(o));
                        // An extension that is a member of the class around it.
                        let Some(of) = &callee.function.receiver else {
                            return self.call(callee, this, args);
                        };
                        // `order.apply { fill(data) }`, where the class has `Order.fill`.
                        if L::CALLS_FIELDS {
                            let mut near = scope.chain().filter_map(|s| s.this.clone());
                            let this = near.find(|v| match v {
                                Value::Object(o) => {
                                    let mut all = self.names.lineage(o.ty).into_iter();
                                    all.any(|t| t.decl.name == last(&of.name))
                                }
                                Value::Part(part) => L::is_a(part, last(&of.name)),
                                _ => false,
                            });
                            if this.is_some() {
                                return self.call(callee, this, args);
                            }
                        }
                    } else {
                        // `maybe(id)` in an extension, for another one of the same object.
                        let this = Value::Object(o.clone());
                        let top = || self.top_function(scope.file, name, args.len(), true);
                        if !L::has_member(self, &this, name)
                            && let Some(callee) = top()
                        {
                            return self.call(callee, Some(this), args);
                        }
                        // `IllegalStateException()` makes an object.
                        let is_type = name.starts_with(char::is_uppercase);
                        let value = match is_type {
                            true => None,
                            false => L::own_call(self, &o, name, &args, span),
                        };
                        if let Some(value) = value {
                            return value;
                        }
                    }
                }
                this => {
                    if L::has_member(self, &this, name) {
                        return L::call(self, this, name, args, span);
                    }
                }
            }
        }
        if L::SCRIPT {
            return L::call_function(self, name, args, scope.file, scope.ty, span);
        }
        let mut around = scope.ty.filter(|_| !L::EXPLICIT);
        while let Some(ty) = around {
            let own = self.names.method(ty, name, args.len());
            if let Some(callee) = own.filter(|c| L::accepts(self, c, &args)) {
                let this = self.object(ty, "this".into(), false);
                return self.call(callee, Some(this), args);
            }
            around = ty.outer.map(|id| self.names.types[id]);
        }
        let known = self.top_function(scope.file, name, args.len(), false);
        let known = known.filter(|c| Self::is_visible(c, scope.file));
        if let Some(callee) = known.filter(|c| L::accepts(self, c, &args)) {
            return self.call(callee, None, args);
        }
        if let Some(callee) = self.imported_function(name, args.len(), scope.file) {
            return self.call(callee, None, args);
        }
        if name.starts_with(char::is_uppercase) {
            return self.construct(name, args, scope.file, span);
        }
        if L::CALLS_FIELDS {
            for s in scope.chain() {
                // `fun Orders.update(op) = update({ op }) { ... }` is not about itself.
                if let Some(this @ Value::Part(_)) = &s.this
                    && L::has_library_member(self, this, name)
                {
                    return L::call(self, this.clone(), name, args, span);
                }
                if let Some(this @ Value::Object(_)) = &s.this
                    && let Some(value) = self.call_field(this, name, &args)
                {
                    return value;
                }
                // `fun Query.last() = page(1)`, where that is `fun Query.page(size: Int)`.
                if let Some(this) = s.this.as_ref().filter(|v| !matches!(v, Value::Object(_))) {
                    let own = self.top_function(scope.file, name, args.len(), true);
                    let own = L::extension(self, this, name, args.len(), scope.file, own);
                    if let Some(callee) = own.filter(|c| L::accepts(self, c, &args)) {
                        return self.call(callee, Some(this.clone()), args);
                    }
                }
            }
        }
        // `Orders.insert { fill(order) }`, where nobody knows what `fill` is.
        if std::mem::take(&mut self.is_unused)
            && let Some(this) = scope.chain().find_map(|s| s.this.clone())
        {
            L::may_change(self, &this, name);
        }
        L::call_function(self, name, args, scope.file, scope.ty, span)
    }

    /// A call of a function that is in a property of an object.
    pub fn call_field(
        &mut self,
        object: &Value<'p, L::Part>,
        name: &str,
        args: &Args<'p, L::Part>,
    ) -> Option<Value<'p, L::Part>> {
        let Value::Object(own) = object else {
            return None;
        };
        self.names.field(own.ty, name)?;
        let function = self.member(object, name);
        let function = self.settle(function);
        let is_one = |v: &Value<'p, L::Part>| matches!(v, Value::Function(_));
        let is_function = match &function {
            Value::Choice(items) => items.iter().any(|(_, v)| is_one(v)),
            one => is_one(one),
        };
        if !is_function {
            return None;
        }
        let args: Vec<_> = args.iter().map(|(_, v)| v.clone()).collect();
        // `val map: Rows.() -> T` can be called as `map(rows)`.
        let this = args.first().filter(|v| L::is_specific(self, v)).cloned();
        Some(self.each(function, &mut |me, function| {
            me.apply_with(&function, this.clone(), args.clone(), None)
        }))
    }

    /// `frame(box, block)` means the function with two parameters, and not the one with three
    /// that has values for what is missing.
    fn top_function(
        &self,
        file: &File,
        name: &str,
        args: usize,
        extends: bool,
    ) -> Option<Callee<'p>> {
        let found = self.names.top_function(file, name, args, extends)?;
        if !L::EXACT || found.function.params.len() == args {
            return Some(found);
        }
        let of = |c: &Callee<'p>| {
            let receiver = c.function.receiver.as_ref();
            receiver.map(|ty| last(&ty.name).to_string())
        };
        let mut all = self.names.top_functions();
        let exact = all.find(|c| {
            c.function.name == found.function.name
                && c.function.params.len() == args
                && c.file.package == found.file.package
                && of(c) == of(&found)
        });
        Some(exact.copied().unwrap_or(found))
    }

    fn is_visible(callee: &Callee, file: &File) -> bool {
        !L::PRIVATE || !callee.function.is_private || callee.file.path == file.path
    }

    /// The method that a call means. Some only differ in the types of their parameters.
    pub fn method_for(
        &self,
        ty: Type<'p>,
        name: &str,
        args: &[(Option<String>, Value<'p, L::Part>)],
    ) -> Option<Callee<'p>> {
        let mut all = self.names.methods(ty, name, args.len());
        let first = all.next()?;
        let Some(second) = all.next() else {
            return Some(first);
        };
        let fits = |callee: &Callee<'p>| {
            let pairs = callee.function.params.iter().zip(args);
            pairs.into_iter().all(|(param, (_, value))| {
                let (Some(ty), Value::Object(object)) = (&param.ty, value) else {
                    return true;
                };
                let name = last(&ty.name);
                let mut lineage = self.names.lineage(object.ty).into_iter();
                lineage.any(|t| t.decl.name == name)
                    || matches!(name, "Object" | "Any")
                    || name.len() == 1
            })
        };
        let mut rest = [first, second].into_iter().chain(all);
        Some(rest.find(fits).unwrap_or(first))
    }

    fn imported_function(&self, name: &str, args: usize, file: &'p File) -> Option<Callee<'p>> {
        file.imports.iter().find_map(|i| {
            let of = if i.wildcard {
                last(&i.path)
            } else if is_last(&i.path, name) {
                let of = parent(&i.path);
                last(of.strip_suffix(".Companion").unwrap_or(of))
            } else {
                return None;
            };
            if !of.starts_with(char::is_uppercase) {
                return None;
            }
            self.names
                .method(self.names.type_named(file, of)?, name, args)
        })
    }

    fn call_super(
        &mut self,
        name: &str,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
        scope: &Rc<Scope<'p, L::Part>>,
        span: Span,
    ) -> Value<'p, L::Part> {
        if let Some(ty) = scope.ty {
            for parent in self.names.parents(ty) {
                if let Some(callee) = self.names.method(parent, name, args.len()) {
                    let this = self.this(scope);
                    return self.call(callee, this, args);
                }
            }
        }
        // `override fun all() = transaction { super.all() }`
        for s in scope.chain().take_while(|_| L::SUPER_IS_OWN) {
            match &s.this {
                Some(this @ Value::Part(_)) if L::has_library_member(self, this, name) => {
                    return L::call(self, this.clone(), name, args, span);
                }
                Some(Value::Object(this)) => {
                    if let Some(value) = L::own_call(self, this, name, &args, span) {
                        return value;
                    }
                }
                _ => {}
            }
        }
        if let Some(value) = L::call_super(self, name, &args, span) {
            return value;
        }
        self.opaque(&format!("super.{name}"), None, args, span)
    }

    /// A call with an object, which extensions may answer.
    fn call_on(
        &mut self,
        object: Value<'p, L::Part>,
        name: &str,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
        scope: &Rc<Scope<'p, L::Part>>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let known = L::has_member(self, &object, name);
        if !known {
            for s in scope.chain() {
                let found = s.vars.borrow().get(name).cloned();
                if let Some(Value::Function(Closure::Lambda(lambda, _))) = &found
                    && lambda.receiver.is_some()
                {
                    let args = args.into_iter().map(|(_, v)| v).collect();
                    return self.apply_with(&found.unwrap(), Some(object), args, None);
                }
            }
            let inside = scope
                .ty
                .and_then(|t| self.names.method(t, name, args.len()));
            let inside = inside.filter(|c| c.function.receiver.is_some());
            let top = || {
                let top = self.top_function(scope.file, name, args.len(), true);
                let top = top.filter(|c| Self::is_visible(c, scope.file));
                L::extension(self, &object, name, args.len(), scope.file, top)
            };
            let own = inside.or_else(top);
            if let Some(callee) = own.filter(|c| L::accepts(self, c, &args)) {
                return self.call(callee, Some(object), args);
            }
        }
        L::call(self, object, name, args, span)
    }

    /// Makes an object, or what stands for one in a query.
    pub fn construct(
        &mut self,
        ty: &str,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
        file: &'p File,
        span: Span,
    ) -> Value<'p, L::Part> {
        let name = last(ty);
        if let Some(value) = L::construct(self, name, &args, file) {
            return value;
        }
        let Some(ty) = self.names.type_within(file, ty) else {
            return L::construct_unknown(self, name, args, span);
        };
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        // Lombok writes constructors that nobody sees.
        let is_seen = args.is_empty() || {
            let mut constructors = ty.decl.constructors.iter();
            constructors.any(|c| c.params.len() == args.len())
        };
        let object = Object {
            ty,
            text: clip(format!("{name}({})", texts.join(", "))),
            nullable: false,
            fields: Rc::default(),
        };
        if L::FIELDS && self.path != Guard::ALWAYS {
            let when = Value::Choice(vec![(self.path.clone(), Value::Unit)]);
            object.fields.borrow_mut().insert(MADE_IF.into(), when);
        }
        if L::FIELDS && is_seen {
            object.fields.borrow_mut().insert(MADE.into(), Value::Unit);
        }
        for owner in self.names.lineage(ty) {
            for field in owner.decl.fields.iter().filter(|f| !f.is_static) {
                if field.init.is_some() && field.getter.is_none() {
                    let value = self.field_value(field, owner.file, Some(owner), &field.name);
                    let mut fields = object.fields.borrow_mut();
                    fields.entry(field.name.clone()).or_insert(value);
                }
            }
        }
        self.set_up(&object, ty, args);
        L::made(self, &object);
        Value::Object(object)
    }

    /// Runs the constructor of a type for an object of it, or of one that inherits from it.
    fn set_up(
        &mut self,
        object: &Object<'p, L::Part>,
        ty: Type<'p>,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
    ) {
        if self.depth >= DEPTH {
            return;
        }
        let constructors = &ty.decl.constructors;
        // One can call another one.
        let runs = |f: &Function| self.running.iter().any(|r| std::ptr::eq(*r, f));
        let mut fitting = constructors.iter().filter(|f| f.params.len() == args.len());
        let fitting = fitting.find(|f| !runs(f));
        let Some(constructor) = fitting.or(constructors.first()).filter(|f| !runs(f)) else {
            return;
        };
        let callee = Callee {
            function: constructor,
            file: ty.file,
            owner: Some(ty.id),
        };
        let this = Some(Value::Object(object.clone()));
        let vars = self.bind(&constructor.params, args, callee, &this);
        let mut fields = object.fields.borrow_mut();
        for (name, value) in &vars {
            if ty.decl.fields.iter().any(|f| f.name == *name) {
                fields.insert(name.clone(), value.clone());
            }
        }
        drop(fields);
        // `class Order(id: Long) : Base(id)`
        if L::CONSTRUCTORS && !ty.decl.super_args.is_empty() {
            let scope = Rc::new(Scope {
                vars: RefCell::new(vars.clone()),
                outer: None,
                this: this.clone(),
                kind: Kind::Plain,
                frame: Rc::default(),
                label: None,
                file: ty.file,
                ty: Some(ty),
                muted: self.muted,
            });
            let given = ty.decl.super_args.iter();
            let given = given.map(|a| (a.name.clone(), self.eval(&a.value, &scope)));
            let given = given.collect();
            if let Some(above) = self.class_above(ty) {
                self.set_up(object, above, given);
            }
        }
        if constructor.body.is_some() {
            self.run(callee, Some(ty), this, vars);
        }
    }

    fn class_above(&self, ty: Type<'p>) -> Option<Type<'p>> {
        let mut all = self.names.parents(ty).into_iter();
        all.find(|t| t.decl.kind == TypeKind::Class)
    }

    /// A call of something without source. Functions given to it may run.
    pub fn opaque(
        &mut self,
        text: &str,
        about: Option<String>,
        args: Vec<(Option<String>, Value<'p, L::Part>)>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let mut part = None;
        let mut made = None;
        for (_, arg) in &args {
            match self.settle(arg.clone()) {
                Value::Function(_) => {
                    let element = L::element_of(self, text);
                    let element = element.unwrap_or_else(|| symbol(format!("a value of {text}")));
                    let thrown = self.thrown.clone();
                    let runs = L::runs(self, text, arg, span);
                    let is_sure = runs == Guard::ALWAYS;
                    let result = self.under(runs, |me| {
                        me.apply(arg, vec![element.clone(), element.clone()])
                    });
                    L::gives_back(self, &result, text, span);
                    if L::CONSTRUCTORS && is_sure && self.thrown != thrown {
                        // Nobody knows whether it runs, as in `names.ifEmpty { throw ... }`.
                        let new = self.thrown.clone().and(thrown.clone().negate());
                        let runs = Guard::from(throws(self.place(span)));
                        self.thrown = thrown.or(new.and(runs));
                    }
                    if L::CONSTRUCTORS {
                        let result = self.settle(result.clone());
                        let is_object = |v: &Value<'p, L::Part>| matches!(v, Value::Object(_));
                        let is_made = match &result {
                            Value::Choice(items) => items.iter().all(|(_, v)| is_object(v)),
                            one => is_object(one),
                        };
                        if is_made {
                            made = Some(result);
                        }
                    }
                    if self.is_part(&result) {
                        part = Some(format!("{text} decides what happens to it"));
                    }
                }
                Value::Part(value) => {
                    L::escape(self, &value, text, span);
                    if L::is_part(&value) {
                        part = Some(format!("the result of {text}"));
                    }
                }
                Value::Object(object) => {
                    if L::FIELDS {
                        object.fields.borrow_mut().remove(MADE);
                    }
                    L::leaves(self, &object);
                }
                Value::Symbol(symbol) => L::passes(self, &symbol.text),
                value if L::taints(self, &value) => part = Some(format!("the result of {text}")),
                _ => {}
            }
        }
        if let Some(why) = part {
            return unknown(why);
        }
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        let whole = clip(format!("{text}({})", texts.join(", ")));
        if let Some(made) = made {
            L::gives(self, &whole, &made);
        }
        Value::Symbol(Symbol {
            text: whole,
            nullable: true,
            about,
        })
    }

    pub fn runs_so_far(&self) -> usize {
        self.ran.len()
    }

    /// Whether a value is no function, or one that has run since there were so many.
    pub fn has_run(&self, value: &Value<'p, L::Part>, since: usize) -> bool {
        match value {
            Value::Function(Closure::Lambda(lambda, _)) => {
                let lambda: *const Lambda = *lambda;
                self.ran[since.min(self.ran.len())..].contains(&lambda) || L::keeps(self, value)
            }
            _ => true,
        }
    }

    pub fn is_running(&self, function: &Function) -> bool {
        self.running.iter().any(|f| std::ptr::eq(*f, function))
    }

    /// Whether nothing that is sent now counts, since it is reported somewhere else.
    pub fn is_muted(&self) -> bool {
        self.muted > 0
    }

    /// Two functions are not the same question, as in `all.some(isOpen) && !all.some(isLate)`.
    /// Neither is one that is made twice with other values, as in
    /// `const having = (role) => all.filter((a) => a.role === role)`.
    fn lambda_text(&self, lambda: &'p Lambda, scope: &Rc<Scope<'p, L::Part>>) -> String {
        let tells = L::SCRIPT || L::TELLS_LAMBDAS;
        let Some(first) = lambda.body.first().filter(|_| tells) else {
            return "a function".into();
        };
        let with = self.captured(lambda, scope);
        let mut lambdas = self.lambdas.borrow_mut();
        // The text has no file in it.
        let place = match L::TELLS_LAMBDAS {
            true => Span {
                file: FileId(0),
                ..first.span
            },
            false => first.span,
        };
        let same_line = lambdas.entry(place).or_default();
        let is_same = |(l, w): &(&Lambda, String)| std::ptr::eq(*l, lambda) && *w == with;
        let known = same_line.iter().position(is_same);
        let index = known.unwrap_or_else(|| {
            same_line.push((lambda, with));
            same_line.len() - 1
        });
        match index {
            0 => format!("a function at line {}", first.span.line),
            n => format!("function {} at line {}", n + 1, first.span.line),
        }
    }

    /// The simple values from outside that a function uses.
    fn captured(&self, lambda: &'p Lambda, scope: &Rc<Scope<'p, L::Part>>) -> String {
        let mut used = self.used.borrow_mut();
        let used = used.entry(lambda).or_insert_with(|| {
            let mut names = vec![];
            each_stmt(&lambda.body, &mut |node| {
                if let Node::Expr(e) = node
                    && let ExprKind::Name(name) = &e.kind
                    && !names.contains(&&**name)
                {
                    names.push(name);
                }
            });
            names
        });
        let mut all = String::new();
        for name in used {
            let found = scope.chain().find_map(|s| {
                s.vars.borrow().get(*name).map(|v| match v {
                    Value::Symbol(s) => s.text.clone(),
                    Value::Literal(_) | Value::Bool(_) => self.text(v),
                    _ => String::new(),
                })
            });
            if let Some(text) = found.filter(|t| !t.is_empty()) {
                all += &format!("{name}={text};");
            }
        }
        all
    }

    /// The query goes to the database, under the current condition.
    pub fn send(&mut self, query: Box<dyn Statements>, span: Span) {
        let Some(query) = L::sends(self, query, span) else {
            return;
        };
        // Conditions are not to be trusted after the last step.
        let trusted = !L::LEFTOVERS || !exhausted();
        if self.muted == 0 && trusted {
            let mut guard = self.path.clone().and(self.given.clone());
            if L::DOUBTS && !guard.possible() {
                guard = self.path.clone();
            }
            let (count, known) = self.places.entry(span).or_default();
            if *count >= WAYS {
                return;
            }
            // A test can come to the same query thousands of times.
            let same = known.entry(guard.clone()).or_default();
            // What was sent can have been taken back.
            let is_same =
                |one: &Sent| one.span == span && one.guard == guard && one.query.same(&*query);
            if same
                .iter()
                .any(|at| self.sent.get(*at).is_some_and(is_same))
            {
                return;
            }
            same.push(self.sent.len());
            *count += 1;
            let query = match *count < WAYS {
                true => query,
                false => self
                    .library
                    .hole("which other cases there are, since they are too many", span),
            };
            self.sent.push(Sent {
                function: self.function.clone(),
                span,
                guard,
                query,
            });
        }
    }
}

impl<'p, L: Library<'p>> Interpreter<'p, L> {
    /// Something for the report of the function that is followed on its own, wherever the code
    /// is right now.
    pub fn tell(&mut self, query: Box<dyn Statements>, guard: Guard, span: Span) {
        self.sent.push(Sent {
            function: self.function.clone(),
            span,
            guard,
            query,
        });
    }
}

fn returned<'p, P>(frame: &Frame<'p, P>) -> Value<'p, P> {
    let mut returns = frame.returns.take();
    match returns.len() {
        0 => Value::Unit,
        1 => returns.remove(0).1,
        _ => Value::Choice(returns),
    }
}

/// `then` if the condition holds.
pub fn choice<'p, P>(guard: Guard, then: Value<'p, P>, otherwise: Value<'p, P>) -> Value<'p, P> {
    match guard {
        Guard::ALWAYS => then,
        Guard::NEVER => otherwise,
        guard => Value::Choice(vec![(guard, then), (Guard::ALWAYS, otherwise)]),
    }
}

/// The names that statements give another value.
fn assigned<'s>(stmts: &'s [Stmt], out: &mut BTreeSet<&'s str>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Assign { target, value } => {
                if let ExprKind::Name(name) = &target.kind {
                    out.insert(name);
                }
                assigned_by(value, out);
            }
            StmtKind::Expr(e) | StmtKind::Throw(e) => assigned_by(e, out),
            StmtKind::Let { init, .. } => init.iter().for_each(|e| assigned_by(e, out)),
            StmtKind::Return { value, .. } => value.iter().for_each(|e| assigned_by(e, out)),
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                assigned_by(cond, out);
                assigned(then, out);
                assigned(otherwise, out);
            }
            StmtKind::Each { values, body, .. } => {
                assigned_by(values, out);
                assigned(body, out);
            }
            StmtKind::While { test, body, .. } => {
                test.iter().for_each(|e| assigned_by(e, out));
                assigned(body, out);
            }
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                assigned(body, out);
                handlers.iter().for_each(|h| assigned(h, out));
                assigned(finally, out);
            }
            StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Unknown(_) => {}
        }
    }
}

/// An assignment can also stand inside of an expression.
fn assigned_by<'s>(e: &'s Expr, out: &mut BTreeSet<&'s str>) {
    match &e.kind {
        ExprKind::Block(stmts) => assigned(stmts, out),
        ExprKind::Unary { value, .. } => assigned_by(value, out),
        ExprKind::Binary { left, right, .. } => {
            assigned_by(left, out);
            assigned_by(right, out);
        }
        ExprKind::Call { object, args, .. } => {
            object.iter().for_each(|e| assigned_by(e, out));
            args.iter().for_each(|a| assigned_by(&a.value, out));
        }
        ExprKind::Cond {
            cond,
            then,
            otherwise,
        } => [cond, then, otherwise]
            .into_iter()
            .for_each(|e| assigned_by(e, out)),
        ExprKind::Coalesce(left, right) => {
            assigned_by(left, out);
            assigned_by(right, out);
        }
        ExprKind::Index { object, index } => {
            assigned_by(object, out);
            assigned_by(index, out);
        }
        ExprKind::Member { object, .. } => assigned_by(object, out),
        ExprKind::Cast { value, .. } | ExprKind::IsType { value, .. } => assigned_by(value, out),
        ExprKind::New { args, .. } => args.iter().for_each(|a| assigned_by(&a.value, out)),
        ExprKind::Template(parts) | ExprKind::Array(parts) => {
            parts.iter().for_each(|e| assigned_by(e, out));
        }
        _ => {}
    }
}

/// Variables with the scope that has them, and what they were worth.
type Before<'p, P> = Vec<(&'p str, Rc<Scope<'p, P>>, Value<'p, P>)>;

/// The question whether the `try` in this line fails.
fn throws(span: Span) -> Atom {
    Atom {
        subject: format!("line {}", span.line),
        test: Test::Holds(format!("line {} throws", span.line)),
    }
}

/// What code does to a field.
#[derive(Clone)]
enum Change<'e> {
    /// Adds to a list, or takes from it.
    Filled,
    /// Gives it other values.
    Assigned(Vec<&'e Expr>),
}

/// The names in `Shop.owner = "a"`, in all files.
fn set_by_owner(program: &Program) -> HashSet<&str> {
    let mut names = HashSet::new();
    for file in &program.files {
        file.each(&mut |node| {
            if let Node::Stmt(s) = node
                && let StmtKind::Assign { target, .. } = &s.kind
                && let ExprKind::Member { object, name, .. } = &target.kind
                && let ExprKind::Name(owner) = &object.kind
                && owner.starts_with(char::is_uppercase)
            {
                names.insert(name.as_str());
            }
        });
    }
    names
}

/// The names of fields that the code of a file changes.
fn changed(file: &File) -> HashMap<&str, Change<'_>> {
    const CHANGES: [&str; 26] = [
        "add",
        "addAll",
        "addFirst",
        "addLast",
        "append",
        "clear",
        "computeIfAbsent",
        "extend",
        "insert",
        "offer",
        "poll",
        "pop",
        "push",
        "put",
        "putAll",
        "putIfAbsent",
        "remove",
        "removeAll",
        "removeFirst",
        "removeIf",
        "removeLast",
        "retainAll",
        "setdefault",
        "shift",
        "unshift",
        "splice",
    ];
    fn own(e: &Expr) -> Option<&str> {
        match &e.kind {
            ExprKind::Name(name) => Some(name),
            ExprKind::Member { object, name, .. } => {
                matches!(object.kind, ExprKind::This(_)).then_some(name)
            }
            ExprKind::Index { object, .. } => own(object),
            _ => None,
        }
    }
    let mut names = HashMap::new();
    file.each(&mut |node| match node {
        Node::Stmt(s) => {
            // `settings.mode = mode`
            if let StmtKind::Assign { target, .. } = &s.kind
                && let ExprKind::Member { object, .. } = &target.kind
                && let ExprKind::Name(name) = &object.kind
            {
                names.entry(name.as_str()).or_insert(Change::Filled);
            }
            if let StmtKind::Assign { target, value } = &s.kind
                && let Some(name) = own(target)
            {
                let known = names.entry(name).or_insert(Change::Filled);
                let is_part = matches!(target.kind, ExprKind::Index { .. });
                match (is_part, known) {
                    (true, _) => {}
                    (false, Change::Assigned(values)) => values.push(value),
                    (false, known) => *known = Change::Assigned(vec![value]),
                }
            }
        }
        Node::Expr(e) => {
            if let ExprKind::Call {
                object: Some(object),
                name,
                ..
            } = &e.kind
                && CHANGES.contains(&name.as_str())
                && let Some(name) = own(object)
            {
                names.entry(name).or_insert(Change::Filled);
            }
        }
    });
    names
}

/// Whether a value is one that a field has until it gets another one.
pub fn is_start(value: &Expr) -> bool {
    match &value.kind {
        ExprKind::Literal(Literal::Null | Literal::Bool(_)) => true,
        ExprKind::Literal(Literal::Number(n)) => n == "0",
        ExprKind::Literal(Literal::Text(text)) => text.is_empty(),
        ExprKind::Array(items) => items.is_empty(),
        ExprKind::New { ty, args } => ty.name == "Object" && args.is_empty(),
        ExprKind::Name(name) => name == "undefined",
        _ => false,
    }
}

/// Whether something in a `try` at this place throws.
pub fn fails(at: Span) -> Guard {
    Guard::from(throws(at))
}

/// Whether nothing goes on after the handler.
fn is_code(e: &Expr) -> bool {
    matches!(e.kind, ExprKind::Lambda(_))
}

fn only_throws(handler: &[Stmt]) -> bool {
    matches!(handler.last().map(|s| &s.kind), Some(StmtKind::Throw(_)))
}

pub fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or(String::new(), |c| {
        c.to_lowercase().collect::<String>() + chars.as_str()
    })
}

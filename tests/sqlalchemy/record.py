"""Calls every query with every combination of arguments, and prints the SQL that SQLAlchemy sends.

There is no database. The connection takes down each statement and answers either with one
made-up row or with none, since what an application sends next depends on the answer.
"""

import asyncio
import inspect
import itertools
import re
import sys
import typing
import warnings
from datetime import date, datetime
from decimal import Decimal
from enum import Enum

import sqlalchemy as sa
from sqlalchemy.dialects import registry
from sqlalchemy.dialects.mysql.pymysql import MySQLDialect_pymysql
from sqlalchemy.dialects.postgresql.psycopg2 import PGDialect_psycopg2
from sqlalchemy.ext.asyncio import AsyncEngine, AsyncSession
from sqlalchemy import orm
from sqlalchemy.orm import Session

from shop import changes, flushes, keywords, links, models, queries, repositories, selects, web

SENT = []
ANSWER_WITH_ROWS = True

# What SQLAlchemy asks a new connection.
SETTINGS = {
    "SELECT VERSION()": ("8.4.0",),
    "SELECT DATABASE()": ("shop",),
    "SELECT @@transaction_isolation": ("REPEATABLE-READ",),
    "SELECT @@sql_mode": ("ONLY_FULL_GROUP_BY,STRICT_TRANS_TABLES",),
    "SELECT @@lower_case_table_names": ("0",),
    "select pg_catalog.version()": ("PostgreSQL 17.0",),
    "select current_schema()": ("public",),
    "show transaction isolation level": ("read committed",),
    "show standard_conforming_strings": ("on",),
}


class Driver:
    """What SQLAlchemy needs of a database driver."""

    paramstyle = "pyformat"
    __version__ = "2.9.9"

    class Error(Exception):
        pass

    def connect(*args, **kwargs):
        return Connection()


for name in ["Interface", "Database", "Data", "Operational", "Integrity", "Internal", "Programming", "NotSupported"]:
    setattr(Driver, name + "Error", type(name + "Error", (Driver.Error,), {}))


class Connection:
    notices = ()

    def cursor(self, *args, **kwargs):
        return Cursor(self)

    def nothing(self, *args, **kwargs):
        pass

    def character_set_name(self):
        return "utf8mb4"

    commit = rollback = close = nothing


class Cursor:
    description = None
    # Not the key of any stored row.
    lastrowid = 7
    rowcount = 1
    arraysize = 1

    def __init__(self, connection):
        self.connection = connection
        self.rows = []

    def execute(self, statement, parameters=None):
        self.rows = [SETTINGS[statement]]
        self.description = [(str(i), None, None, None, None, None, None) for i in range(len(self.rows[0]))]

    def answer(self, statement, columns, count, first=1):
        # 1700 is what PostgreSQL calls a decimal number.
        self.description = [(name, 1700, None, None, None, None, None) for name, _ in columns]
        self.rows = [tuple(value(*c, statement, i) for c in columns) for i in range(first, first + count)]
        self.rowcount = count

    def fetchone(self):
        return self.rows.pop(0) if self.rows else None

    def fetchall(self):
        rows, self.rows = self.rows, []
        return rows

    def fetchmany(self, size=None):
        return self.fetchall()

    def close(self):
        pass


def value(name, type_, statement, number):
    if name.endswith("kind"):
        # Which class the row belongs to.
        return next((k for k in ("bank", "card") if k in statement), "payment")
    if isinstance(type_, sa.Boolean):
        return 1
    if isinstance(type_, sa.Enum):
        return type_.enums[0]
    if isinstance(type_, sa.String):
        # Unlike any argument, since an attribute that keeps its value is not written.
        return "stored"
    if isinstance(type_, sa.DateTime):
        return datetime(2026, 1, 1)
    if isinstance(type_, sa.Date):
        return date(2026, 1, 1)
    if isinstance(type_, sa.Numeric):
        return Decimal(1)
    return number


class Recorder:
    """Goes in front of a dialect."""

    supports_statement_cache = False

    @classmethod
    def import_dbapi(cls):
        return Driver

    def on_connect(self):
        return None

    def on_connect_url(self, url):
        return None

    def do_execute(self, cursor, statement, parameters, context=None):
        if statement in SETTINGS:
            return cursor.execute(statement)
        SENT.append(plain(statement))
        compiled = context and context.compiled
        columns = [(c[0] or "", c[3]) for c in compiled._result_columns] if compiled else []
        if not columns and statement.lower().startswith("select id "):
            columns = [("id", sa.Integer())]
        if columns:
            # A statement that returns what it has written returns all of it.
            writes = not statement.startswith(("SELECT", "WITH", "(SELECT", "select"))
            rows = statement.count("%(sen_counter") or statement.count("), (") + 1 if writes else 1
            count = rows if writes or ANSWER_WITH_ROWS else 0
            cursor.answer(statement, columns, count, 7 if statement.startswith("INSERT") else 1)

    def do_executemany(self, cursor, statement, parameters, context=None):
        SENT.append(plain(statement))
        cursor.rowcount = len(parameters)

    def do_ping(self, connection):
        return True


def plain(statement):
    """In one line, as the database gets it, with a question mark for each parameter."""
    statement = re.sub(r"\s+", " ", statement).strip()
    return re.sub(r"%\(\w+\)s|%s|%%", lambda m: "%" if m[0] == "%%" else "?", statement)


class MySQL(Recorder, MySQLDialect_pymysql):
    pass


class PostgreSQL(Recorder, PGDialect_psycopg2):
    def __init__(self, **options):
        super().__init__(use_native_hstore=False, **options)


registry.register("mysql.recorder", __name__, "MySQL")
registry.register("postgresql.recorder", __name__, "PostgreSQL")


def values(hint):
    if typing.get_origin(hint) is typing.Union:
        inner = [t for t in typing.get_args(hint) if t is not type(None)]
        zero = [0] if inner == [int] else []
        return [None, *zero, *values(inner[0])]
    if typing.get_origin(hint) is typing.Literal:
        return list(typing.get_args(hint))
    if typing.get_origin(hint) is list:
        some = values(typing.get_args(hint)[0])
        return [[], some[:1], (some * 2)[:2]]
    if isinstance(hint, type) and issubclass(hint, Enum):
        return list(hint)
    return {
        bool: [True, False],
        int: [1],
        str: ["", "a"],
        date: [date(2026, 1, 1)],
        datetime: [datetime(2026, 1, 1)],
    }[hint]


def call(name, function, engine, owner=None):
    global ANSWER_WITH_ROWS
    hints = typing.get_type_hints(function)
    parameters = [p for p in inspect.signature(function).parameters if p not in ("self", "session")]
    sent, problem = set(), None
    for ANSWER_WITH_ROWS in (True, False):
        for arguments in itertools.product(*[values(hints[p]) for p in parameters]):
            SENT.clear()
            try:
                run(function, engine, owner, arguments)
            except Exception as e:
                # Some insist on a row, and rightly fail without one.
                if ANSWER_WITH_ROWS:
                    problem = f"{e!r} with {arguments}"
            sent.update(SENT)
    if problem:
        raise SystemExit(f"{name} failed: {problem}")
    if not sent:
        raise SystemExit(f"{name} sent nothing")
    print(f"-- {name}")
    for statement in sorted(sent):
        print(statement)


def cases(module, engine):
    """What each function sends for each answer to its questions."""
    global ANSWER_WITH_ROWS
    ANSWER_WITH_ROWS = True
    for name, function in sorted(vars(module).items()):
        if getattr(function, "__module__", None) != module.__name__ or not inspect.isfunction(function):
            continue
        if name.startswith("_"):
            continue
        parameters = [p for p in inspect.signature(function).parameters if p != "session"]
        for answers in itertools.product([False, True], repeat=len(parameters)):
            SENT.clear()
            try:
                run(function, engine, None, answers)
            except TypeError as e:
                SENT[:] = [f"TypeError: {e}"]
            yes = [p for p, answer in zip(parameters, answers) if answer]
            print("--", f"{module.__name__.split('.')[1]}.{name}", *yes)
            for statement in SENT:
                print(statement)


def snippet(line):
    names = {**vars(sa), **vars(orm), **vars(models), "sa": sa, "datetime": datetime, "date": date}
    exec(f"def function(session: orm.Session):\n    {line}", names | {"orm": orm}, found := {})
    return found["function"]


def has_any(function):
    kinds = [p.kind for p in inspect.signature(function).parameters.values()]
    return inspect.Parameter.VAR_POSITIONAL in kinds or inspect.Parameter.VAR_KEYWORD in kinds


def run(function, engine, owner, arguments):
    if function.__module__ == web.__name__:
        web.db.session.remove()
        function(*arguments)
        return
    if not inspect.iscoroutinefunction(function):
        with Session(engine) as session:
            function(session, *arguments)
        return

    async def work():
        async with AsyncSession(AsyncEngine(engine)) as session:
            await function(owner(session), *arguments)

    asyncio.run(work())


def main(database):
    warnings.simplefilter("ignore")
    engine = sa.create_engine(f"{database}+recorder://")
    engine.connect().close()
    if sys.argv[2:] == ["cases"]:
        cases(flushes, engine)
        cases(keywords, engine)
        return
    # Many small queries, a line of code for each.
    for number, line in enumerate(open("snippets.txt"), 1):
        if not line.startswith("#"):
            call(f"snippet_{number}", snippet(line), engine)
    # The same driver answers both kinds of sessions.
    engine.dialect.is_async = True
    web.app.app_context().push()
    # Flask-SQLAlchemy would make an engine of its own.
    web.db.engines[None] = engine
    for module in (selects, queries, changes, links, repositories, web):
        short = module.__name__.split(".")[1]
        for name, member in sorted(vars(module).items()):
            if getattr(member, "__module__", None) != module.__name__ or name.startswith("_"):
                continue
            if inspect.isfunction(member):
                call(f"{short}.{name}", member, engine)
            elif inspect.isclass(member) and hasattr(member, "model"):
                for method, function in inspect.getmembers(member, inspect.iscoroutinefunction):
                    # What takes any arguments is there for the others to call.
                    if not has_any(function):
                        call(f"{name}.{method}", function, engine, member)


if __name__ == "__main__":
    # The dialects are looked up by the name of this module.
    sys.modules["record"] = sys.modules["__main__"]
    main(sys.argv[1])

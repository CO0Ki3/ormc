"""Changes that wait in the session while some of the code asks for something else.

Each function is recorded for every answer to its questions, since what matters is when
a statement is sent.
"""

from contextlib import contextmanager

from sqlalchemy import func, select, text
from sqlalchemy.orm import Session

from .models import Order, OrderLine, Tag


def count_tags(session: Session):
    return session.scalar(select(func.count(Tag.id)))


def _count(session: Session):
    return session.scalar(select(func.count(Tag.id)))


def change_or_query(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = "x"
    else:
        _count(session)
    session.commit()


def query_or_change(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        _count(session)
    else:
        order.note = "x"
    session.commit()


def change_then_query(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = "x"
    if b:
        _count(session)
    session.commit()


def change_before_branch(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        _count(session)
    session.commit()


def change_after_branch(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        _count(session)
    order.note = "x"
    session.commit()


def change_twice(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        _count(session)
    order.customer_id = 2
    if b:
        _count(session)
    session.commit()


def change_same_twice(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        session.flush()
    order.note = "y"
    session.commit()


def nested(session: Session, a: bool, b: bool, c: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = "x"
        if b:
            _count(session)
        else:
            order.customer_id = 2
    elif c:
        _count(session)
    session.commit()


def return_early(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        if b:
            _count(session)
        return
    session.commit()


def return_before_query(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = "x"
    if b:
        session.commit()
        return
    _count(session)


def explicit_flush(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = "x"
    if b:
        session.flush()
    session.commit()


def in_loop(session: Session, a: bool):
    for order in session.scalars(select(Order)).all():
        if a:
            order.note = "x"
        else:
            _count(session)
    session.commit()


def query_in_loop(session: Session, a: bool, b: bool):
    orders = session.scalars(select(Order)).all()
    line = session.get_one(OrderLine, 1)
    if a:
        line.sku = "x"
    for order in orders:
        if b:
            _count(session)
    session.commit()


def add_or_query(session: Session, a: bool):
    if a:
        session.add(Tag(label="x"))
    else:
        session.get(Order, 1)
    session.commit()


def add_then_query(session: Session, a: bool, b: bool):
    if a:
        session.add(Tag(label="x"))
    if b:
        session.get(Order, 1)
    session.commit()


def add_then_change(session: Session, a: bool):
    tag = Tag(label="x")
    session.add(tag)
    if a:
        session.flush()
    tag.label = "y"
    session.commit()


def add_late(session: Session, a: bool, b: bool):
    tag = Tag(label="x")
    if a:
        session.add(tag)
    if b:
        session.flush()
    tag.label = "y"
    session.commit()


def add_more(session: Session, a: bool, b: bool):
    order = Order(customer_id=1, total=1, placed_at=func.now())
    if b:
        order.note = "x"
    session.add(order)
    if a:
        session.flush()
    session.commit()


def delete_or_query(session: Session, a: bool):
    line = session.get_one(OrderLine, 1)
    if a:
        session.delete(line)
    else:
        _count(session)
    session.commit()


def delete_then_query(session: Session, a: bool, b: bool):
    line = session.get_one(OrderLine, 1)
    if a:
        session.delete(line)
    if b:
        _count(session)
    session.commit()


def change_then_delete(session: Session, a: bool, b: bool):
    line = session.get_one(OrderLine, 1)
    line.sku = "x"
    if a:
        _count(session)
    if b:
        session.delete(line)
    session.commit()


def change_then_rollback(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        session.rollback()
    session.commit()


def add_then_rollback(session: Session, a: bool):
    session.add(Tag(label="x"))
    if a:
        session.rollback()
    session.commit()


def change_then_close(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        session.close()
    session.commit()


def change_and_call(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        # It is a query of its own, and yet it writes what waits here.
        count_tags(session)
    session.commit()


def change_without_autoflush(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    with session.no_autoflush:
        if a:
            _count(session)
    session.commit()


def never_written(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = "x"


def read_after_commit(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        session.commit()
    return order.note


def read_twice_after_commit(session: Session, a: bool):
    order = session.get_one(Order, 1)
    session.commit()
    if a:
        order.note
    return order.note


def property_after_commit(session: Session, a: bool):
    line = session.get_one(OrderLine, 1)
    line.sku = "x"
    session.commit()
    if a:
        return line.price


def change_after_commit(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        session.commit()
    order.note = "x"
    session.commit()


def flush_one(session: Session, a: bool):
    tag, other = Tag(label="x"), Tag(label="y")
    session.add(tag)
    session.add(other)
    if a:
        session.flush([tag])
        return
    session.commit()


@contextmanager
def _committed(session: Session):
    yield session
    session.commit()


def in_context_manager(session: Session, a: bool):
    with _committed(session) as inner:
        order = inner.get_one(Order, 1)
        if a:
            order.note = "x"


def in_transaction(session: Session, a: bool):
    with session.begin():
        order = session.get_one(Order, 1)
        if a:
            order.note = "x"


def in_savepoint(session: Session, a: bool):
    order = session.get_one(Order, 1)
    order.note = "x"
    if a:
        with session.begin_nested():
            order.customer_id = 2
    session.commit()


def read_after_rollback(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        session.rollback()
    return order.note


def new_after_rollback(session: Session, a: bool):
    tag = Tag(label="x")
    session.add(tag)
    session.flush()
    if a:
        session.rollback()
    tag.label = "y"
    session.commit()


def change_after_close(session: Session, a: bool):
    order = session.get_one(Order, 1)
    if a:
        session.close()
    order.note = "x"
    session.commit()


def lazy_between_changes(session: Session, a: bool):
    line = session.get_one(OrderLine, 1)
    line.sku = "x"
    if a:
        line.order
    line.quantity = 2
    session.commit()


def text_between_changes(session: Session, a: bool):
    # Not a query for the mapping, so nothing is written before it.
    line = session.get_one(OrderLine, 1)
    line.sku = "x"
    if a:
        session.execute(text("SELECT 1"))
        session.execute(select(Tag.__table__.c.id))
    line.quantity = 2
    session.commit()


def refresh_between_changes(session: Session, a: bool):
    line = session.get_one(OrderLine, 1)
    line.sku = "x"
    if a:
        session.refresh(line)
    line.quantity = 2
    session.commit()


def children_of_new(session: Session, a: bool, b: bool):
    order = Order(customer_id=1, total=1, placed_at=func.now())
    if a:
        order.lines.append(OrderLine(sku="a", quantity=1, unit_price=1))
    if b:
        session.add(order)
    session.commit()


def children_after_flush(session: Session, a: bool):
    order = Order(customer_id=1, total=1, placed_at=func.now())
    session.add(order)
    if a:
        session.flush()
    order.tags.append(Tag(label="x"))
    session.commit()


def delete_then_keep(session: Session, a: bool):
    line = session.get_one(OrderLine, 1)
    session.delete(line)
    if a:
        session.add(line)
    session.commit()


def leave_a_round(session: Session, a: bool, b: bool):
    for label in ("x", "y"):
        if a:
            continue
        if b:
            session.execute(select(Tag.id).where(Tag.label == label))
            break
        session.add(Tag(label=label))
        session.flush()


def leave_an_inner_round(session: Session, a: bool, b: bool):
    for order in session.scalars(select(Order)).all():
        for label in ("x", "y"):
            if a:
                break
            if b:
                continue
            session.execute(select(Tag.id).where(Tag.label == label))
        order.note = "x"
    session.commit()


def list_after_commit(session: Session, a: bool):
    order = session.get_one(Order, 1)
    before = [line.sku for line in order.lines]
    if a:
        session.commit()
    return before, len(order.lines)


def parent_after_commit(session: Session, a: bool):
    line = session.get_one(OrderLine, 1)
    before = line.order.note
    if a:
        session.commit()
    return before, line.order.note


def change_one_of_two(session: Session, a: bool):
    order = session.get(Order, 1) if a else None
    if order is None:
        order = Order(status="new", total=1)
        session.add(order)
    order.note = "x"
    session.commit()


def find_or_make(session: Session, a: bool, b: bool):
    tag = session.get(Tag, 1) if a else Tag()
    tag.label = "x"
    if b:
        session.add(tag)
    session.commit()


def read_in_each_branch(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    if a:
        count = len(order.lines)
    else:
        count = len(list(order.lines))
    if b:
        count += len(order.lines)
    return count


def read_in_one_branch(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1)
    if a:
        order.note = order.customer.email + "!"
    if b:
        order.note = order.customer.email + "!"
    session.commit()


def read_of_one_of_two(session: Session, a: bool, b: bool):
    order = session.get_one(Order, 1) if a else session.get_one(Order, 2)
    if b:
        return len(order.lines)
    return [line.sku for line in order.lines]


@contextmanager
def _lock(a: bool):
    held = False
    try:
        held = bool(a)
        yield held
    finally:
        held = False


def in_lock(session: Session, a: bool):
    with _lock(a) as held:
        if not held:
            return
        session.get(Tag, 1)


def _found_or_new(session: Session, a: bool):
    tag = session.get(Tag, 1) if a else None
    if tag is None:
        tag = Tag(label="x")
        session.add(tag)
        session.flush()
    return tag


def change_again(session: Session, a: bool):
    tag = _found_or_new(session, a)
    tag.label = "y"
    session.commit()
    if a:
        tag.label = "z"
        session.commit()

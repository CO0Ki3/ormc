"""Objects that come into the session or change because of others."""

from datetime import datetime
from decimal import Decimal

from sqlalchemy.orm import Session

from .models import Customer, Order, OrderLine, Profile, Tag

DAY = datetime(2026, 1, 1)


def _order(**values):
    return Order(customer_id=1, total=Decimal(1), placed_at=DAY, **values)


def _line(**values):
    return OrderLine(sku="a", quantity=1, unit_price=Decimal(1), **values)


def append_to_new(session: Session):
    order = _order()
    order.lines.append(_line())
    session.add(order)
    session.commit()


def append_after_add(session: Session):
    order = _order()
    session.add(order)
    order.lines.append(_line())
    session.commit()


def in_constructor(session: Session):
    session.add(_order(lines=[_line()]))
    session.commit()


def parent_in_constructor(session: Session):
    session.add(_line(order=_order()))
    session.commit()


def parent_from_database(session: Session):
    order = session.get_one(Order, 1)
    session.add(_line(order=order))
    session.commit()


def parent_of_nobody(session: Session):
    # The line is not in the session, and does not get there.
    order = session.get_one(Order, 1)
    _line(order=order)
    session.commit()


def parent_attribute(session: Session):
    line = _line()
    line.order = _order()
    session.add(line)
    session.commit()


def append_to_stored(session: Session):
    order = session.get_one(Order, 1)
    order.lines.append(_line())
    session.commit()


def extend_stored(session: Session):
    order = session.get_one(Order, 1)
    order.lines.extend([_line(), _line()])
    session.commit()


def one_to_one(session: Session):
    session.add(Customer(name="a", profile=Profile(motto="b")))
    session.commit()


def grandchildren(session: Session):
    customer = Customer(name="a")
    order = Order(total=Decimal(1), placed_at=DAY)
    order.lines.append(_line())
    customer.orders.append(order)
    session.add(customer)
    session.commit()


def tag_new(session: Session):
    order = _order()
    order.tags.append(Tag(label="a"))
    session.add(order)
    session.commit()


def tag_with_stored(session: Session):
    order = session.get_one(Order, 1)
    tag = session.get_one(Tag, 1)
    order.tags.append(tag)
    session.commit()


def move_line(session: Session):
    line = session.get_one(OrderLine, 1)
    line.order = _order()
    session.commit()


def leave_order(session: Session):
    line = session.get_one(OrderLine, 1)
    line.order = None
    session.commit()


def move_in(session: Session):
    # Reads the lines first, and then writes the key of the new order into this one.
    line = session.get_one(OrderLine, 1)
    order = _order()
    session.add(order)
    order.lines.append(line)
    session.commit()


def replace_all(session: Session):
    order = session.get_one(Order, 1)
    order.tags = [Tag(label="a")]
    session.commit()


def children_not_added(session: Session):
    order = _order()
    order.lines.append(_line())
    session.commit()
    return session.get(Tag, 1)


def names_of_lines(session: Session):
    order = session.get_one(Order, 1)
    session.commit()
    return [line.sku for line in order.lines]


def set_after_commit(session: Session):
    line = session.get_one(OrderLine, 1)
    session.commit()
    line.sku = "x"
    session.commit()


def set_twice_after_commit(session: Session):
    line = session.get_one(OrderLine, 1)
    session.commit()
    line.sku = "x"
    line.quantity = 2
    session.flush()


def set_new_after_commit(session: Session):
    tag = Tag(label="x")
    session.add(tag)
    session.commit()
    tag.label = "y"
    session.commit()

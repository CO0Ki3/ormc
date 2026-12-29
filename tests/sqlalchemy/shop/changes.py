"""What writes to the database."""

from decimal import Decimal
from datetime import datetime
from typing import List, Optional

from sqlalchemy import delete, func, insert, select, update
from sqlalchemy.orm import Session

from .models import Customer, Order, OrderLine, OrderStatus, Tag


def add(session: Session, name: str, email: Optional[str]):
    customer = Customer(name=name, email=email)
    session.add(customer)
    session.commit()
    # The commit forgot the values, so this reads the row again.
    return customer.id


def add_and_refresh(session: Session, name: str):
    customer = Customer(name=name)
    session.add(customer)
    session.flush()
    session.refresh(customer)
    return customer


def add_with_children(session: Session):
    order = Order(customer_id=1, total=Decimal(1), placed_at=datetime(2026, 1, 1))
    order.lines.append(OrderLine(sku="a", quantity=1, unit_price=Decimal(1)))
    order.tags = [Tag(label="new")]
    session.add(order)
    session.commit()


def add_all(session: Session):
    session.add_all([Tag(label="a"), Tag(label="b")])
    session.commit()


def change(session: Session, order_id: int, status: Optional[OrderStatus], note: Optional[str]):
    order = session.get(Order, order_id)
    if order is None:
        return None
    if status is not None:
        order.status = status
    if note:
        order.note = note
    # Sends nothing if nothing has changed.
    session.commit()
    return order


def change_names(session: Session, customer_id: int, name: Optional[str]):
    customer = session.scalars(select(Customer).where(Customer.id == customer_id)).first()
    if customer:
        for key, value in {"name": name}.items():
            if value is not None:
                setattr(customer, key, value)
        session.commit()


def remove(session: Session, line_id: int):
    line = session.get(OrderLine, line_id)
    if line:
        session.delete(line)
        session.commit()


def remove_with_table(session: Session, tag_id: int):
    # Its rows in the table between orders and tags go first.
    session.delete(session.get_one(Tag, tag_id))
    session.commit()


def remove_cascade(session: Session, customer_id: int):
    customer = session.get(Customer, customer_id)
    if customer:
        # Reads the orders first, since they go as well.
        session.delete(customer)
        session.commit()


def merge(session: Session):
    session.merge(Tag(id=1, label="b"))
    session.commit()


def flush_before_query(session: Session):
    # The new tag is written before the query runs.
    session.add(Tag(label="new"))
    return session.scalars(select(Tag).where(Tag.label == "new")).all()


def insert_one(session: Session):
    session.execute(insert(Tag).values(label="a"))
    session.commit()


def insert_many(session: Session):
    session.execute(insert(Tag), [{"label": "a"}, {"label": "b"}])
    session.commit()


def insert_from_select(session: Session):
    labels = select(OrderLine.sku).where(OrderLine.quantity > 1)
    session.execute(insert(Tag).from_select(["label"], labels))


def update_where(session: Session, status: Optional[OrderStatus]):
    # `updated_at` is set as well, since the mapping says so.
    stmt = update(Order).where(Order.id == 1).values(status=OrderStatus.PAID, total=Order.total + 1)
    if status:
        stmt = stmt.where(Order.status == status)
    session.execute(stmt)
    session.commit()


def update_some(session: Session, note: Optional[str], status: Optional[OrderStatus]):
    values = {}
    if note is not None:
        values["note"] = note
    if status is not None:
        values["status"] = status
    if values:
        session.execute(update(Order).where(Order.id == 1).values(**values))


def update_from_subquery(session: Session):
    total = select(func.sum(OrderLine.unit_price)).where(OrderLine.order_id == Order.id).scalar_subquery()
    session.execute(update(Order).values(total=total).execution_options(synchronize_session=False))


def delete_where(session: Session, ids: List[int]):
    session.execute(delete(OrderLine).where(OrderLine.id.in_(ids)))
    session.commit()

"""Queries in the older style, with `session.query()`."""

from typing import List, Optional

from sqlalchemy import and_, desc, func, or_
from sqlalchemy.orm import Session, aliased, joinedload, lazyload

from .models import Customer, Order, OrderLine, OrderStatus, Review, Tag


def everything(session: Session):
    return session.query(Order).all()


def get(session: Session, order_id: int):
    return session.query(Order).get(order_id)


def first(session: Session, email: str):
    # Unlike `first` of a result, this one has a limit.
    return session.query(Customer).filter(Customer.email == email).first()


def one(session: Session, email: str):
    return session.query(Customer).filter_by(email=email, active=True).one_or_none()


def filter_by_after_join(session: Session):
    # The names belong to the entity that was joined last.
    return session.query(Order).join(Order.customer).filter_by(name="a").all()


def columns(session: Session):
    return session.query(Order.id, Order.status).filter(Order.id.in_([1, 2])).all()


def scalar(session: Session):
    return session.query(func.max(Order.total)).scalar()


def count(session: Session, status: OrderStatus):
    # Counts the rows of a subquery with all columns.
    return session.query(Order).filter(Order.status == status).count()


def count_function(session: Session):
    return session.query(func.count(Order.id)).filter(Order.note.isnot(None)).scalar()


def exists(session: Session, email: str):
    return session.query(session.query(Customer).filter_by(email=email).exists()).scalar()


def joins(session: Session):
    query = session.query(Order).join(Customer, Order.customer_id == Customer.id).outerjoin(Order.lines)
    return query.filter(or_(Customer.active.is_(True), OrderLine.quantity > 1)).distinct().all()


def two_entities(session: Session):
    return session.query(Order, Customer).filter(Order.customer_id == Customer.id).all()


def group(session: Session):
    query = session.query(Customer.name, func.sum(Order.total).label("total")).join(Order)
    return query.group_by(Customer.name).having(func.sum(Order.total) > 1).order_by(desc("total")).all()


def subquery(session: Session):
    newest = session.query(Order.customer_id, func.max(Order.id).label("newest")).group_by(Order.customer_id).subquery()
    return session.query(Order.id).join(newest, Order.id == newest.c.newest).all()


def in_query(session: Session):
    paid = session.query(Order.customer_id).filter(Order.status == OrderStatus.PAID)
    return session.query(Customer.id).filter(Customer.id.in_(paid)).all()


def eager(session: Session):
    return session.query(Order).options(joinedload(Order.customer), lazyload(Order.lines)).order_by(Order.id).all()


def eager_first(session: Session):
    return session.query(Order).options(joinedload(Order.lines)).order_by(Order.id.desc()).first()


def slices(session: Session):
    return session.query(Order.id).order_by(Order.id)[5:10]


def with_entities(session: Session):
    query = session.query(Order).filter(Order.total > 1)
    return query.with_entities(func.sum(Order.total)).scalar()


def unions(session: Session):
    small = session.query(Order.id).filter(Order.total < 1)
    return small.union(session.query(Order.id).filter(Order.total > 100)).all()


def many_to_many(session: Session, label: str):
    return session.query(Order.id).filter(Order.tags.any(Tag.label == label)).all()


def self_join(session: Session):
    answer = aliased(Review, name="answer")
    return session.query(Review.id).outerjoin(answer, Review.answers).filter(answer.id.is_(None)).all()


def iterate(session: Session):
    # One more query for the lines of each order.
    return [len(order.lines) for order in session.query(Order)]


def search(session: Session, name: Optional[str], email: Optional[str], active: Optional[bool], limit: int = 50):
    query = session.query(Customer)
    if name:
        query = query.filter(Customer.name.ilike(f"%{name}%"))
    if email:
        query = query.filter(Customer.email == email)
    if active is not None:
        query = query.filter(Customer.active == active)
    return query.order_by(Customer.name).limit(limit).all()


def search_count(session: Session, status: Optional[OrderStatus], with_customer: bool):
    query = session.query(Order)
    if with_customer:
        query = query.join(Order.customer).filter(Customer.active.is_(True))
    if status:
        query = query.filter(Order.status == status)
    if query.count() == 0:
        return []
    return query.offset(0).limit(10).all()


def filters_as_names(session: Session, note: Optional[str], status: Optional[OrderStatus]):
    filters = {}
    if note:
        filters["note"] = note
    if status:
        filters["status"] = status
    return session.query(Order.id).filter_by(**filters).all()


def filters_as_list(session: Session, statuses: Optional[List[OrderStatus]], note: Optional[str]):
    filters = []
    if statuses:
        filters.append(Order.status.in_(statuses))
    if note:
        filters.append(or_(Order.note == note, Order.note.is_(None)))
    return session.query(Order.id).filter(and_(True, *filters)).all()


def update(session: Session, order_id: int, status: OrderStatus):
    count = session.query(Order).filter(Order.id == order_id).update({"status": status})
    session.commit()
    return count


def update_expression(session: Session):
    query = session.query(OrderLine).filter(OrderLine.sku == "a")
    query.update({OrderLine.quantity: OrderLine.quantity + 1}, synchronize_session=False)


def delete(session: Session, order_id: int):
    session.query(OrderLine).filter_by(order_id=order_id).delete()
    session.query(Order).filter(Order.id == order_id).delete(synchronize_session=False)
    session.commit()

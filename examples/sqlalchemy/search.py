from sqlalchemy import select
from sqlalchemy.orm import Session

from models import Customer, Order


def find(session: Session, email: str | None):
    query = select(Order).where(Order.status == "paid")
    if email is not None:
        query = query.join(Order.customer).where(Customer.email == email)
    return session.scalars(query.order_by(Order.id.desc())).all()


def close(session: Session, order_id: int):
    order = session.get(Order, order_id)
    order.status = "closed"
    session.commit()

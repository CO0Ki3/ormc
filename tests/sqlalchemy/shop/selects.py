"""Queries in the style of SQLAlchemy 2, with `select()`."""

from datetime import date, datetime
from typing import List, Literal, Optional

import sqlalchemy as sa
from sqlalchemy import and_, asc, case, cast, desc, exists, extract, func, literal, not_, or_, select, text, tuple_
from sqlalchemy.orm import Session, aliased, contains_eager, joinedload, load_only, selectinload, subqueryload

from .models import BankPayment, CardPayment, Customer, Order, OrderLine, OrderStatus, Payment, Profile, Review, Tag
from .models import order_tags

# ---- one shape


def everything(session: Session):
    return session.execute(select(Order)).scalars().all()


def by_primary_key(session: Session, order_id: int):
    return session.get(Order, order_id)


def get_with_options(session: Session, order_id: int):
    return session.get(Order, order_id, options=[selectinload(Order.lines)])


def one_or_none(session: Session, email: str):
    result = session.execute(select(Customer).where(Customer.email == email))
    return result.scalar_one_or_none()


def first(session: Session):
    # The database sends all rows, `first` keeps one.
    return session.scalars(select(Order).order_by(Order.placed_at.desc())).first()


def columns(session: Session):
    return session.execute(select(Order.id, Customer.name).join(Order.customer)).all()


def labels(session: Session):
    total = (OrderLine.quantity * OrderLine.unit_price).label("total")
    return session.execute(select(OrderLine.sku.label("article"), total).order_by(total)).all()


def comparisons(session: Session):
    stmt = select(Order.id).where(Order.id != 1, Order.id > 1, Order.id >= 1, Order.id < 9, Order.id <= 9)
    return session.scalars(stmt).all()


def nulls(session: Session):
    stmt = select(Order.id).where(Order.note == None, Order.note.is_(None))  # noqa: E711
    stmt = stmt.where(Order.updated_at != None, Order.updated_at.is_not(None))  # noqa: E711
    return session.scalars(stmt).all()


def booleans(session: Session):
    stmt = select(Customer.id).where(Customer.active, ~Customer.active, not_(Customer.active))
    stmt = stmt.where(Customer.active == True, Customer.active.is_(True), Customer.active.is_(False))  # noqa: E712
    return session.scalars(stmt).all()


def identity_is_no_condition(session: Session):
    # A mistake: `is` compares in Python, and is false.
    return session.scalars(select(Order.id).where(Order.note is None)).all()


def texts(session: Session, word: str):
    stmt = select(Customer.id).where(
        Customer.name.like(f"%{word}%"),
        Customer.name.ilike(f"%{word}%"),
        Customer.name.contains(word),
        Customer.name.icontains(word),
        Customer.name.startswith(word),
        Customer.name.endswith(word),
        Customer.name.notlike(word),
        func.lower(Customer.name) == word.lower(),
    )
    return session.scalars(stmt).all()


def escaped(session: Session, word: str):
    stmt = select(Customer.id).where(Customer.name.contains(word, autoescape=True))
    return session.scalars(stmt).all()


def between(session: Session, start: date, end: date):
    stmt = select(Order.id).where(Order.placed_at.between(start, end), func.date(Order.placed_at) == start)
    return session.scalars(stmt).all()


def in_list(session: Session, statuses: List[OrderStatus]):
    stmt = select(Order.id).where(Order.status.in_(statuses), Order.status.not_in(statuses))
    return session.scalars(stmt).all()


def in_query(session: Session):
    active = select(Customer.id).where(Customer.active.is_(True))
    return session.scalars(select(Order.id).where(Order.customer_id.in_(active))).all()


def pairs(session: Session):
    stmt = select(OrderLine.id).where(tuple_(OrderLine.order_id, OrderLine.sku).in_([(1, "a"), (2, "b")]))
    return session.scalars(stmt).all()


def and_or(session: Session):
    stmt = select(Order.id).where(
        or_(Order.id == 1, and_(Order.id == 2, Order.note.is_(None))),
        (Order.id == 3) | (Order.id == 4) & (Order.id == 5),
        ~((Order.id == 6) | (Order.id == 7)),
    )
    return session.scalars(stmt).all()


def hybrid(session: Session):
    return session.scalars(select(Order.id).where(Order.is_open)).all()


def arithmetic(session: Session):
    line = OrderLine
    stmt = select(line.quantity + 1, line.quantity - 1, line.quantity * 2, line.quantity / 2, line.quantity // 2)
    return session.execute(stmt.where(line.quantity % 2 == 0, -line.quantity < 0)).all()


def concat(session: Session):
    return session.scalars(select(Customer.name + " " + Customer.email)).all()


# ---- joins


def join_relationship(session: Session, email: str):
    return session.scalars(select(Order).join(Order.customer).where(Customer.email == email)).all()


def join_entity(session: Session):
    return session.scalars(select(Order.id).join(Customer).where(Customer.active)).all()


def join_on(session: Session):
    stmt = select(Order.id, Review.stars).join(Review, and_(Review.order_id == Order.id, Review.hidden.is_(False)))
    return session.execute(stmt).all()


def join_outer(session: Session):
    stmt = select(Customer.id, Order.id).outerjoin(Customer.orders).join(Order.lines, isouter=True)
    return session.execute(stmt).all()


def join_from(session: Session):
    stmt = select(func.count(OrderLine.id)).select_from(Order).join(OrderLine, OrderLine.order_id == Order.id)
    return session.scalar(stmt)


def join_many_to_many(session: Session, label: str):
    return session.scalars(select(Order.id).join(Order.tags).where(Tag.label == label)).all()


def join_table(session: Session):
    stmt = select(Order.id).join(order_tags, order_tags.c.order_id == Order.id).where(order_tags.c.tag_id == 1)
    return session.scalars(stmt).all()


def join_alias(session: Session):
    answer = aliased(Review)
    stmt = select(Review.id, answer.id).join(answer, answer.answer_to_id == Review.id)
    return session.execute(stmt).all()


def join_missing(session: Session):
    # A mistake: every order with every customer.
    return session.scalars(select(Order.id).where(Customer.active)).all()


def relationship_is(session: Session, customer_id: int):
    customer = session.get_one(Customer, customer_id)
    return session.scalars(select(Order.id).where(Order.customer == customer)).all()


# ---- what comes along


def eager_joined(session: Session):
    stmt = select(Order).options(joinedload(Order.customer))
    return session.scalars(stmt).all()


def eager_joined_inner(session: Session):
    stmt = select(Order).options(joinedload(Order.customer, innerjoin=True), joinedload(Order.lines))
    return session.scalars(stmt).unique().all()


def eager_joined_limit(session: Session):
    # A limit counts orders and not lines, so the orders move into a subquery.
    stmt = select(Order).options(joinedload(Order.lines)).order_by(Order.id).limit(10)
    return session.scalars(stmt).unique().all()


def eager_selectin(session: Session):
    # Sends one more query for each relationship, if there are rows.
    stmt = select(Order).options(selectinload(Order.lines), selectinload(Order.tags), selectinload(Order.customer))
    return session.scalars(stmt).all()


def eager_nested(session: Session):
    stmt = select(Customer).options(selectinload(Customer.orders).selectinload(Order.lines))
    return session.scalars(stmt).all()


def eager_subquery(session: Session):
    return session.scalars(select(Order).options(subqueryload(Order.lines))).all()


def eager_contains(session: Session):
    stmt = select(Order).join(Order.customer).options(contains_eager(Order.customer)).where(Customer.active)
    return session.scalars(stmt).all()


def eager_by_mapping(session: Session):
    return session.scalars(select(Profile)).all()


def some_columns(session: Session):
    return session.scalars(select(Order).options(load_only(Order.status, Order.total))).all()


def lazy(session: Session):
    # A query for the customer of each order.
    return [order.label for order in session.scalars(select(Order))]


def dynamic_relationship(session: Session, order_id: int, stars: Optional[int]):
    order = session.get(Order, order_id)
    if order is None:
        return []
    reviews = order.reviews.filter(Review.hidden.is_(False))
    if stars is not None:
        reviews = reviews.filter(Review.stars >= stars)
    return reviews.order_by(Review.id).all()


# ---- inheritance


def inheritance_base(session: Session):
    return session.scalars(select(Payment).where(Payment.amount > 1)).all()


def inheritance_one_table(session: Session):
    return session.scalars(select(CardPayment).where(CardPayment.card_number == "1")).all()


def inheritance_own_table(session: Session):
    return session.scalars(select(BankPayment).where(BankPayment.iban == "1", BankPayment.amount > 1)).all()


# ---- groups


def count_rows(session: Session):
    return session.scalar(select(func.count()).select_from(Order))


def count_column(session: Session):
    return session.execute(select(func.count(Order.id), func.count(Order.customer_id.distinct()))).one()


def aggregates(session: Session):
    price = OrderLine.unit_price
    stmt = select(func.sum(price), func.avg(price), func.min(price), func.max(price))
    return session.execute(stmt.where(OrderLine.order_id == 1)).one()


def sum_or_zero(session: Session):
    return session.scalar(select(func.coalesce(func.sum(OrderLine.quantity), 0)))


def group(session: Session):
    count = func.count(Order.id).label("order_count")
    stmt = select(Customer.name, count).join(Customer.orders).group_by(Customer.id, Customer.name)
    return session.execute(stmt.having(func.count(Order.id) > 1).order_by(count.desc())).all()


def group_by_day(session: Session):
    day = func.date(Order.placed_at)
    return session.execute(select(day, func.count()).group_by(day).order_by(day)).all()


def group_by_part(session: Session):
    year = extract("year", Order.placed_at)
    return session.execute(select(year, func.sum(Order.total)).group_by(year)).all()


def cases(session: Session):
    size = case((Order.total > 100, "large"), (Order.total > 10, "medium"), else_="small")
    paid = func.sum(case((Order.status == OrderStatus.PAID, 1), else_=0))
    return session.execute(select(size, paid).group_by(size)).all()


def casts(session: Session):
    return session.execute(select(cast(Order.total, sa.Integer), cast(Order.id, sa.String), literal("x"))).all()


def distinct(session: Session):
    return session.scalars(select(Order.customer_id).distinct()).all()


def window(session: Session):
    rank = func.row_number().over(partition_by=Order.customer_id, order_by=Order.placed_at.desc())
    latest = select(Order.id, rank.label("rank")).subquery()
    return session.scalars(select(latest.c.id).where(latest.c.rank == 1)).all()


# ---- queries in queries


def exists_query(session: Session):
    has_lines = exists().where(OrderLine.order_id == Order.id)
    has_reviews = select(Review.id).where(Review.order_id == Order.id).exists()
    return session.scalars(select(Order.id).where(has_lines, ~has_reviews)).all()


def exists_value(session: Session, email: str):
    return session.scalar(select(exists().where(Customer.email == email)))


def any_and_has(session: Session):
    stmt = select(Order.id).where(
        Order.lines.any(OrderLine.sku == "a"),
        Order.customer.has(Customer.active),
        Order.customer.has(name="a"),
        ~Order.tags.any(),
    )
    return session.scalars(stmt).all()


def from_subquery(session: Session):
    totals = (
        select(OrderLine.order_id, func.sum(OrderLine.quantity).label("pieces"))
        .group_by(OrderLine.order_id)
        .subquery()
    )
    stmt = select(Order.id, totals.c.pieces).join(totals, totals.c.order_id == Order.id).where(totals.c.pieces > 1)
    return session.execute(stmt).all()


def scalar_subquery(session: Session):
    lines = select(func.count(OrderLine.id)).where(OrderLine.order_id == Order.id).scalar_subquery()
    return session.execute(select(Order.id, lines.label("line_count")).where(lines > 1)).all()


def common_table(session: Session):
    big = select(Order.customer_id, Order.total).where(Order.total > 100).cte("big")
    return session.execute(select(Customer.name, big.c.total).join(big, big.c.customer_id == Customer.id)).all()


def unions(session: Session):
    stmt = sa.union_all(select(Order.id).where(Order.id == 1), select(OrderLine.id).where(OrderLine.id == 2))
    return session.execute(stmt).all()


# ---- order and pages


def orders(session: Session):
    stmt = select(Order.id).order_by(
        Order.id, Order.total.asc(), desc(Order.placed_at), asc(Order.note), Order.note.desc().nulls_last()
    )
    return session.scalars(stmt).all()


def order_by_name(session: Session, sort: Literal["placed_at", "customer_id", "other"], descending: bool):
    column = getattr(Order, sort, Order.id)
    stmt = select(Order.id).order_by(column.desc() if descending else column.asc())
    return session.scalars(stmt).all()


def order_by_map(session: Session, sort: Literal["newest", "largest", "other"]):
    columns = {"newest": Order.placed_at.desc(), "largest": Order.total.desc()}
    return session.scalars(select(Order.id).order_by(columns.get(sort, Order.id.asc()))).all()


def order_by_text(session: Session, sort: Literal["status", "total"]):
    return session.scalars(select(Order.id).order_by(text(f"{sort} desc"))).all()


def page(session: Session, page: int = 1, size: int = 20):
    stmt = select(Order.id).order_by(Order.id).offset((page - 1) * size).limit(size)
    return session.scalars(stmt).all()


def only_offset(session: Session):
    return session.scalars(select(Order.id).offset(5)).all()


def page_with_count(session: Session, status: Optional[OrderStatus], page: int):
    stmt = select(Order)
    if status:
        stmt = stmt.where(Order.status == status)
    total = session.scalar(select(func.count()).select_from(stmt.subquery()))
    rows = session.scalars(stmt.order_by(Order.placed_at.desc()).offset((page - 1) * 10).limit(10)).all()
    return total, rows


def locks(session: Session, skip: bool):
    return session.scalars(select(Order).where(Order.id == 1).with_for_update(skip_locked=skip)).all()


# ---- conditions that are only sometimes there


def search(
    session: Session,
    status: Optional[OrderStatus] = None,
    email: Optional[str] = None,
    since: Optional[datetime] = None,
    limit: Optional[int] = None,
):
    stmt = select(Order)
    if status is not None:
        stmt = stmt.where(Order.status == status)
    if email:
        stmt = stmt.join(Order.customer).where(Customer.email == email)
    if since:
        stmt = stmt.where(Order.placed_at >= since)
    stmt = stmt.order_by(Order.placed_at.desc())
    # Zero is no limit here.
    if limit:
        stmt = stmt.limit(limit)
    return session.scalars(stmt).all()


def filter_list(session: Session, status: Optional[OrderStatus], name: Optional[str], active: Optional[bool]):
    filters = [Order.id > 0]
    if status:
        filters.append(Order.status == status)
    if name:
        filters.append(Customer.name.ilike(f"%{name}%"))
    if active is not None:
        filters.append(Customer.active == active)
    return session.scalars(select(Order.id).join(Order.customer).where(*filters)).all()


def filter_list_and(session: Session, status: Optional[OrderStatus], note: Optional[str]):
    conditions = []
    if status:
        conditions.append(Order.status == status)
    if note is not None:
        conditions.append(Order.note == note)
    stmt = select(Order.id)
    if conditions:
        stmt = stmt.where(and_(*conditions))
    return session.scalars(stmt).all()


def filter_list_or(session: Session, name: Optional[str], email: Optional[str]):
    alternatives = []
    if name:
        alternatives += [Customer.name == name]
    if email:
        alternatives += [Customer.email == email]
    return session.scalars(select(Customer.id).where(or_(False, *alternatives))).all()


def words(session: Session, words: List[str]):
    stmt = select(Customer.id)
    for word in words:
        stmt = stmt.where(Customer.name.ilike(f"%{word}%"))
    return session.scalars(stmt).all()


def any_word(session: Session, words: List[str]):
    stmt = select(Customer.id)
    if words:
        stmt = stmt.where(or_(*[Customer.name.ilike(f"%{word}%") for word in words]))
    return session.scalars(stmt).all()


def ternary(session: Session, mine: bool, note: Optional[str]):
    stmt = select(Order.id).where(Order.customer_id == 1 if mine else Order.customer_id != 1)
    stmt = stmt.where(Order.note == note if note else Order.note.is_(None))
    return session.scalars(stmt).all()


def always_true(session: Session, status: Optional[OrderStatus]):
    stmt = select(Order.id).where(Order.status == status if status else True, sa.true())
    return session.scalars(stmt).all()


def null_value(session: Session, note: Optional[str]):
    # `None` as a value of `==` gives `IS NULL`.
    return session.scalars(select(Order.id).where(Order.note == note, Order.note != note)).all()


def early_return(session: Session, status: Optional[OrderStatus], newest: bool):
    stmt = select(Order.id)
    if status is None:
        return session.scalars(stmt.where(Order.status != OrderStatus.SHIPPED)).all()
    elif status == OrderStatus.PAID:
        stmt = stmt.where(Order.total > 0)
    else:
        stmt = stmt.where(Order.status == status)
    return session.scalars(stmt.order_by(Order.id.desc()) if newest else stmt).all()


def _visible(stmt, hidden: bool):
    if not hidden:
        stmt = stmt.where(Review.hidden.is_(False), Review.deleted_at.is_(None))
    return stmt


def with_helper(session: Session, hidden: bool, stars: Optional[int] = None):
    stmt = _visible(select(Review.id), hidden)
    if stars is not None:
        stmt = stmt.where(Review.stars == stars)
    return session.scalars(stmt).all()


def by_field_names(session: Session, status: Optional[OrderStatus], note: Optional[str]):
    values = {"status": status, "note": note}
    stmt = select(Order.id)
    for key, value in values.items():
        if value is not None:
            stmt = stmt.where(getattr(Order, key) == value)
    return session.scalars(stmt).all()


def optional_loading(session: Session, lines: bool, customer: bool):
    stmt = select(Order)
    if lines:
        stmt = stmt.options(selectinload(Order.lines))
    if customer:
        stmt = stmt.options(joinedload(Order.customer))
    return session.scalars(stmt).all()


def raw_text(session: Session, status: OrderStatus):
    return session.execute(text("select id from orders where status = :status"), {"status": status.value}).all()

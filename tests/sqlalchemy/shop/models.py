"""A shop, with the mapping styles that real projects use."""

import enum
from datetime import datetime
from decimal import Decimal
from typing import List, Optional

from sqlalchemy import Boolean, Column, DateTime, Enum, ForeignKey, Integer, Numeric, String, Table, func
from sqlalchemy.ext.hybrid import hybrid_property
from sqlalchemy.orm import DeclarativeBase, Mapped, backref, mapped_column, relationship


class Base(DeclarativeBase):
    pass


class OrderStatus(str, enum.Enum):
    PLACED = "placed"
    PAID = "paid"
    SHIPPED = "shipped"


class TimestampMixin:
    created_at: Mapped[datetime] = mapped_column(server_default=func.now())
    updated_at: Mapped[Optional[datetime]] = mapped_column(onupdate=func.now())


order_tags = Table(
    "order_tags",
    Base.metadata,
    Column("order_id", ForeignKey("orders.id"), primary_key=True),
    Column("tag_id", ForeignKey("tags.id"), primary_key=True),
)


class Customer(TimestampMixin, Base):
    __tablename__ = "customers"

    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str] = mapped_column("full_name", String(100))
    email: Mapped[Optional[str]] = mapped_column(String(200), unique=True)
    active: Mapped[bool] = mapped_column(default=True)

    orders: Mapped[List["Order"]] = relationship(back_populates="customer", cascade="all, delete-orphan")
    profile: Mapped[Optional["Profile"]] = relationship(
        back_populates="customer", uselist=False, cascade="all, delete-orphan"
    )


class Order(TimestampMixin, Base):
    __tablename__ = "orders"

    id: Mapped[int] = mapped_column(primary_key=True)
    customer_id: Mapped[int] = mapped_column("buyer_id", ForeignKey("customers.id"))
    status: Mapped[OrderStatus] = mapped_column(Enum(OrderStatus), default=OrderStatus.PLACED)
    total: Mapped[Decimal] = mapped_column(Numeric(10, 2))
    note: Mapped[Optional[str]]
    placed_at: Mapped[datetime]

    customer: Mapped["Customer"] = relationship(back_populates="orders")
    lines: Mapped[List["OrderLine"]] = relationship(back_populates="order", order_by="OrderLine.id")
    tags: Mapped[List["Tag"]] = relationship(secondary=order_tags, back_populates="orders")

    @hybrid_property
    def is_open(self):
        return self.status != OrderStatus.SHIPPED

    @property
    def label(self) -> str:
        return f"{self.id}: {self.customer.name}"


class OrderLine(Base):
    __tablename__ = "order_lines"

    id: Mapped[int] = mapped_column(primary_key=True)
    order_id: Mapped[int] = mapped_column(ForeignKey("orders.id"))
    sku: Mapped[str]
    quantity: Mapped[int]
    unit_price: Mapped[Decimal] = mapped_column(Numeric(10, 2))

    order: Mapped["Order"] = relationship(back_populates="lines")

    @property
    def price(self):
        return self.quantity * self.unit_price


class Tag(Base):
    __tablename__ = "tags"

    id: Mapped[int] = mapped_column(primary_key=True)
    label: Mapped[str]

    orders: Mapped[List["Order"]] = relationship(secondary=order_tags, back_populates="tags")


# The older style, without types.


class Review(Base):
    __tablename__ = "reviews"

    id = Column(Integer, primary_key=True)
    order_id = Column(Integer, ForeignKey("orders.id"), nullable=False)
    answer_to_id = Column(Integer, ForeignKey("reviews.id"))
    stars = Column(Integer, nullable=False)
    text = Column(String(500))
    hidden = Column(Boolean, default=False)
    deleted_at = Column(DateTime)

    order = relationship("Order", backref=backref("reviews", lazy="dynamic"))
    answer_to = relationship("Review", remote_side=[id], backref="answers")


class Profile(Base):
    __tablename__ = "profiles"

    customer_id = Column(Integer, ForeignKey("customers.id"), primary_key=True)
    motto = Column(String(100))

    # Comes with every profile.
    customer = relationship("Customer", back_populates="profile", lazy="joined")


class Payment(Base):
    __tablename__ = "payments"

    id = Column(Integer, primary_key=True)
    order_id = Column(Integer, ForeignKey("orders.id"))
    amount = Column(Numeric(10, 2))
    kind = Column(String(20))

    order = relationship("Order")

    __mapper_args__ = {"polymorphic_on": kind, "polymorphic_identity": "payment"}


class CardPayment(Payment):
    """In the same table."""

    card_number = Column(String(20))

    __mapper_args__ = {"polymorphic_identity": "card"}


class BankPayment(Payment):
    """In its own table."""

    __tablename__ = "bank_payments"

    id = Column(Integer, ForeignKey("payments.id"), primary_key=True)
    iban = Column(String(40))

    __mapper_args__ = {"polymorphic_identity": "bank"}

"""Classes around a session, as web applications have them."""

from typing import Generic, List, Optional, Sequence, Type, TypeVar

from sqlalchemy import func, select
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.orm import selectinload

from .models import Base, Customer, Order, OrderStatus

ModelT = TypeVar("ModelT", bound=Base)


class BaseRepository(Generic[ModelT]):
    model: Type[ModelT]

    def __init__(self, session: AsyncSession):
        self.session = session

    async def get(self, id: int) -> Optional[ModelT]:
        return await self.session.get(self.model, id)

    async def find_by(self, **criteria) -> Optional[ModelT]:
        result = await self.session.execute(select(self.model).filter_by(**criteria))
        return result.scalars().first()

    async def list(self, skip: int = 0, limit: int = 100) -> Sequence[ModelT]:
        result = await self.session.execute(select(self.model).offset(skip).limit(limit))
        return result.scalars().all()

    async def count(self, *conditions) -> int:
        stmt = select(func.count()).select_from(self.model)
        if conditions:
            stmt = stmt.where(*conditions)
        return (await self.session.execute(stmt)).scalar_one()


class CustomerRepository(BaseRepository[Customer]):
    model = Customer

    async def by_email(self, email: str) -> Optional[Customer]:
        return await self.find_by(email=email)

    async def active_count(self) -> int:
        return await self.count(Customer.active.is_(True), Customer.email.is_not(None))


class OrderRepository(BaseRepository[Order]):
    model = Order

    def _base(self, detailed: bool):
        stmt = select(self.model)
        return stmt.options(selectinload(Order.lines)) if detailed else stmt

    async def search(self, status: Optional[OrderStatus], q: Optional[str], detailed: bool = False) -> List[Order]:
        stmt = self._base(detailed)
        if status:
            stmt = stmt.where(Order.status == status)
        if q and (word := q.strip()):
            stmt = stmt.where(Order.note.ilike(f"%{word}%"))
        result = await self.session.execute(stmt.order_by(Order.id))
        return list(result.scalars().all())

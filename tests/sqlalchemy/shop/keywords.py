"""Models that are made with names which they may not have."""

from sqlalchemy import Column, ForeignKey, Integer, String
from sqlalchemy.ext.associationproxy import association_proxy
from sqlalchemy.ext.declarative import declarative_base as old_base
from sqlalchemy.ext.hybrid import hybrid_property
from sqlalchemy.orm import MappedAsDataclass, DeclarativeBase, Mapped, Session, mapped_column, relationship, synonym

from .models import Tag

OldBase = old_base()


class Coloured:
    colour = Column(String(20))
    shade = None


class Shelf(Coloured, OldBase):
    __tablename__ = "shelves"
    LIMIT = 10
    id = Column(Integer, primary_key=True)
    Room = Column(String(20))
    place = synonym("Room")
    boxes = relationship("Box", back_populates="shelf")
    labels = association_proxy("boxes", "label")

    @property
    def size(self):
        return self._size

    @size.setter
    def size(self, value):
        self._size = value

    @hybrid_property
    def where(self):
        return self.Room

    @where.setter
    def where(self, value):
        self.Room = value

    def move(self):
        pass


class Box(OldBase):
    """Takes what it likes."""

    __tablename__ = "boxes"
    id = Column(Integer, primary_key=True)
    label = Column(String(20))
    shelf_id = Column(ForeignKey("shelves.id"))
    shelf = relationship("Shelf", back_populates="boxes")

    def __init__(self, title=None, **more):
        self.label = title
        self.note = more.get("note")


class Crate(OldBase):
    """Hands on what it does not know."""

    __tablename__ = "crates"
    id = Column(Integer, primary_key=True)
    label = Column(String(20))

    def __init__(self, title=None, **more):
        super().__init__(label=title, **more)


class NewBase(MappedAsDataclass, DeclarativeBase):
    pass


class Bin(NewBase):
    __tablename__ = "bins"
    id: Mapped[int] = mapped_column(init=False, primary_key=True)
    label: Mapped[str]


def _add(session, new):
    session.add(new)
    session.commit()


def right(session: Session):
    _add(session, Shelf(Room="a"))


def wrong_case(session: Session):
    _add(session, Shelf(room="a"))


def wrong_and_right(session: Session):
    _add(session, Tag(label="a", colour="red"))


def from_mixin(session: Session):
    _add(session, Shelf(colour="red"))


def plain_of_mixin(session: Session):
    _add(session, Shelf(shade="dark"))


def constant(session: Session):
    _add(session, Shelf(LIMIT=1))


def with_property(session: Session):
    _add(session, Shelf(size=1))


def with_hybrid(session: Session):
    _add(session, Shelf(where="a"))


def with_synonym(session: Session):
    _add(session, Shelf(place="a"))


def with_method(session: Session):
    _add(session, Shelf(move=1))


def own_constructor(session: Session):
    _add(session, Box(title="a", note="b"))


def handed_on(session: Session):
    _add(session, Crate(title="a"))


def handed_on_wrong(session: Session):
    _add(session, Crate(title="a", note="b"))


def as_dataclass(session: Session):
    _add(session, Bin(label="a"))


def as_dataclass_wrong(session: Session):
    _add(session, Bin(label="a", colour="red"))


def set_later(session: Session):
    # Any object of Python takes this.
    tag = Tag(label="a")
    tag.colour = "red"
    _add(session, tag)


def one_way(session: Session, a: bool):
    if a:
        _add(session, Tag(label="a"))
    else:
        _add(session, Tag(name="a"))

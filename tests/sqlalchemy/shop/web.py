"""The style of Flask-SQLAlchemy, where every model has a `query`."""

from typing import Optional

from flask import Flask
from flask_sqlalchemy import SQLAlchemy

app = Flask(__name__)
app.config["SQLALCHEMY_DATABASE_URI"] = "sqlite://"
db = SQLAlchemy(app)


class WishList(db.Model):
    """Without a name for the table, it is `wish_list`."""

    id = db.Column(db.Integer, primary_key=True)
    title = db.Column(db.String(80), nullable=False)
    public = db.Column(db.Boolean, default=False)
    wishes = db.relationship("Wish", backref="wish_list", lazy=True, cascade="all, delete")

    @classmethod
    def find(cls, title):
        return cls.query.filter_by(title=title).first()


class Wish(db.Model):
    id = db.Column(db.Integer, primary_key=True)
    wish_list_id = db.Column(db.Integer, db.ForeignKey("wish_list.id"))
    sku = db.Column(db.String(20))
    rank = db.Column(db.Integer)


def all_lists():
    return WishList.query.all()


def by_id(id: int):
    return WishList.query.get_or_404(id)


def by_title(title: str):
    return WishList.find(title)


def by_session(sku: str):
    return db.session.query(Wish).filter(Wish.sku == sku).order_by(Wish.rank.desc()).all()


def by_select():
    return db.session.execute(db.select(Wish).order_by(Wish.rank)).scalars().all()


def lazy_children(id: int):
    wish_list = db.session.get(WishList, id)
    return [wish.sku for wish in wish_list.wishes] if wish_list else []


def search(q: Optional[str], public: Optional[bool], page: int):
    query = WishList.query
    if q:
        query = query.filter(WishList.title.contains(q) | WishList.wishes.any(Wish.sku == q))
    if public is not None:
        query = query.filter_by(public=public)
    # Counts the rows as well.
    return query.order_by(WishList.id.desc()).paginate(page=page, per_page=10, error_out=False)


def count_public():
    return WishList.query.filter_by(public=True).count()


def rename(id: int, title: str):
    wish_list = WishList.query.filter_by(id=id).first_or_404()
    wish_list.title = title
    db.session.commit()


def clear(id: int):
    Wish.query.filter_by(wish_list_id=id).delete()
    db.session.commit()

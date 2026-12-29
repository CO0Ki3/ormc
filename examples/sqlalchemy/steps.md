# sqlalchemy

## The code

`models.py`

```python
from sqlalchemy import ForeignKey
from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column, relationship


class Base(DeclarativeBase):
    pass


class Customer(Base):
    __tablename__ = "customers"

    id: Mapped[int] = mapped_column(primary_key=True)
    email: Mapped[str]


class Order(Base):
    __tablename__ = "orders"

    id: Mapped[int] = mapped_column(primary_key=True)
    customer_id: Mapped[int] = mapped_column(ForeignKey("customers.id"))
    status: Mapped[str]

    customer: Mapped[Customer] = relationship()
```

`search.py`

```python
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
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file models = "examples/sqlalchemy/models.py"
file search = "examples/sqlalchemy/search.py"

@models:1 prog.file {
  package examples.sqlalchemy.models
  import sqlalchemy.ForeignKey
  import sqlalchemy.orm.DeclarativeBase
  import sqlalchemy.orm.Mapped
  import sqlalchemy.orm.mapped_column
  import sqlalchemy.orm.relationship
  @5 class Base {
    extends: DeclarativeBase
  }
  @9 class Customer {
    extends: Base
    @10 field __tablename__ = "customers" {
      static
    }
    @12 field id: Mapped<int> = mapped_column(primary_key = true) {
      static
    }
    @13 field email: Mapped<str> {
      static
    }
  }
  @16 class Order {
    extends: Base
    @17 field __tablename__ = "orders" {
      static
    }
    @19 field id: Mapped<int> = mapped_column(primary_key = true) {
      static
    }
    @20 field customer_id: Mapped<int> = mapped_column(ForeignKey("customers.id")) {
      static
    }
    @21 field status: Mapped<str> {
      static
    }
    @23 field customer: Mapped<Customer> = relationship() {
      static
    }
  }
}

@search:1 prog.file {
  package examples.sqlalchemy.search
  import sqlalchemy.select
  import sqlalchemy.orm.Session
  import models.Customer
  import models.Order
  @7 fn find(session: Session, email: str?) {
    @8 let query = select(Order).where(Order.status == "paid")
    @9 if not is(email, null) {
      @10 set query = query.join(Order.customer).where(Customer.email == email)
    }
    @11 return session.scalars(query.order_by(Order.id.desc())).all()
  }
  @14 fn close(session: Session, order_id: int) {
    @15 let order = session.get(Order, order_id)
    @16 set order.status = "closed"
    @17 do session.commit()
  }
}
```

## `find`, line 11

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Query {
  clauses: [
    Clause { guard: always, kind: Start { verb: Select } }
    Clause { guard: always, kind: Mark(2) }
    Clause { guard: always, kind: Columns([All(Entity(1))]) }
    Clause {
      guard: always
      kind: Where(Binary(Eq, Attr(Entity(1), "status"), Param("\"paid\"")))
    }
    Clause {
      guard: email != null
      kind: Join { target: Attr(Entity(1), "customer"), kind: Inner }
    }
    Clause {
      guard: email != null
      kind: Where(
        Binary(
          Eq
          Attr(Entity(0), "email")
          Choice([(email == null, Null), (always, Param("email"))])
        )
      )
    }
    Clause { guard: always, kind: Order([Modified(Desc, Attr(Entity(1), "id"))]) }
  ]
}
```

### 3. SQL tree of one case

One answer for every condition, here `email != null`, leaves one tree. Entities have become tables.

```
Select(
  Select {
    columns: [
      (Column { of: (None, Fixed("orders")), name: Fixed("id"), data: Integer }, None)
      (
        Column {
          of: (None, Fixed("orders"))
          name: Fixed("customer_id")
          data: Integer
        }
        None
      )
      (Column { of: (None, Fixed("orders")), name: Fixed("status"), data: Text }, None)
    ]
    from: [
      Join {
        left: Table { name: Fixed("orders") }
        right: Table { name: Fixed("customers") }
        on: Binary(
          Eq
          Column { of: (None, Fixed("customers")), name: Fixed("id"), data: Integer }
          Column {
            of: (None, Fixed("orders"))
            name: Fixed("customer_id")
            data: Integer
          }
        )
        kind: Inner
      }
    ]
    filter: And(
      [
        Binary(
          Eq
          Column { of: (None, Fixed("orders")), name: Fixed("status"), data: Text }
          Param("\"paid\"")
        )
        Binary(
          Eq
          Column { of: (None, Fixed("customers")), name: Fixed("email"), data: Text }
          Param("email")
        )
      ]
    )
    tail: Tail {
      orders: [
        Modified(
          Desc
          Column { of: (None, Fixed("orders")), name: Fixed("id"), data: Integer }
        )
      ]
    }
  }
)
```

### 4. SQL

MySQL:

```sql
-- if email != null
SELECT orders.id, orders.customer_id, orders.status FROM orders INNER JOIN customers ON customers.id = orders.customer_id WHERE orders.status = ? AND customers.email = ? ORDER BY orders.id DESC;
-- if email == null
SELECT orders.id, orders.customer_id, orders.status FROM orders WHERE orders.status = ? ORDER BY orders.id DESC;
```

PostgreSQL:

```sql
-- if email != null
SELECT orders.id, orders.customer_id, orders.status FROM orders JOIN customers ON customers.id = orders.customer_id WHERE orders.status = ? AND customers.email = ? ORDER BY orders.id DESC;
-- if email == null
SELECT orders.id, orders.customer_id, orders.status FROM orders WHERE orders.status = ? ORDER BY orders.id DESC;
```

## `close`, line 15

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Query {
  clauses: [
    Clause { guard: always, kind: Start { verb: Select, legacy: true } }
    Clause { guard: always, kind: Columns([All(Entity(1))]) }
    Clause {
      guard: always
      kind: Where(Binary(Eq, Attr(Entity(1), "id"), Param("order_id")))
    }
  ]
}
```

### 3. SQL tree of one case

There are no conditions, so this is the only case. Entities have become tables.

```
Select(
  Select {
    columns: [
      (
        Column { of: (None, Fixed("orders")), name: Fixed("id"), data: Integer }
        Both(Fixed("orders"), Fixed("id"))
      )
      (
        Column {
          of: (None, Fixed("orders"))
          name: Fixed("customer_id")
          data: Integer
        }
        Both(Fixed("orders"), Fixed("customer_id"))
      )
      (
        Column { of: (None, Fixed("orders")), name: Fixed("status"), data: Text }
        Both(Fixed("orders"), Fixed("status"))
      )
    ]
    from: [Table { name: Fixed("orders") }]
    filter: Binary(
      Eq
      Column { of: (None, Fixed("orders")), name: Fixed("id"), data: Integer }
      Param("order_id")
    )
    tail: Tail {  }
  }
)
```

### 4. SQL

MySQL and PostgreSQL:

```sql
SELECT orders.id AS orders_id, orders.customer_id AS orders_customer_id, orders.status AS orders_status FROM orders WHERE orders.id = ?;
```

## `close`, line 17

Another statement of the same function.

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Query {
  clauses: [
    Clause { guard: always, kind: Start { verb: Update } }
    Clause { guard: always, kind: Into(Entity(1)) }
    Clause { guard: always, kind: Set([(always, Word("status"), Param("\"closed\""))]) }
    Clause { guard: always, kind: Unsynchronized }
    Clause {
      guard: always
      kind: Where(Binary(Eq, Attr(Entity(1), "id"), Param("order.id")))
    }
  ]
}
```

### 3. SQL tree of one case

There are no conditions, so this is the only case. Entities have become tables.

```
Update {
  table: Table { name: Fixed("orders") }
  set: [
    (
      Column { of: (None, Fixed("orders")), name: Fixed("status"), data: Text }
      Param("\"closed\"")
    )
  ]
  filter: Binary(
    Eq
    Column { of: (None, Fixed("orders")), name: Fixed("id"), data: Integer }
    Param("order.id")
  )
}
```

### 4. SQL

MySQL and PostgreSQL:

```sql
UPDATE orders SET status=? WHERE orders.id = ?;
```

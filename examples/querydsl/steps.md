# querydsl

## The code

`Order.java`

```java
package shop;

import jakarta.persistence.*;
import java.time.LocalDateTime;

@Entity
@Table(name = "orders")
class Order {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    @ManyToOne(fetch = FetchType.LAZY)
    private Customer customer;

    @Enumerated(EnumType.STRING)
    private OrderStatus status;

    private LocalDateTime placedAt;
}

@Entity
class Customer {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String email;
}

enum OrderStatus {
    PLACED,
    PAID
}
```

`Search.java`

```java
package shop;

import static shop.QOrder.order;

import com.querydsl.core.BooleanBuilder;
import com.querydsl.jpa.impl.JPAQueryFactory;
import java.util.List;

class Search {
    private final JPAQueryFactory query;

    List<Order> find(String email, OrderStatus status) {
        BooleanBuilder where = new BooleanBuilder();
        if (email != null) {
            where.and(order.customer.email.eq(email));
        }
        if (status != null) {
            where.and(order.status.eq(status));
        }
        return query.selectFrom(order).where(where).orderBy(order.placedAt.desc()).fetch();
    }
}
```

## 1. Program IR

What the source says, in the same form for every language. The numbers are lines.

```
file examples/querydsl/Order.java
  6: class Order
    11: field id: Long
    14: field customer: Customer
    17: field status: OrderStatus
    19: field placedAt: LocalDateTime
  22: class Customer
    26: field id: Long
    28: field email: String
  31: enum OrderStatus
    32: constant PLACED
    33: constant PAID
file examples/querydsl/Search.java
  9: class Search
    10: field query: JPAQueryFactory
    12: fn find(email, status) {
          let where = new BooleanBuilder()
          if (email != null) {
            where.and(order.customer.email.eq(email))
          }
          if (status != null) {
            where.and(order.status.eq(status))
          }
          return query.selectFrom(order).where(where).orderBy(order.placedAt.desc()).fetch()
        }
```

## `Search.find`, line 20

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
select query
  select order
  from order: Order
  where all of
    order.customer.email = param(email)    if email != null
    order.status = param(status)    if status != null
  order by order.placedAt desc
```

### 3. SQL tree of one case

One answer for every condition, here `email != null && status != null`, leaves one tree. Entities have become tables.

```
Select(
  Select {
    columns: [
      Column { table: "o1_0", name: "id" }
      Column { table: "o1_0", name: "customer_id" }
      Column { table: "o1_0", name: "placed_at" }
      Column { table: "o1_0", name: "status" }
    ]
    from: [
      From {
        table: Table { name: TableName { name: "orders" }, alias: "o1_0" }
        joins: [
          Join {
            kind: Inner
            table: Table { name: TableName { name: "customer" }, alias: "c1_0" }
            on: Compare {
              left: Column { table: "c1_0", name: "id" }
              sign: "="
              right: Column { table: "o1_0", name: "customer_id" }
            }
          }
        ]
      }
    ]
    filter: And(
      [
        Compare {
          left: Column { table: "c1_0", name: "email" }
          sign: "="
          right: Param("email")
        }
        Compare {
          left: Column { table: "o1_0", name: "status" }
          sign: "="
          right: Param("status")
        }
      ]
    )
    orders: [
      Order { value: Column { table: "o1_0", name: "placed_at" }, descending: true }
    ]
  }
)
```

### 4. SQL

MySQL and PostgreSQL:

```sql
-- if email != null && status != null
select o1_0.id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email=? and o1_0.status=? order by o1_0.placed_at desc;
-- if email == null && status != null
select o1_0.id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.placed_at desc;
-- if email != null && status == null
select o1_0.id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email=? order by o1_0.placed_at desc;
-- if email == null && status == null
select o1_0.id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 order by o1_0.placed_at desc;
```

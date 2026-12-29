# kotlin

## The code

`Order.kt`

```kotlin
package shop

import jakarta.persistence.*

@Entity
@Table(name = "orders")
class Order(
    @Id @GeneratedValue val id: Long,
    @ManyToOne(fetch = FetchType.LAZY) val customer: Customer,
    @Enumerated(EnumType.STRING) var status: OrderStatus,
)

@Entity
class Customer(
    @Id @GeneratedValue val id: Long,
    val email: String,
)

enum class OrderStatus { PLACED, PAID }
```

`Search.kt`

```kotlin
package shop

import com.querydsl.jpa.impl.JPAQueryFactory
import shop.QOrder.order

class Search(private val query: JPAQueryFactory) {
    fun page(filter: Filter, page: Int): List<OrderRow> =
        query
            .select(Projections.constructor(OrderRow::class.java, order.id, order.customer.email))
            .from(order)
            .where(
                filter.email?.let { order.customer.email.startsWith(it) },
                order.status.eq(OrderStatus.PAID).takeIf { filter.paidOnly },
            )
            .limit(20)
            .offset(page * 20L)
            .fetch()
}

data class Filter(val email: String?, val paidOnly: Boolean)

data class OrderRow(val id: Long, val email: String)
```

## 1. Program IR

What the source says, in the same form for every language. The numbers are lines.

```
file examples/kotlin/Order.kt
  7: class Order
    8: field id: Long
    9: field customer: Customer
    10: field status: OrderStatus
  14: class Customer
    15: field id: Long
    16: field email: String
  19: enum OrderStatus
    19: constant PLACED
    19: constant PAID
file examples/kotlin/Search.kt
  6: class Search
    6: field query: JPAQueryFactory
    7: fn page(filter, page) {
          return query.select(Projections.constructor(type OrderRow, order.id, order.customer.email)).from(order).where(filter.email?.let(|it| { order.customer.email.startsWith(it) }), order.status.eq(OrderStatus.PAID).takeIf(|it| { filter.paidOnly })).limit(20).offset((page * 20)).fetch()
        }
  20: class Filter
    20: field email: String?
    20: field paidOnly: Boolean
  22: class OrderRow
    22: field id: Long
    22: field email: String
```

## `Search.page`, line 17

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
select query
  select (order.id, order.customer.email)
  from order: Order
  where startsWith(order.customer.email, param(filter.email))    if filter.email != null
  where order.status = PAID    if filter.paidOnly
  limit param(20)
  offset param(page * 20)
```

### 3. SQL tree of one case

One answer for every condition, here `filter.email != null && filter.paidOnly`, leaves one tree. Entities have become tables.

```
Select(
  Select {
    columns: [
      Column { table: "o1_0", name: "id" }
      Column { table: "c1_0", name: "email" }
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
        Like {
          value: Column { table: "c1_0", name: "email" }
          pattern: Param("filter.email%")
          escape: By(Text("!"))
        }
        Compare {
          left: Column { table: "o1_0", name: "status" }
          sign: "="
          right: Param("PAID")
        }
      ]
    )
    limit: Param("20")
    offset: Param("page * 20")
  }
)
```

### 4. SQL

MySQL:

```sql
-- if filter.email != null && !filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email like ? escape '!' limit ?,?;
-- if filter.email == null && !filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id limit ?,?;
-- if filter.email != null && filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email like ? escape '!' and o1_0.status=? limit ?,?;
-- if filter.email == null && filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.status=? limit ?,?;
```

PostgreSQL:

```sql
-- if filter.email != null && !filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email like ? escape '!' offset ? rows fetch first ? rows only;
-- if filter.email == null && !filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id offset ? rows fetch first ? rows only;
-- if filter.email != null && filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where c1_0.email like ? escape '!' and o1_0.status=? offset ? rows fetch first ? rows only;
-- if filter.email == null && filter.paidOnly
select o1_0.id,c1_0.email from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.status=? offset ? rows fetch first ? rows only;
```

# exposed

## The code

`Orders.kt`

```kotlin
package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.dao.id.*
import org.jetbrains.exposed.v1.dao.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Customers : IntIdTable("customers") {
    val email = varchar("email", 100)
}

object Orders : IntIdTable("orders") {
    val buyer = reference("buyer_id", Customers)
    val status = varchar("status", 20).default("new")
    val total = decimal("total", 10, 2)
}

class Customer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Customer>(Customers)

    var email by Customers.email
}

class Order(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Order>(Orders)

    var status by Orders.status
    var buyer by Customer referencedOn Orders.buyer
}

/** A condition that is put together. */
fun find(email: String?, status: String?) = transaction {
    val query = (Orders innerJoin Customers).select(Orders.id, Orders.total)
    if (email != null) query.andWhere { Customers.email eq email }
    if (status != null) query.andWhere { Orders.status eq status }
    query.orderBy(Orders.total to SortOrder.DESC).limit(20).toList()
}

/** One more query for each customer, and an `UPDATE` that nobody calls for. */
fun remind() = transaction {
    for (order in Order.find { Orders.status eq "open" }) {
        mail(order.buyer.email)
        order.status = "reminded"
    }
}
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file Orders = "examples/exposed/Orders.kt"

@Orders:1 prog.file {
  package shop
  import_all org.jetbrains.exposed.v1.core
  import_all org.jetbrains.exposed.v1.core.dao.id
  import_all org.jetbrains.exposed.v1.dao
  import_all org.jetbrains.exposed.v1.jdbc
  import org.jetbrains.exposed.v1.jdbc.transactions.transaction
  @33 fn find(email: String?, status: String?) {
    return transaction(lambda {
      @34 let query = Orders.innerJoin(Customers).select(Orders.id, Orders.total)
      @35 if email != null {
        do query.andWhere(lambda { do Customers.email.eq(email) })
      }
      @36 if status != null {
        do query.andWhere(lambda { do Orders.status.eq(status) })
      }
      @37 do query.orderBy(Orders.total.to(SortOrder.DESC)).limit(20).toList()
    })
  }
  @41 fn remind() {
    return transaction(lambda {
      @42 each order in Order.find(lambda { do Orders.status.eq("open") }) {
        @43 do mail(order.buyer.email)
        @44 set order.status = "reminded"
      }
    })
  }
  @9 object Customers {
    extends: IntIdTable
    super_args "customers"
    final
    @10 field email = varchar("email", 100) {
      static
    }
  }
  @13 object Orders {
    extends: IntIdTable
    super_args "orders"
    final
    @14 field buyer = reference("buyer_id", Customers) {
      static
    }
    @15 field status = varchar("status", 20).default("new") {
      static
    }
    @16 field total = decimal("total", 10, 2) {
      static
    }
  }
  @19 class Customer {
    extends: IntEntity
    super_args id
    final
    constructor Customer(id: EntityID<Int>)
    @22 field email = hole("delegated property") {
      by Customers.email
    }
    @20 object Companion {
      extends: IntEntityClass<Customer>
      super_args Customers
      final
    }
  }
  @25 class Order {
    extends: IntEntity
    super_args id
    final
    constructor Order(id: EntityID<Int>)
    @28 field status = hole("delegated property") {
      by Orders.status
    }
    @29 field buyer = hole("delegated property") {
      by Customer.referencedOn(Orders.buyer)
    }
    @26 object Companion {
      extends: IntEntityClass<Order>
      super_args Orders
      final
    }
  }
}
```

## `find`, line 37

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Select {
  from: Joined(
    Joined {
      left: Table(orders)
      kind: "INNER"
      right: Table(customers)
      on: [(customers.id, orders.buyer_id)]
      and: Nothing
    }
  )
  fields: List([(always, orders.id), (always, orders.total)])
  where: And(
    [
      (email != null, =([customers.email, Param(email)]))
      (status != null, =([orders.status, Param(status)]))
    ]
  )
  limit: Literal(Number("20"))
  order: [(always, Order(orders.total, Raw(DESC)))]
}
```

### 3. SQL tree of one case

One answer for every condition, here `email != null && status != null`, leaves one tree. Entities have become tables.

```
Select {
  from: Joined(
    Joined {
      left: Table(orders)
      kind: "INNER"
      right: Table(customers)
      on: [(customers.id, orders.buyer_id)]
      and: Nothing
    }
  )
  fields: List([(always, orders.id), (always, orders.total)])
  where: And(
    [
      (always, =([customers.email, Param(email)]))
      (always, =([orders.status, Param(status)]))
    ]
  )
  limit: Literal(Number("20"))
  order: [(always, Order(orders.total, Raw(DESC)))]
}
```

### 4. SQL

MySQL and PostgreSQL:

```sql
-- if email != null && status != null
SELECT orders.id, orders.total FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE (customers.email = ?) AND (orders.status = ?) ORDER BY orders.total DESC LIMIT 20;
-- if email == null && status != null
SELECT orders.id, orders.total FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.status = ? ORDER BY orders.total DESC LIMIT 20;
-- if email != null && status == null
SELECT orders.id, orders.total FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.email = ? ORDER BY orders.total DESC LIMIT 20;
-- if email == null && status == null
SELECT orders.id, orders.total FROM orders INNER JOIN customers ON customers.id = orders.buyer_id ORDER BY orders.total DESC LIMIT 20;
```

## `remind`, line 42

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Select { from: Table(orders), where: =([orders.status, Param("open")]) }
```

### 3. SQL tree of one case

There are no conditions, so this is the only case. Entities have become tables.

```
Select { from: Table(orders), where: =([orders.status, Param("open")]) }
```

### 4. SQL

MySQL and PostgreSQL:

```sql
SELECT orders.id, orders.buyer_id, orders.status, orders.total FROM orders WHERE orders.status = ?;
```

## `remind`, line 43

Another statement of the same function.

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
Select {
  from: Table(customers)
  where: =([customers.id, Param(each of the result of line 42.buyer)])
}
```

### 3. SQL tree of one case

There are no conditions, so this is the only case. Entities have become tables.

```
Select {
  from: Table(customers)
  where: =([customers.id, Param(each of the result of line 42.buyer)])
}
```

### 4. SQL

MySQL and PostgreSQL:

```sql
SELECT customers.id, customers.email FROM customers WHERE customers.id = ?;
```

## Calls without a query

Nobody wrote a query for these, so there are no steps in between. What they send follows from the mapping and from the object. Equal calls stand together, as in the report. This is for MySQL.

```
examples/exposed/Orders.kt:44 remind
  at the end of the transaction
  for each of the result of line 42 that changes
  UPDATE orders SET status=? WHERE id = ?
```

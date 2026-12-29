# spring-data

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

    // Loaded at once, which is the default.
    @ManyToOne
    private Courier courier;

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

@Entity
class Courier {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String name;
}

enum OrderStatus {
    PLACED,
    PAID
}
```

`OrderRepository.java`

```java
package shop;

import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

interface OrderRepository extends JpaRepository<Order, Long> {
    List<Order> findByStatusAndCustomerEmailContaining(OrderStatus status, String email);

    @Query("select o from Order o join fetch o.customer where o.placedAt is not null")
    List<Order> placed();
}
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file Order = "examples/spring-data/Order.java"
file OrderRepository = "examples/spring-data/OrderRepository.java"

prog.project {
  hibernate 6
}

@Order:1 prog.file {
  package shop
  import_all jakarta.persistence
  import java.time.LocalDateTime
  @6 class Order {
    annotation Entity
    annotation Table(name = @7 "orders")
    @11 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @10 GenerationType.IDENTITY)
    }
    @14 field customer: Customer {
      annotation ManyToOne(fetch = @13 FetchType.LAZY)
    }
    @18 field courier: Courier {
      annotation ManyToOne
    }
    @21 field status: OrderStatus {
      annotation Enumerated(@20 EnumType.STRING)
    }
    @23 field placedAt: LocalDateTime
  }
  @26 class Customer {
    annotation Entity
    @30 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @29 GenerationType.IDENTITY)
    }
    @32 field email: String
  }
  @35 class Courier {
    annotation Entity
    @39 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @38 GenerationType.IDENTITY)
    }
    @41 field name: String
  }
  @44 enum OrderStatus {
    @45 constant PLACED
    @46 constant PAID
  }
}

@OrderRepository:1 prog.file {
  package shop
  import java.util.List
  import org.springframework.data.domain.Page
  import org.springframework.data.domain.Pageable
  import org.springframework.data.jpa.repository.JpaRepository
  import org.springframework.data.jpa.repository.Query
  @9 interface OrderRepository {
    extends: JpaRepository<Order, Long>
    @10 fn findByStatusAndCustomerEmailContaining(status: OrderStatus, email: String): List<Order>
    @13 fn placed(): List<Order> {
      annotation Query(@12 "select o from Order o join fetch o.customer where o.placedAt is not null")
      no_body
    }
  }
}
```

## `OrderRepository.findByStatusAndCustomerEmailContaining`, line 10

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
select query
  from (root): Order
  left join (root).customer as (join 0): Customer
  where all of
    one of { isNull((root).status) if status == null; else (root).status = param(status) }
    like((join 0).email, param(%email%), "\\")
  select (root)
```

### 3. SQL tree of one case

One answer for every condition, here `status == null`, leaves one tree. Entities have become tables.

```
Select(
  Select {
    columns: [
      Column { table: "o1_0", name: "id" }
      Column { table: "o1_0", name: "courier_id" }
      Column { table: "o1_0", name: "customer_id" }
      Column { table: "o1_0", name: "placed_at" }
      Column { table: "o1_0", name: "status" }
    ]
    from: [
      From {
        table: Table { name: TableName { name: "orders" }, alias: "o1_0" }
        joins: [
          Join {
            kind: Left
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
        IsNull { value: Column { table: "o1_0", name: "status" } }
        Like {
          value: Column { table: "c1_0", name: "email" }
          pattern: Param("%email%")
          escape: By(Text("\\"))
        }
      ]
    )
  }
)
```

### 4. SQL

MySQL:

```sql
-- if status != null
select o1_0.id,o1_0.courier_id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 left join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.status=? and c1_0.email like ? escape '\\';
-- then for each distinct orders.courier_id that is not null and not loaded yet
select c1_0.id,c1_0.name from courier c1_0 where c1_0.id=?;
-- if status == null
select o1_0.id,o1_0.courier_id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 left join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.status is null and c1_0.email like ? escape '\\';
-- then for each distinct orders.courier_id that is not null and not loaded yet
select c1_0.id,c1_0.name from courier c1_0 where c1_0.id=?;
```

PostgreSQL:

```sql
-- if status != null
select o1_0.id,o1_0.courier_id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 left join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.status=? and c1_0.email like ? escape '\';
-- then for each distinct orders.courier_id that is not null and not loaded yet
select c1_0.id,c1_0.name from courier c1_0 where c1_0.id=?;
-- if status == null
select o1_0.id,o1_0.courier_id,o1_0.customer_id,o1_0.placed_at,o1_0.status from orders o1_0 left join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.status is null and c1_0.email like ? escape '\';
-- then for each distinct orders.courier_id that is not null and not loaded yet
select c1_0.id,c1_0.name from courier c1_0 where c1_0.id=?;
```

## `OrderRepository.placed`, line 13

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
select query
  from o: Order
  inner join o.customer
  fetch the last join
  select o
  where isNotNull(o.placedAt)
```

### 3. SQL tree of one case

There are no conditions, so this is the only case. Entities have become tables.

```
Select(
  Select {
    columns: [
      Column { table: "o1_0", name: "id" }
      Column { table: "o1_0", name: "courier_id" }
      Column { table: "c1_0", name: "id" }
      Column { table: "c1_0", name: "email" }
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
    filter: IsNull { value: Column { table: "o1_0", name: "placed_at" }, not: true }
  }
)
```

### 4. SQL

MySQL and PostgreSQL:

```sql
select o1_0.id,o1_0.courier_id,c1_0.id,c1_0.email,o1_0.placed_at,o1_0.status from orders o1_0 join customer c1_0 on c1_0.id=o1_0.customer_id where o1_0.placed_at is not null;
-- then for each distinct orders.courier_id that is not null and not loaded yet
select c1_0.id,c1_0.name from courier c1_0 where c1_0.id=?;
```

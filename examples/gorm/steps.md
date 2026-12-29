# gorm

## The code

`models.go`

```go
package shop

import "gorm.io/gorm"

type Customer struct {
	ID    uint
	Email string
}

type Order struct {
	gorm.Model
	CustomerID uint
	Customer   Customer
	Status     string
	Total      int64
}
```

`search.go`

```go
package shop

import "gorm.io/gorm"

// Page counts and finds with the same query, so both have its conditions.
func Page(db *gorm.DB, status string) (orders []Order, count int64, err error) {
	query := db.Model(&Order{}).Where("total > ?", 0)
	if status != "" {
		query = query.Where("status = ?", status)
	}
	if err = query.Count(&count).Error; err != nil {
		return
	}
	err = query.Joins("Customer").Order("orders.id").Limit(20).Find(&orders).Error
	return
}

// Pay is refused by GORM for an order without a key.
func Pay(db *gorm.DB, order *Order) error {
	return db.Model(order).Omit("Customer").Update("status", "PAID").Error
}
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file models = "examples/gorm/models.go"
file search = "examples/gorm/search.go"

@models:1 prog.file {
  package shop
  import `gorm.io/gorm`
  @5 class Customer {
    @6 field ID: uint
    @7 field Email: string
  }
  @10 class Order {
    extends: gorm.Model
    @11 field Model: gorm.Model
    @12 field CustomerID: uint
    @13 field Customer: Customer
    @14 field Status: string
    @15 field Total: int64
  }
}

@search:1 prog.file {
  package shop
  import `gorm.io/gorm`
  @6 fn Page(db: gorm.DB?, status: string): Tuple<Array<Order>, int64, error> {
    let orders: Array<Order> = null as Array<Order>
    let count: int64 = 0
    let err: error = null as error
    @7 let query = db.Model(`&`(new Order())).Where("total > ?", 0)
    @8 if status != "" {
      @9 set query = query.Where("status = ?", status)
    }
    @11 set err = query.Count(`&`(count)).Error
    @11 if err != null {
      @12 return [orders, count, err]
    }
    @14 set err = query.Joins("Customer").Order("orders.id").Limit(20).Find(`&`(orders)).Error
    @15 return [orders, count, err]
  }
  @19 fn Pay(db: gorm.DB?, order: Order?): error {
    @20 return db.Model(order).Omit("Customer").Update("status", "PAID").Error
  }
}
```

## `Page`, line 11

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
[
  Step {
    guard: always
    kind: Model(
      Rows {
        model: Order in orders
        rows: [
          (
            always
            Row { values: [Value { name: "ID", there: never, arg: Param("ID{}") }] }
          )
        ]
        name: "Order{} 1"
      }
    )
  }
  Step {
    guard: always
    kind: Where(And, [Text { text: [Fixed("total > ?")], args: [Param("0")] }])
  }
  Step {
    guard: status != ""
    kind: Where(And, [Text { text: [Fixed("status = ?")], args: [Param("status")] }])
  }
  Step { guard: always, kind: Run(Count) }
]
```

### 4. SQL

MySQL:

```sql
-- if status != ""
SELECT count(*) FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL;
-- if status == ""
SELECT count(*) FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL;
```

PostgreSQL:

```sql
-- if status != ""
SELECT count(*) FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL;
-- if status == ""
SELECT count(*) FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL;
```

## `Page`, line 14

Another statement of the same function.

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
[
  Step {
    guard: always
    kind: Model(
      Rows {
        model: Order in orders
        rows: [
          (
            always
            Row { values: [Value { name: "ID", there: never, arg: Param("ID{}") }] }
          )
        ]
        name: "Order{} 1"
      }
    )
  }
  Step {
    guard: always
    kind: Where(And, [Text { text: [Fixed("total > ?")], args: [Param("0")] }])
  }
  Step {
    guard: status != ""
    kind: Where(And, [Text { text: [Fixed("status = ?")], args: [Param("status")] }])
  }
  Step { guard: always, kind: Run(Count) }
  Step {
    guard: the error of line 11 == null
    kind: Join {
      text: [Fixed("Customer")]
      relations: [
        Relation {
          name: "Customer"
          way: BelongsTo
          to: Customer in customers
          references: [
            Reference {
              primary: Ok(
                Field {
                  name: "ID"
                  column: "id"
                  path: ["ID"]
                  primary: true
                  readable: true
                  creatable: true
                  updatable: true
                  whole: true
                }
              )
              foreign: Field {
                name: "CustomerID"
                column: "customer_id"
                path: ["CustomerID"]
                readable: true
                creatable: true
                updatable: true
                whole: true
              }
            }
          ]
        }
      ]
    }
  }
  Step { guard: the error of line 11 == null, kind: Order([Fixed("orders.id")]) }
  Step { guard: the error of line 11 == null, kind: Limit(Known(20)) }
  Step {
    guard: the error of line 11 == null
    kind: Run(Query(Rows { model: Order in orders, list: true, name: "orders" }))
  }
]
```

### 4. SQL

MySQL:

```sql
-- if status != ""
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`Customer`.`id` AS `Customer__id`,`Customer`.`email` AS `Customer__email` FROM `orders` LEFT JOIN `customers` `Customer` ON `orders`.`customer_id` = `Customer`.`id` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL ORDER BY orders.id LIMIT ?;
-- if status == ""
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`Customer`.`id` AS `Customer__id`,`Customer`.`email` AS `Customer__email` FROM `orders` LEFT JOIN `customers` `Customer` ON `orders`.`customer_id` = `Customer`.`id` WHERE total > ? AND `orders`.`deleted_at` IS NULL ORDER BY orders.id LIMIT ?;
```

PostgreSQL:

```sql
-- if status != ""
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","Customer"."id" AS "Customer__id","Customer"."email" AS "Customer__email" FROM "orders" LEFT JOIN "customers" "Customer" ON "orders"."customer_id" = "Customer"."id" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL ORDER BY orders.id LIMIT $3;
-- if status == ""
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","Customer"."id" AS "Customer__id","Customer"."email" AS "Customer__email" FROM "orders" LEFT JOIN "customers" "Customer" ON "orders"."customer_id" = "Customer"."id" WHERE total > $1 AND "orders"."deleted_at" IS NULL ORDER BY orders.id LIMIT $2;
```

## `Pay`, line 20

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
[
  Step {
    guard: always
    kind: Model(
      Rows {
        model: Order in orders
        rows: [
          (
            always
            Row {
              values: [Value { name: "ID", there: always, arg: Param("order.ID") }]
            }
          )
        ]
        name: "order"
      }
    )
  }
  Step { guard: always, kind: Omit([Name(always, [Fixed("Customer")])]) }
  Step {
    guard: always
    kind: Run(
      Update {
        values: Rows(
          Rows {
            rows: [
              (
                always
                Row {
                  values: [
                    Value { name: "status", there: always, arg: Param("\"PAID\"") }
                  ]
                  map: true
                }
              )
            ]
            name: "a map"
          }
        )
      }
    )
  }
]
```

### 4. SQL

MySQL:

```sql
UPDATE `orders` SET `status`=?,`updated_at`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?;
```

PostgreSQL:

```sql
UPDATE "orders" SET "status"=$1,"updated_at"=$2 WHERE "orders"."deleted_at" IS NULL AND "id" = $3;
```

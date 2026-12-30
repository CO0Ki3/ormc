# order

## The code

`Checkout.java`

```java
package shop;

import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Propagation;
import org.springframework.transaction.annotation.Transactional;

@Service
class Journal {
    private final Entries entries;

    Journal(Entries entries) {
        this.entries = entries;
    }

    // It stays even if the checkout fails later.
    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void write(String text) {
        entries.save(new Entry(text));
    }
}

@Service
class Checkout {
    private final Carts carts;
    private final Products products;
    private final Journal journal;

    Checkout(Carts carts, Products products, Journal journal) {
        this.carts = carts;
        this.products = products;
        this.journal = journal;
    }

    @Transactional
    public void order(Long id, boolean checksStock) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.close();
        for (CartItem item : cart.getItems()) {
            item.getProduct().take(item.getAmount());
        }
        journal.write("order " + id);
        // The query has to see the new stock, so everything that waits is written before it.
        if (checksStock && !products.findByStockLessThan(0).isEmpty()) {
            throw new IllegalStateException("sold out");
        }
    }

    // Nothing of this is written.
    @Transactional(readOnly = true)
    public void look(Long id) {
        carts.findById(id).orElseThrow().close();
    }
}
```

`Shop.java`

```java
package shop;

import jakarta.persistence.*;
import java.util.ArrayList;
import java.util.List;
import org.springframework.data.jpa.repository.JpaRepository;

@Entity
class Cart {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String status;

    @OneToMany(mappedBy = "cart", cascade = CascadeType.ALL, orphanRemoval = true)
    private List<CartItem> items = new ArrayList<>();

    List<CartItem> getItems() {
        return items;
    }

    void close() {
        this.status = "closed";
    }
}

@Entity
class CartItem {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private int amount;

    @ManyToOne(fetch = FetchType.LAZY)
    private Cart cart;

    @ManyToOne(fetch = FetchType.LAZY)
    private Product product;

    int getAmount() {
        return amount;
    }

    Product getProduct() {
        return product;
    }
}

@Entity
class Product {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private int stock;

    @Version
    private long version;

    void take(int amount) {
        this.stock -= amount;
    }
}

@Entity
class Entry {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String text;

    Entry(String text) {
        this.text = text;
    }
}

interface Carts extends JpaRepository<Cart, Long> {}

interface Products extends JpaRepository<Product, Long> {
    List<Product> findByStockLessThan(int stock);
}

interface Entries extends JpaRepository<Entry, Long> {}
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file Checkout = "examples/order/Checkout.java"
file Shop = "examples/order/Shop.java"

prog.project {
  hibernate 6
}

@Checkout:1 prog.file {
  package shop
  import org.springframework.stereotype.Service
  import org.springframework.transaction.annotation.Propagation
  import org.springframework.transaction.annotation.Transactional
  @7 class Journal {
    annotation Service
    @11 constructor Journal(entries: Entries) {
      @12 set this.entries = entries
    }
    @9 field entries: Entries
    @17 fn write(text: String): void {
      annotation Transactional(propagation = @16 Propagation.REQUIRES_NEW)
      @18 do entries.save(new Entry(text))
    }
  }
  @22 class Checkout {
    annotation Service
    @28 constructor Checkout(carts: Carts, products: Products, journal: Journal) {
      @29 set this.carts = carts
      @30 set this.products = products
      @31 set this.journal = journal
    }
    @24 field carts: Carts
    @25 field products: Products
    @26 field journal: Journal
    @35 fn order(id: Long, checksStock: boolean): void {
      annotation Transactional
      @36 let cart: Cart = carts.findById(id).orElseThrow()
      @37 do cart.close()
      @38 each item in cart.getItems() {
        @39 do item.getProduct().take(item.getAmount())
      }
      @41 do journal.write("order " + id)
      @43 if checksStock and not products.findByStockLessThan(0).isEmpty() {
        @44 throw new IllegalStateException("sold out")
      }
    }
    @50 fn look(id: Long): void {
      annotation Transactional(readOnly = @49 true)
      @51 do carts.findById(id).orElseThrow().close()
    }
  }
}

@Shop:1 prog.file {
  package shop
  import_all jakarta.persistence
  import java.util.ArrayList
  import java.util.List
  import org.springframework.data.jpa.repository.JpaRepository
  @8 class Cart {
    annotation Entity
    @12 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @11 GenerationType.IDENTITY)
    }
    @14 field status: String
    @17 field items: List<CartItem> = new ArrayList() {
      annotation OneToMany(mappedBy = @16 "cart", cascade = @16 CascadeType.ALL, orphanRemoval = @16 true)
    }
    @19 fn getItems(): List<CartItem> {
      @20 return items
    }
    @23 fn close(): void {
      @24 set this.status = "closed"
    }
  }
  @28 class CartItem {
    annotation Entity
    @32 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @31 GenerationType.IDENTITY)
    }
    @34 field amount: int
    @37 field cart: Cart {
      annotation ManyToOne(fetch = @36 FetchType.LAZY)
    }
    @40 field product: Product {
      annotation ManyToOne(fetch = @39 FetchType.LAZY)
    }
    @42 fn getAmount(): int {
      @43 return amount
    }
    @46 fn getProduct(): Product {
      @47 return product
    }
  }
  @51 class Product {
    annotation Entity
    @55 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @54 GenerationType.IDENTITY)
    }
    @57 field stock: int
    @60 field version: long {
      annotation Version
    }
    @62 fn take(amount: int): void {
      @63 set this.stock = this.stock - amount
    }
  }
  @67 class Entry {
    annotation Entity
    @75 constructor Entry(text: String) {
      @76 set this.text = text
    }
    @71 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @70 GenerationType.IDENTITY)
    }
    @73 field text: String
  }
  @80 interface Carts {
    extends: JpaRepository<Cart, Long>
  }
  @82 interface Products {
    extends: JpaRepository<Product, Long>
    @83 fn findByStockLessThan(stock: int): List<Product>
  }
  @86 interface Entries {
    extends: JpaRepository<Entry, Long>
  }
}
```

## `Checkout.order`, line 38

### 4. SQL

MySQL and PostgreSQL:

```sql
select i1_0.cart_id,i1_0.id,i1_0.amount,i1_0.product_id from cart_item i1_0 where i1_0.cart_id=?;
```

## `Checkout.order`, line 39

Another statement of the same function.

### 4. SQL

MySQL and PostgreSQL:

```sql
select p1_0.id,p1_0.stock,p1_0.version from product p1_0 where p1_0.id=?;
```

## `Products.findByStockLessThan`, line 83

### 2. Query IR

What the code did to the query, in order. A part that is only sometimes there keeps its condition.

```
select query
  from (root): Product
  where (root).stock < param(stock)
  select (root)
```

### 3. SQL tree of one case

There are no conditions, so this is the only case. Entities have become tables.

```
Select(
  Select {
    columns: [
      Column { table: "p1_0", name: "id" }
      Column { table: "p1_0", name: "stock" }
      Column { table: "p1_0", name: "version" }
    ]
    from: [From { table: Table { name: TableName { name: "product" }, alias: "p1_0" } }]
    filter: Compare {
      left: Column { table: "p1_0", name: "stock" }
      sign: "<"
      right: Param("stock")
    }
  }
)
```

### 4. SQL

MySQL and PostgreSQL:

```sql
select p1_0.id,p1_0.stock,p1_0.version from product p1_0 where p1_0.stock<?;
```

## Calls without a query

Nobody wrote a query for these, so there are no steps in between. What they send follows from the mapping and from the object. Equal calls stand together, as in the report. This is for MySQL.

```
Entries.save
  insert into entry (text) values (?)
  called in examples/order/Checkout.java:18

Carts.findById
  select c1_0.id,c1_0.status from cart c1_0 where c1_0.id=?
  called in examples/order/Checkout.java:36, 51

examples/order/Checkout.java:43 Checkout.order
  before this query
  if checksStock
  if status of cart changed
  update cart set status=? where id=?
  if checksStock
  for each of products whose stock changed
  update product set stock=?,version=? where id=? and version=?

examples/order/Checkout.java:35 Checkout.order
  at the end of the transaction
  if !checksStock
  if status of cart changed
  update cart set status=? where id=?
  if !checksStock
  for each of products whose stock changed
  update product set stock=?,version=? where id=? and version=?
```

## The order

What each function sends with all that it calls, in the order in which it is sent. This is what `ormc --order` prints.

```
What gets one object by its id is not sent if the session has that object already. A query asks
for `is null` instead if its argument is null. After an error nothing more is sent, which the
conditions do not repeat.

examples/order/Checkout.java:17 Journal.write
  in one transaction
  Checkout.java:18  insert into entry (text)

examples/order/Checkout.java:35 Checkout.order
  in one transaction
  Checkout.java:36  select c1_0.id,c1_0.status from cart c1_0 where c1_0.id=?
  Checkout.java:38  select ... from cart_item i1_0 where i1_0.cart_id=?  -- if carts.findById(id).orElseThrow().items is not loaded yet
  for each of carts.findById(id).orElseThrow().items
    Checkout.java:39  select ... from product p1_0 where p1_0.id=?  -- for each distinct cart_item.product_id that is not null and not loaded yet
  in a transaction of its own, Journal.write
    Checkout.java:18  insert into entry (text)
  before this query
    if checksStock
      Checkout.java:37  update cart set status=? where id=?  -- if status of cart changed
      Checkout.java:39  update product set stock=?,version=? where id=? and version=?  -- for each of products whose stock changed
  if checksStock
    Checkout.java:43  select ... from product p1_0 where p1_0.stock<?
  at the end of the transaction
    if !checksStock
      Checkout.java:37  update cart set status=? where id=?  -- if status of cart changed
      Checkout.java:39  update product set stock=?,version=? where id=? and version=?  -- for each of products whose stock changed

examples/order/Checkout.java:50 Checkout.look
  in one transaction that only reads
  Checkout.java:51  select c1_0.id,c1_0.status from cart c1_0 where c1_0.id=?
  note: nothing is written at the end, since the transaction only reads

3 functions
```

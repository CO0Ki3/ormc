# calls

## The code

`Cart.java`

```java
package shop;

import jakarta.persistence.*;
import java.util.ArrayList;
import java.util.List;

@Entity
class Cart {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String owner;

    @OneToMany(mappedBy = "cart", cascade = CascadeType.ALL, orphanRemoval = true)
    private List<CartItem> items = new ArrayList<>();

    void add(CartItem item) {
        items.add(item);
    }

    void giveTo(String owner) {
        this.owner = owner;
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

    CartItem(Cart cart, int amount) {
        this.cart = cart;
        this.amount = amount;
    }
}
```

`CartService.java`

```java
package shop;

import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.transaction.annotation.Transactional;

interface Carts extends JpaRepository<Cart, Long> {}

@Transactional
class CartService {
    private final Carts carts;

    CartService(Carts carts) {
        this.carts = carts;
    }

    // New for sure, and without items.
    Cart open() {
        return carts.save(new Cart());
    }

    // New as well, but with an item.
    Cart openWith(int amount) {
        Cart cart = new Cart();
        cart.add(new CartItem(cart, amount));
        return carts.save(cart);
    }

    // It comes from the same transaction, so nothing is selected before the update.
    void give(Long id, String owner) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.giveTo(owner);
        carts.save(cart);
    }

    // Nobody knows where this one comes from.
    void store(Cart cart) {
        carts.save(cart);
    }

    void drop(Long id) {
        carts.deleteById(id);
    }

    Cart show(Long id) {
        return carts.findById(id).orElseThrow();
    }
}
```

## 1. Program IR

What the source says, in the same form for every language. This is what `ormc --emit prog` writes. `@` and a number is the line in the source.

```
oir 1
use prog = 1

file Cart = "examples/calls/Cart.java"
file CartService = "examples/calls/CartService.java"

prog.project {
  hibernate 6
}

@Cart:1 prog.file {
  package shop
  import_all jakarta.persistence
  import java.util.ArrayList
  import java.util.List
  @7 class Cart {
    annotation Entity
    @11 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @10 GenerationType.IDENTITY)
    }
    @13 field owner: String
    @16 field items: List<CartItem> = new ArrayList() {
      annotation OneToMany(mappedBy = @15 "cart", cascade = @15 CascadeType.ALL, orphanRemoval = @15 true)
    }
    @18 fn add(item: CartItem): void {
      @19 do items.add(item)
    }
    @22 fn giveTo(owner: String): void {
      @23 set this.owner = owner
    }
  }
  @27 class CartItem {
    annotation Entity
    @38 constructor CartItem(cart: Cart, amount: int) {
      @39 set this.cart = cart
      @40 set this.amount = amount
    }
    @31 field id: Long {
      annotation Id
      annotation GeneratedValue(strategy = @30 GenerationType.IDENTITY)
    }
    @33 field amount: int
    @36 field cart: Cart {
      annotation ManyToOne(fetch = @35 FetchType.LAZY)
    }
  }
}

@CartService:1 prog.file {
  package shop
  import org.springframework.data.jpa.repository.JpaRepository
  import org.springframework.transaction.annotation.Transactional
  @6 interface Carts {
    extends: JpaRepository<Cart, Long>
  }
  @8 class CartService {
    annotation Transactional
    @12 constructor CartService(carts: Carts) {
      @13 set this.carts = carts
    }
    @10 field carts: Carts
    @17 fn open(): Cart {
      @18 return carts.save(new Cart())
    }
    @22 fn openWith(amount: int): Cart {
      @23 let cart: Cart = new Cart()
      @24 do cart.add(new CartItem(cart, amount))
      @25 return carts.save(cart)
    }
    @29 fn give(id: Long, owner: String): void {
      @30 let cart: Cart = carts.findById(id).orElseThrow()
      @31 do cart.giveTo(owner)
      @32 do carts.save(cart)
    }
    @36 fn store(cart: Cart): void {
      @37 do carts.save(cart)
    }
    @40 fn drop(id: Long): void {
      @41 do carts.deleteById(id)
    }
    @44 fn show(id: Long): Cart {
      @45 return carts.findById(id).orElseThrow()
    }
  }
}
```

## Calls without a query

Nobody wrote a query for these, so there are no steps in between. What they send follows from the mapping and from the object. Equal calls stand together, as in the report. This is for MySQL.

```
Carts.save
  insert into cart (owner) values (?)
  called in examples/calls/CartService.java:18

Carts.save
  insert into cart (owner) values (?)
  then for each new one of cart.items
  insert into cart_item (amount,cart_id) values (?,?)
  called in examples/calls/CartService.java:25

Carts.findById
  select c1_0.id,c1_0.owner from cart c1_0 where c1_0.id=?
  called in examples/calls/CartService.java:30, 45

Carts.save
  for each new one of cart.items
  insert into cart_item (amount,cart_id) values (?,?)
  then if something in cart changed
  update cart set owner=? where id=?
  then for each of cart.items that changed
  update cart_item set amount=?,cart_id=? where id=?
  then for each one that is no longer in cart.items
  delete from cart_item where id=?
  called in examples/calls/CartService.java:32

Carts.save
  if cart is not new
  select c1_0.id,c1_0.owner,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
  then for each new one of cart.items
  insert into cart_item (amount,cart_id) values (?,?)
  then if something in cart changed
  update cart set owner=? where id=?
  then for each of cart.items that changed
  update cart_item set amount=?,cart_id=? where id=?
  then for each one that is no longer in cart.items
  delete from cart_item where id=?
  if cart is new
  insert into cart (owner) values (?)
  then for each new one of cart.items
  insert into cart_item (amount,cart_id) values (?,?)
  called in examples/calls/CartService.java:37

Carts.deleteById
  select c1_0.id,c1_0.owner from cart c1_0 where c1_0.id=?
  then if there is such a row
  select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
  then for each of cart.items
  delete from cart_item where id=?
  then if there is such a row
  delete from cart where id=?
  called in examples/calls/CartService.java:41
```

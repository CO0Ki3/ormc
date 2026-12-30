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

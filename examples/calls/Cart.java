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

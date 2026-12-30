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

    // Nobody saves this one, but the end of the transaction writes it.
    void rename(Long id, String owner) {
        carts.findById(id).orElseThrow().giveTo(owner);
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

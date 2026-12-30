package shop.flushes;

import java.util.*;
import org.springframework.stereotype.Controller;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

/** Answers requests, and has no transaction. The session is only there as long as a request. */
@Controller
public class Pages {
    private final Carts carts;
    private final CartItems items;
    private final Finds finds;

    Pages(Carts carts, CartItems items, Finds finds) {
        this.carts = carts;
        this.items = items;
        this.finds = finds;
    }

    public String one(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return item.getProduct().getName();
    }

    public Long onlyItsId(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return item.getProduct().getId();
    }

    public int size(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        return cart.getItems().size();
    }

    public List<String> ownersOfAll() {
        return items.findAll().stream().map(item -> item.getCart().getOwner()).toList();
    }

    public String foundByAnother(Long id) {
        CartItem item = finds.item(id);
        return item.getProduct().getName();
    }

    public List<CartView> viewsOfAnother() {
        return finds.open().stream().map(CartView::from).toList();
    }

    public String loadedByAnother(Long id) {
        CartItem item = finds.itemWithProduct(id);
        return item.getProduct().getName();
    }

    public int nameAndSize(Long id) {
        Cart cart = finds.renamed(id);
        return cart.getItems().size();
    }
}

@Service
@Transactional
class Finds {
    private final Carts carts;
    private final CartItems items;

    Finds(Carts carts, CartItems items) {
        this.carts = carts;
        this.items = items;
    }

    public CartItem item(Long id) {
        return items.findById(id).orElseThrow();
    }

    public List<Cart> open() {
        return carts.findByStatus("open");
    }

    public CartItem itemWithProduct(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        item.getProduct().getName();
        return item;
    }

    public Cart renamed(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("x");
        return cart;
    }
}

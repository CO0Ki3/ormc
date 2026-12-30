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

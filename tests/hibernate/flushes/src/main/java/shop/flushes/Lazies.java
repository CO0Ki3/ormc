package shop.flushes;

import jakarta.persistence.EntityManager;
import jakarta.persistence.PersistenceContext;
import java.util.*;
import java.util.stream.Collectors;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

/** What is loaded when the code reads it. */
@Service
@Transactional(readOnly = true)
public class Lazies {
    private final Carts carts;
    private final CartItems items;
    private final Bills bills;
    private final Shelves shelves;
    private final Parcels parcels;
    private final Products products;
    private final CartReads reads;
    @PersistenceContext private EntityManager manager;

    Lazies(Carts carts, CartItems items, Bills bills, Shelves shelves, Parcels parcels, Products products, CartReads reads) {
        this.carts = carts;
        this.items = items;
        this.bills = bills;
        this.shelves = shelves;
        this.parcels = parcels;
        this.products = products;
        this.reads = reads;
    }

    // ---- one object

    public String one(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return item.getProduct().getName();
    }

    public Long onlyItsId(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return item.getProduct().getId();
    }

    public boolean onlyIfThere(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return item.getProduct() != null;
    }

    public String twice(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        String name = item.getProduct().getName();
        int stock = item.getProduct().getStock();
        return name + stock;
    }

    public String knownBefore(Long id, Long product) {
        Product known = products.findById(product).orElseThrow();
        CartItem item = items.findById(id).orElseThrow();
        return known.getName() + item.getProduct().getName();
    }

    public String ifWanted(Long id, boolean wanted) {
        CartItem item = items.findById(id).orElseThrow();
        if (wanted) {
            return item.getProduct().getName();
        }
        return "";
    }

    public String oneOfOne(Long id) {
        Parcel parcel = parcels.findById(id).orElseThrow();
        return parcel.getReceipt().getText();
    }

    public String upAndUp(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return item.getCart().getOwner() + item.getProduct().getName();
    }

    public String byHelper(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        return nameOf(item);
    }

    private String nameOf(CartItem item) {
        return item.getProduct().getName();
    }

    // ---- one collection

    public int size(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        return cart.getItems().size();
    }

    public boolean isEmpty(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        return cart.getItems().isEmpty();
    }

    public List<CartItem> onlyGiven(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        return cart.getItems();
    }

    public int loop(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        int sum = 0;
        for (CartItem item : cart.getItems()) {
            sum += item.getAmount();
        }
        return sum;
    }

    public int loopTwice(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        int sum = 0;
        for (CartItem item : cart.getItems()) {
            sum += item.getAmount();
        }
        for (CartItem item : cart.getItems()) {
            sum -= item.getAmount();
        }
        return sum;
    }

    public int stream(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        return cart.getItems().stream().mapToInt(CartItem::getAmount).sum();
    }

    public List<String> streamOfNames(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        return cart.getItems().stream().map(item -> item.getProduct().getName()).collect(Collectors.toList());
    }

    public List<String> tags(Long id) {
        Product product = products.findById(id).orElseThrow();
        return new ArrayList<>(product.getTags());
    }

    public int products(String code) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        return shelf.getProducts().size();
    }

    public int stamps(Long id) {
        Parcel parcel = parcels.findById(id).orElseThrow();
        return parcel.getStamps().size();
    }

    // ---- once for each row

    public int itemsOfAll() {
        int sum = 0;
        for (Cart cart : carts.findAll()) {
            sum += cart.getItems().size();
        }
        return sum;
    }

    public int itemsOfOpen(String status) {
        int sum = 0;
        for (Cart cart : carts.findByStatus(status)) {
            for (CartItem item : cart.getItems()) {
                sum += item.getAmount();
            }
        }
        return sum;
    }

    public List<String> ownersOfAll() {
        List<String> owners = new ArrayList<>();
        for (CartItem item : items.findAll()) {
            owners.add(item.getCart().getOwner());
        }
        return owners;
    }

    public List<String> ownersInStream() {
        return items.findAll().stream().map(item -> item.getCart().getOwner()).toList();
    }

    public List<String> ownersByReference() {
        return items.findAll().stream().map(CartItem::getCart).map(Cart::getOwner).toList();
    }

    public List<Long> idsOfAll() {
        return items.findAll().stream().map(item -> item.getCart().getId()).toList();
    }

    public List<String> namesOfAll() {
        List<String> names = new ArrayList<>();
        for (Cart cart : carts.findAll()) {
            for (CartItem item : cart.getItems()) {
                names.add(item.getProduct().getName());
            }
        }
        return names;
    }

    public List<CartView> views() {
        return carts.findAll().stream().map(CartView::from).toList();
    }

    public List<CartView> viewsByConstructor() {
        return carts.findAll().stream().map(CartView::new).toList();
    }

    // ---- fetched before

    public int fetched() {
        int sum = 0;
        for (Cart cart : reads.withItems()) {
            sum += cart.getItems().size();
        }
        return sum;
    }

    public List<String> fetchedOneLevel() {
        List<String> names = new ArrayList<>();
        for (Cart cart : reads.withItems()) {
            for (CartItem item : cart.getItems()) {
                names.add(item.getProduct().getName());
            }
        }
        return names;
    }

    public List<String> fetchedByGraph() {
        return reads.findByAmount(1).stream().map(item -> item.getCart().getOwner()).toList();
    }

    public List<String> notInTheGraph() {
        return reads.findByAmount(1).stream().map(item -> item.getProduct().getName()).toList();
    }

    public List<String> joinedOnly() {
        return reads.joined("one").stream().map(item -> item.getCart().getOwner()).toList();
    }

    public String fetchedOne(Long id) {
        return manager.createQuery("select i from CartItem i join fetch i.product where i.id = :id", CartItem.class)
            .setParameter("id", id)
            .getSingleResult()
            .getProduct()
            .getName();
    }

    public String loadedWithTheList(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        String owner = "";
        for (CartItem item : cart.getItems()) {
            owner += item.getCart().getOwner();
        }
        return owner;
    }

    public List<String> fetchedList() {
        List<String> names = new ArrayList<>();
        List<CartItem> all = manager.createQuery("select i from CartItem i join fetch i.product", CartItem.class).getResultList();
        for (CartItem item : all) {
            names.add(item.getProduct().getName());
        }
        return names;
    }

    public List<String> joinedList() {
        List<CartItem> all = manager.createQuery("select i from CartItem i join i.product p where p.name = 'one'", CartItem.class).getResultList();
        return all.stream().map(item -> item.getProduct().getName()).toList();
    }

    public List<String> fetchedBelow() {
        List<Cart> all = manager.createQuery("select distinct c from Cart c join fetch c.items i join fetch i.product", Cart.class).getResultList();
        return all.stream().flatMap(cart -> cart.getItems().stream()).map(item -> item.getProduct().getName()).toList();
    }

    public List<String> fetchedIfWanted(boolean wanted) {
        String text = "select i from CartItem i";
        if (wanted) {
            text += " join fetch i.product";
        }
        List<CartItem> all = manager.createQuery(text, CartItem.class).getResultList();
        return all.stream().map(item -> item.getProduct().getName()).toList();
    }
}

record CartView(String owner, int count) {
    CartView(Cart cart) {
        this(cart.getOwner(), cart.getItems().size());
    }

    static CartView from(Cart cart) {
        return new CartView(cart.getOwner(), cart.getItems().size());
    }
}

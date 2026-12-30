package shop.flushes;

import jakarta.persistence.EntityManager;
import jakarta.persistence.PersistenceContext;
import java.util.*;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

/** What changes in one transaction, and when that is written. */
@Service
@Transactional
public class Changes {
    private final Carts carts;
    private final CartItems items;
    private final Bills bills;
    private final Products products;
    private final Shelves shelves;
    private final Parcels parcels;
    private final Crates crates;
    @PersistenceContext private EntityManager manager;

    Changes(Carts carts, CartItems items, Bills bills, Products products, Shelves shelves, Parcels parcels, Crates crates) {
        this.carts = carts;
        this.items = items;
        this.bills = bills;
        this.products = products;
        this.shelves = shelves;
        this.parcels = parcels;
        this.crates = crates;
    }

    // ---- one change

    public void rename(Long id, String owner) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner(owner);
    }

    public void renameIfSet(Long id, String owner) {
        Cart cart = carts.findById(id).orElseThrow();
        if (owner != null) {
            cart.setOwner(owner);
        }
    }

    public void renameUnlessClosed(Long id, String owner) {
        Cart cart = carts.findById(id).orElseThrow();
        if (cart.getStatus().equals("closed")) {
            return;
        }
        cart.setOwner(owner);
    }

    public void renameOpen(Long id, String owner) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner(owner);
        if (!cart.getStatus().equals("open")) {
            throw new IllegalStateException("not open");
        }
    }

    public void renameByHelper(Long id, String owner) {
        Cart cart = load(id);
        give(cart, owner);
    }

    private Cart load(Long id) {
        return carts.findById(id).orElseThrow();
    }

    private void give(Cart cart, String owner) {
        cart.setOwner(owner);
    }

    public void renameReference(Long id, String owner) {
        carts.getReferenceById(id).setOwner(owner);
    }

    public void takeOne(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.take(1);
    }

    public void renameNew() {
        Bill bill = bills.save(new Bill("a"));
        bill.setNote("b");
    }

    public void renameNewCart() {
        Cart cart = carts.save(new Cart("a"));
        cart.setOwner("b");
    }

    public void renameBeforeSave() {
        Bill bill = new Bill("a");
        bill.setNote("b");
        bills.save(bill);
    }

    public void persistAndRename() {
        Bill bill = new Bill("a");
        manager.persist(bill);
        bill.setNote("b");
    }

    public void getOrCreate(String owner) {
        Cart cart = carts.findByOwner(owner).orElseGet(() -> carts.save(new Cart(owner)));
        cart.setStatus("seen");
    }

    public void createIfNone(String owner) {
        Cart cart = carts.findByOwner(owner).orElse(null);
        if (cart == null) {
            cart = new Cart(owner);
            carts.save(cart);
        }
        cart.setStatus("seen");
    }

    public void saveGivenThenChange(Cart cart) {
        carts.save(cart);
        cart.setStatus("b");
    }

    public void changeWhatSaveGives(Cart cart) {
        Cart saved = carts.save(cart);
        saved.setStatus("b");
    }

    // ---- the order of one flush

    public void addLineThenSaveOther(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.add("x");
        bills.save(new Bill("b"));
    }

    public void clearLinesThenDeleteOther(Long id, Long other) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.getLines().clear();
        bills.deleteById(other);
    }

    public void changeItemThenCart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.getItems().get(0).setAmount(9);
        cart.setOwner("x");
    }

    public void changeTwo(Long id, Long other) {
        Cart first = carts.findById(id).orElseThrow();
        Product second = products.findById(other).orElseThrow();
        second.setName("b");
        first.setOwner("a");
    }

    public void everything(Long id, Long other) {
        Bill old = bills.findById(id).orElseThrow();
        Shelf shelf = shelves.findById("a").orElseThrow();
        Product product = products.findById(id).orElseThrow();
        shelf.getProducts().add(product);
        bills.delete(old);
        shelf.setLabel("new");
        product.setTags(new ArrayList<>(List.of("x")));
        bills.save(new Bill("later"));
        products.save(new Product("now"));
    }

    public void deleteThenSave(Long id) {
        bills.deleteById(id);
        bills.save(new Bill("again"));
    }

    public void changeThenDelete(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.setNote("x");
        bills.delete(bill);
    }

    public void saveThenDelete() {
        Bill bill = bills.save(new Bill("a"));
        bills.delete(bill);
    }

    public void saveTwo() {
        bills.save(new Bill("a"));
        parcels.save(new Parcel("b"));
        bills.save(new Bill("c"));
    }

    public void changeAndSaveOther(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        bills.save(new Bill("b"));
    }

    public void changeAndSave(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.save(cart);
        cart.setStatus("b");
    }

    // ---- what belongs to it

    public void addItem(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.add(1);
    }

    public void addLine(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.setNote("x");
        bill.add("new");
    }

    public void clearItems(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.getItems().clear();
    }

    public void replaceLines(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.getLines().clear();
        bill.add("new");
        bill.setNote("x");
    }

    public void removeSome(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.getItems().removeIf(item -> item.getAmount() == 1);
    }

    public void changeFirstItem(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.getItems().get(0).setAmount(9);
    }

    public void changeEachItem(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        for (CartItem item : cart.getItems()) {
            item.setAmount(9);
        }
    }

    public void takeFromStock(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        for (CartItem item : cart.getItems()) {
            item.getProduct().take(1);
        }
    }

    public void takeFromStockInLambda(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.getItems().forEach(item -> item.getProduct().take(1));
    }

    public void changeProductOfItem(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        item.getProduct().setName("x");
    }

    public void setProduct(Long id, Long productId) {
        CartItem item = items.findById(id).orElseThrow();
        item.setProduct(products.getReferenceById(productId));
    }

    public void addTag(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.getTags().add("x");
    }

    public void clearTags(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.getTags().clear();
    }

    public void setTags(Long id, List<String> tags) {
        Product product = products.findById(id).orElseThrow();
        product.setTags(tags);
    }

    public void addProduct(String code, Long id) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().add(products.getReferenceById(id));
    }

    public void clearShelf(String code) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().clear();
    }

    public void replaceProducts(String code, Long id) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().clear();
        shelf.getProducts().add(products.getReferenceById(id));
    }

    public void removeProduct(String code, Long id) {
        Shelf shelf = shelves.findById(code).orElseThrow();
        shelf.getProducts().remove(products.findById(id).orElseThrow());
    }

    public void replaceTags(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.getTags().clear();
        product.getTags().add("x");
    }

    public void setNewProduct(Long id) {
        CartItem item = items.findById(id).orElseThrow();
        item.setProduct(products.save(new Product("x")));
    }

    public void addLoad(Long id) {
        Crate crate = crates.findById(id).orElseThrow();
        crate.add(1);
    }

    public void clearLoads(Long id) {
        Crate crate = crates.findById(id).orElseThrow();
        crate.getLoads().clear();
    }

    public void changeLoad(Long id) {
        Crate crate = crates.findById(id).orElseThrow();
        crate.getLoads().get(0).setWeight(7);
    }

    public void addLoadAndLabel(Long id) {
        Crate crate = crates.findById(id).orElseThrow();
        crate.add(1);
        crate.setLabel("x");
    }

    public void addStamp(Long id) {
        Parcel parcel = parcels.findById(id).orElseThrow();
        parcel.getStamps().add(new Stamp(5));
    }

    public void clearStamps(Long id) {
        Parcel parcel = parcels.findById(id).orElseThrow();
        parcel.getStamps().clear();
    }

    public void replaceReceipt(Long id) {
        Parcel parcel = parcels.findById(id).orElseThrow();
        parcel.setReceipt(new Receipt("new"));
    }

    public void changeReceipt(Long id) {
        Parcel parcel = parcels.findById(id).orElseThrow();
        parcel.getReceipt().setText("x");
    }

    // ---- what makes it write earlier

    public void thenQueryIt(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.findByStatus("open");
        cart.setStatus("b");
    }

    public void thenQueryAnother(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        products.findByName("x");
    }

    public void thenQueryThroughIt(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.countItemsOf("x");
    }

    public void thenFindAnother(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.findById(other);
    }

    public void thenCount(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.count();
    }

    public void thenAskIfThere(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.existsById(other);
    }

    public void thenFindAll(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.findAll();
    }

    public void thenSql(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.countInSql();
    }

    public void thenSqlAboutAnother(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.setName("a");
        carts.countInSql();
    }

    public void thenJpql(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        manager.createQuery("select c from Cart c", Cart.class).getResultList();
    }

    public void thenCriteria(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        var query = manager.getCriteriaBuilder().createQuery(Cart.class);
        query.from(Cart.class);
        manager.createQuery(query).getResultList();
    }

    public void thenUpdateAll(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.setAll("x");
    }

    public void thenUpdateAllAfterFlush(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.setName("a");
        carts.setAllAfterFlush("x");
    }

    public void thenUpdateOthers(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.setName("a");
        carts.setAll("x");
    }

    public void thenUpdateOthersAndClear(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.setName("a");
        carts.setAllAndClear("x");
    }

    public void thenUpdateAllInSql(Long id) {
        Product product = products.findById(id).orElseThrow();
        product.setName("a");
        carts.setAllInSql("x");
    }

    public void thenDeleteAllInBatch(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.setNote("a");
        parcels.deleteAllInBatch();
        bills.deleteAllInBatch();
    }

    public void thenDeleteByStatus(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.deleteByStatus("closed");
    }

    public void addItemThenQueryAnother(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        cart.add(1);
        products.findByName("x");
    }

    public void addLineThenQueryAnother(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.setNote("a");
        bill.add("x");
        products.findByName("x");
    }

    public void addLineThenQueryIt(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bill.add("x");
        bills.findByNote("x");
    }

    public void saveThenQueryIt() {
        bills.save(new Bill("a"));
        bills.findByNote("a");
    }

    public void saveThenQueryAnother() {
        bills.save(new Bill("a"));
        products.findByName("a");
    }

    public void deleteThenQueryIt(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bills.delete(bill);
        bills.findByNote("a");
    }

    public void deleteThenQueryAnother(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        bills.delete(bill);
        products.findByName("a");
    }

    public void queryAnotherWithTwoWaiting(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        Product product = products.findById(id).orElseThrow();
        cart.setOwner("a");
        product.setName("b");
        products.findByName("x");
    }

    public void queryIfSet(Long id, String name) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        if (name != null) {
            carts.findByOwner(name);
        }
    }

    public void thenFlush(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.flush();
        cart.setStatus("b");
    }

    public void thenFlushManager(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        manager.flush();
        products.findByName("x");
    }

    public void thenSaveAndFlush(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        bills.saveAndFlush(new Bill("b"));
        products.findByName("x");
    }

    public void thenClear(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        manager.clear();
    }

    public void thenFlushAndClear(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        manager.flush();
        manager.clear();
        cart.setStatus("b");
    }

    public void thenDetach(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        manager.detach(cart);
    }

    public void thenRefresh(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        manager.refresh(cart);
    }

    public void queryAtCommitOnly(Long id) {
        manager.setFlushMode(jakarta.persistence.FlushModeType.COMMIT);
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.findByStatus("open");
    }

    // ---- loops

    public void changeEach(String status) {
        for (Cart cart : carts.findByStatus(status)) {
            cart.setOwner("x");
        }
    }

    public void changeEachById(List<Long> ids) {
        for (Long id : ids) {
            Cart cart = carts.findById(id).orElseThrow();
            cart.setOwner("x");
        }
    }

    public void queryThenChangeEach(String status) {
        for (Cart cart : carts.findByStatus(status)) {
            carts.findByOwner("x");
            cart.setOwner("y");
        }
    }

    public void changeThenQueryEach(String status) {
        for (Cart cart : carts.findByStatus(status)) {
            cart.setOwner("y");
            carts.findByOwner("x");
        }
    }

    public void saveEach(List<String> notes) {
        for (String note : notes) {
            bills.save(new Bill(note));
        }
    }

    public void saveEachIfNone(List<String> notes) {
        for (String note : notes) {
            if (bills.findByNote(note).isEmpty()) {
                bills.save(new Bill(note));
            }
        }
    }

    public void saveAndFlushEach(List<String> notes) {
        for (String note : notes) {
            Bill bill = bills.saveAndFlush(new Bill(note));
            bill.setNote("x");
        }
    }

    public void changeCollected(List<Long> ids) {
        List<Cart> all = new ArrayList<>();
        for (Long id : ids) {
            all.add(carts.findById(id).orElseThrow());
        }
        all.forEach(cart -> cart.setOwner("x"));
        for (Cart cart : all) {
            cart.setStatus("y");
        }
    }

    public void saveCollected(List<Long> ids) {
        List<Cart> all = new ArrayList<>();
        for (Long id : ids) {
            Cart cart = carts.findById(id).orElseThrow();
            cart.setOwner("x");
            all.add(cart);
        }
        carts.saveAll(all);
    }

    public void changeInTwoLoops(String status) {
        List<Cart> all = carts.findByStatus(status);
        all.forEach(cart -> cart.setOwner("x"));
        for (Cart cart : all) {
            cart.setStatus("y");
        }
    }

    public void changeMapped(String status) {
        carts.findByStatus(status).stream().map(cart -> {
            cart.setOwner("x");
            return cart.getId();
        }).toList();
    }

    public String readReference(Long id) {
        return carts.getReferenceById(id).getOwner();
    }

    public void changeWhatCameAlong() {
        Cart cart = new Cart("a");
        CartItem item = new CartItem(cart, 1);
        cart.getItems().add(item);
        carts.save(cart);
        item.setAmount(5);
    }

    public void saveWhatCameAlong(Long id) {
        Bill bill = bills.findById(id).orElseThrow();
        BillLine line = new BillLine(bill, "x");
        bill.getLines().add(line);
        bills.save(bill);
        products.findByName("x");
        line.setText("y");
    }

    public void changeBeforeLoop(Long id, List<String> notes) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("x");
        for (String note : notes) {
            if (bills.findByNote(note).isEmpty()) {
                bills.save(new Bill(note));
            }
        }
    }

    public void changeThroughDefault(Long id) {
        bills.getOrThrow(id).setNote("x");
    }

    public void changeNoted() {
        bills.getNoted("one").setNote("x");
    }

    public void createThroughDefault() {
        Bill bill = bills.getOrCreate("x");
        bill.setNote("y");
    }

    public void changeInDefault(Long id) {
        bills.changeNote(id, "x");
    }

    public void changeWhatJpqlFinds() {
        manager.createQuery("select c from Cart c where c.owner = 'one'", Cart.class).getSingleResult().setOwner("x");
    }

    public void changeAllThatJpqlFinds() {
        for (Cart cart : manager.createQuery("from Cart c", Cart.class).getResultList()) {
            cart.setOwner("x");
        }
    }

    public void changeWhatSqlFinds() {
        Cart cart = (Cart) manager.createNativeQuery("select * from cart where id = 1", Cart.class).getSingleResult();
        cart.setOwner("x");
    }

    public void changeWhatCriteriaFind() {
        var query = manager.getCriteriaBuilder().createQuery(Cart.class);
        query.from(Cart.class);
        manager.createQuery(query).getResultList().get(0).setOwner("x");
    }

    public int changeAndGive(Long id) {
        return products.findById(id).orElseThrow().countUp();
    }

    public void changeInArgument(Long id) {
        Product product = products.findById(id).orElseThrow();
        Objects.requireNonNull(product.countUp());
    }

    public void changeInsideOfAnother() {
        Counted counted = manager.createQuery(
            "select new shop.flushes.Counted(c, 1) from Cart c where c.owner = 'one'", Counted.class).getSingleResult();
        counted.getCart().setOwner("x");
    }

    public void throwOnlyIfEmpty(Long id, List<String> notes) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("x");
        notes.stream().findFirst().orElseGet(() -> {
            throw new IllegalStateException();
        });
    }
}

/** A row with an object in it. */
class Counted {
    private final Cart cart;
    private final int count;

    public Counted(Cart cart, int count) {
        this.cart = cart;
        this.count = count;
    }

    public Cart getCart() {
        return cart;
    }
}

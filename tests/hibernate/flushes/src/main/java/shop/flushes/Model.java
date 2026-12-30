package shop.flushes;

import jakarta.persistence.*;
import java.util.*;
import org.springframework.data.jpa.repository.*;
import org.springframework.data.jpa.repository.Query; import org.springframework.data.jpa.repository.EntityGraph;

/** The database gives the id with the insert. */
@Entity
class Cart {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String owner;
    private String status;
    @OneToMany(mappedBy = "cart", cascade = CascadeType.ALL, orphanRemoval = true) private List<CartItem> items = new ArrayList<>();
    protected Cart() {}
    public Cart(String owner) { this.owner = owner; }
    public Long getId() { return id; }
    public String getOwner() { return owner; }
    public void setOwner(String owner) { this.owner = owner; }
    public String getStatus() { return status; }
    public void setStatus(String status) { this.status = status; }
    public List<CartItem> getItems() { return items; }
    public void add(int amount) { items.add(new CartItem(this, amount)); }
}

@Entity
class CartItem {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private int amount;
    @ManyToOne(fetch = FetchType.LAZY) private Cart cart;
    @ManyToOne(fetch = FetchType.LAZY) private Product product;
    protected CartItem() {}
    public CartItem(Cart cart, int amount) { this.cart = cart; this.amount = amount; }
    public Long getId() { return id; }
    public int getAmount() { return amount; }
    public void setAmount(int amount) { this.amount = amount; }
    public Product getProduct() { return product; } public Cart getCart() { return cart; }
    public void setProduct(Product product) { this.product = product; }
}

/** The id comes from a sequence, so the insert can wait. */
@Entity
class Bill {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "bills") @SequenceGenerator(name = "bills", sequenceName = "bill_ids", allocationSize = 1) private Long id;
    private String note;
    @OneToMany(mappedBy = "bill", cascade = CascadeType.ALL, orphanRemoval = true) private List<BillLine> lines = new ArrayList<>();
    protected Bill() {}
    public Bill(String note) { this.note = note; }
    public Long getId() { return id; }
    public String getNote() { return note; }
    public void setNote(String note) { this.note = note; }
    public List<BillLine> getLines() { return lines; }
    public void add(String text) { lines.add(new BillLine(this, text)); }
}

@Entity
class BillLine {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "lines") @SequenceGenerator(name = "lines", sequenceName = "line_ids", allocationSize = 1) private Long id;
    private String text;
    @ManyToOne(fetch = FetchType.LAZY) private Bill bill;
    protected BillLine() {}
    public BillLine(Bill bill, String text) { this.bill = bill; this.text = text; }
    public void setText(String text) { this.text = text; }
}

/** With a version and rows of its own. */
@Entity
class Product {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    private int stock;
    @Version private Long version;
    @ElementCollection private List<String> tags = new ArrayList<>();
    protected Product() {}
    public Product(String name) { this.name = name; }
    public Long getId() { return id; }
    public String getName() { return name; }
    public void setName(String name) { this.name = name; }
    public int getStock() { return stock; }
    public void setStock(int stock) { this.stock = stock; }
    public void take(int count) { this.stock = this.stock - count; } int countUp() { return ++stock; }
    public List<String> getTags() { return tags; }
    public void setTags(List<String> tags) { this.tags = tags; }
}

/** The code gives the id. */
@Entity
class Shelf {
    @Id private String code;
    private String label;
    @ManyToMany private Set<Product> products = new HashSet<>();
    protected Shelf() {}
    public Shelf(String code) { this.code = code; }
    public void setLabel(String label) { this.label = label; }
    public Set<Product> getProducts() { return products; }
}

/** The key of its stamps is in their table, and they do not know it. */
@Entity
class Parcel {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "parcels") @SequenceGenerator(name = "parcels", sequenceName = "parcel_ids", allocationSize = 1) private Long id;
    private String label;
    @OneToMany(cascade = CascadeType.ALL, orphanRemoval = true) @JoinColumn(name = "parcel_id") private List<Stamp> stamps = new ArrayList<>();
    @OneToOne(cascade = CascadeType.ALL, orphanRemoval = true, fetch = FetchType.LAZY) private Receipt receipt;
    protected Parcel() {}
    public Parcel(String label) { this.label = label; }
    public void setLabel(String label) { this.label = label; }
    public List<Stamp> getStamps() { return stamps; }
    public Receipt getReceipt() { return receipt; }
    public void setReceipt(Receipt receipt) { this.receipt = receipt; }
}

@Entity
class Stamp {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "stamps") @SequenceGenerator(name = "stamps", sequenceName = "stamp_ids", allocationSize = 1) private Long id;
    private int price;
    protected Stamp() {}
    public Stamp(int price) { this.price = price; }
}

@Entity
class Receipt {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "receipts") @SequenceGenerator(name = "receipts", sequenceName = "receipt_ids", allocationSize = 1) private Long id;
    private String text;
    protected Receipt() {}
    public Receipt(String text) { this.text = text; }
    public void setText(String text) { this.text = text; } public String getText() { return text; }
}

/** With a version, and its loads have the key. */
@Entity
class Crate {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String label;
    @Version private int version;
    @OneToMany(mappedBy = "crate", cascade = CascadeType.ALL, orphanRemoval = true) private List<Load> loads = new ArrayList<>();
    protected Crate() {}
    public Crate(String label) { this.label = label; }
    public void setLabel(String label) { this.label = label; }
    public List<Load> getLoads() { return loads; }
    public void add(int weight) { loads.add(new Load(this, weight)); }
}

@Entity
class Load {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private int weight;
    @ManyToOne(fetch = FetchType.LAZY) private Crate crate;
    protected Load() {}
    public Load(Crate crate, int weight) { this.crate = crate; this.weight = weight; }
    public void setWeight(int weight) { this.weight = weight; }
}

/** Only the columns that changed are written. */
@Entity
@org.hibernate.annotations.DynamicUpdate
class Label {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String text;
    private String color;
    private int size;
    @Version private int version;
    protected Label() {}
    public Label(String text) { this.text = text; }
    public void setText(String text) { this.text = text; }
    public void setColor(String color) { this.color = color; }
}

/** One table for all goods, and one for what only some have. */
@Entity
@Inheritance(strategy = InheritanceType.JOINED)
class Ware {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    @Version private int version;
    public void setName(String name) { this.name = name; }
}

@Entity
class Lamp extends Ware {
    private int height;
    public void setHeight(int height) { this.height = height; }
}

/** A list and a set of a parcel service, which have no version to go up. */
@Entity
class Route {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    @ElementCollection private Set<String> stops = new HashSet<>();
    protected Route() {}
    public Route(String name) { this.name = name; }
    public Set<String> getStops() { return stops; }
    public void setStops(Set<String> stops) { this.stops = stops; }
}

interface Carts extends JpaRepository<Cart, Long> {
    Optional<Cart> findByOwner(String owner);
    List<Cart> findByStatus(String status);
    @Query(value = "select count(*) from cart", nativeQuery = true) long countInSql();
    @Query("select count(i) from CartItem i where i.cart.owner = ?1") long countItemsOf(String owner);
    @Modifying @Query("update Cart c set c.status = ?1") int setAll(String status);
    @Modifying(flushAutomatically = true) @Query("update Cart c set c.status = ?1") int setAllAfterFlush(String status);
    @Modifying(clearAutomatically = true) @Query("update Cart c set c.status = ?1") int setAllAndClear(String status);
    @Modifying @Query(value = "update cart set status = ?1", nativeQuery = true) int setAllInSql(String status);
    long deleteByStatus(String status);
}
interface CartItems extends JpaRepository<CartItem, Long> {}
interface Bills extends JpaRepository<Bill, Long> {
    Optional<Bill> findByNote(String note);

    default Bill getOrThrow(Long id) {
        return findById(id).orElseThrow();
    }

    default Bill getNoted(String note) {
        return findByNote(note).orElseThrow();
    }

    default Bill getOrCreate(String note) {
        return findByNote(note).orElseGet(() -> save(new Bill(note)));
    }

    default void changeNote(Long id, String note) {
        Bill bill = findById(id).orElseThrow();
        bill.setNote(note);
    }
}
interface Products extends JpaRepository<Product, Long> {
    Optional<Product> findByName(String name);
}
interface Shelves extends JpaRepository<Shelf, String> {}
interface Parcels extends JpaRepository<Parcel, Long> {}
interface Crates extends JpaRepository<Crate, Long> {}
interface Labels extends JpaRepository<Label, Long> {}
interface Lamps extends JpaRepository<Lamp, Long> { List<Lamp> findByHeight(int height); }
interface Wares extends JpaRepository<Ware, Long> { List<Ware> findByName(String name); }
interface Routes extends JpaRepository<Route, Long> {
    List<Route> findByName(String name);
    List<Route> findByStops(String stop);
}

/** Queries that take along what they are asked for. */
interface CartReads extends org.springframework.data.repository.Repository<CartItem, Long> {
    @Query("select distinct c from Cart c join fetch c.items") List<Cart> withItems();
    @EntityGraph(attributePaths = "cart") List<CartItem> findByAmount(int amount);
    @Query("select i from CartItem i join i.cart c where c.owner = ?1") List<CartItem> joined(String owner);
}

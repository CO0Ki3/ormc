package shop.flows;

import jakarta.persistence.*;
import java.io.Serializable;
import java.time.LocalDateTime;
import java.util.*;
import org.springframework.data.annotation.CreatedDate;
import org.springframework.data.annotation.LastModifiedDate;
import org.springframework.data.domain.Persistable;
import org.springframework.data.jpa.domain.support.AuditingEntityListener;
import org.springframework.data.jpa.repository.*;

@MappedSuperclass
@EntityListeners(AuditingEntityListener.class)
abstract class BaseEntity {
    @CreatedDate @Column(updatable = false) private LocalDateTime createdAt;
    @LastModifiedDate private LocalDateTime updatedAt;
    public LocalDateTime getCreatedAt() { return createdAt; }
}

@Entity
class Customer extends BaseEntity {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    private String email;
    protected Customer() {}
    public Customer(String name) { this.name = name; }
    public Customer(Long id, String name) { this.id = id; this.name = name; }
    public Long getId() { return id; }
    public String getName() { return name; }
    public void setName(String name) { this.name = name; }
    public void setEmail(String email) { this.email = email; }
}

@Entity
class Purchase extends BaseEntity {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String memo;
    private int total;
    @ManyToOne(fetch = FetchType.LAZY) @JoinColumn(name = "customer_id") private Customer customer;
    @OneToMany(mappedBy = "purchase", cascade = CascadeType.ALL, orphanRemoval = true) private List<PurchaseLine> lines = new ArrayList<>();
    protected Purchase() {}
    public Purchase(Customer customer) { this.customer = customer; }
    public Long getId() { return id; }
    public List<PurchaseLine> getLines() { return lines; }
    public Customer getCustomer() { return customer; }
    public void setTotal(int total) { this.total = total; }
    public void setMemo(String memo) { this.memo = memo; }
    public void addLine(String product, int count) { lines.add(new PurchaseLine(this, product, count)); }
}

@Entity
class PurchaseLine {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String product;
    private int count;
    @ManyToOne(fetch = FetchType.LAZY) @JoinColumn(name = "purchase_id") private Purchase purchase;
    protected PurchaseLine() {}
    public PurchaseLine(Purchase purchase, String product, int count) { this.purchase = purchase; this.product = product; this.count = count; }
    public Long getId() { return id; }
    public Purchase getPurchase() { return purchase; }
    public void setCount(int count) { this.count = count; }
}

@Entity
class Post {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String title;
    private int views;
    @OneToMany(mappedBy = "post") private List<Reply> replies = new ArrayList<>();
    protected Post() {}
    public Post(String title) { this.title = title; }
    public Long getId() { return id; }
    public int getViews() { return views; }
    public void setViews(int views) { this.views = views; }
    public List<Reply> getReplies() { return replies; }
}

@Entity
class Reply {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String text;
    @ManyToOne(fetch = FetchType.LAZY) @JoinColumn(name = "post_id") private Post post;
    protected Reply() {}
    public Reply(Post post, String text) { this.post = post; this.text = text; }
}

@Entity
class Paper {
    @Id private String id = UUID.randomUUID().toString();
    private String title;
    protected Paper() {}
    public Paper(String title) { this.title = title; }
}

@Entity
class Sheet {
    @Id private UUID id;
    private String title;
    protected Sheet() {}
    public Sheet(UUID id, String title) { this.id = id; this.title = title; }
}

@Entity
@EntityListeners(AuditingEntityListener.class)
class Coupon implements Persistable<String> {
    @Id private String code;
    private int amount;
    @CreatedDate private LocalDateTime createdAt;
    protected Coupon() {}
    public Coupon(String code, int amount) { this.code = code; this.amount = amount; }
    public String getId() { return code; }
    public boolean isNew() { return createdAt == null; }
    public void setAmount(int amount) { this.amount = amount; }
}

@Embeddable
class SignupId implements Serializable {
    private Long courseId;
    private Long customerId;
    public SignupId() {}
    public SignupId(Long courseId, Long customerId) { this.courseId = courseId; this.customerId = customerId; }
    public boolean equals(Object o) { return o instanceof SignupId s && Objects.equals(s.courseId, courseId) && Objects.equals(s.customerId, customerId); }
    public int hashCode() { return Objects.hash(courseId, customerId); }
}

@Entity
class Course {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    protected Course() {}
    public Course(String name) { this.name = name; }
    public Long getId() { return id; }
}

@Entity
class Signup {
    @EmbeddedId private SignupId id = new SignupId();
    @ManyToOne(fetch = FetchType.LAZY) @MapsId("courseId") @JoinColumn(name = "course_id") private Course course;
    @ManyToOne(fetch = FetchType.LAZY) @MapsId("customerId") @JoinColumn(name = "customer_id") private Customer customer;
    private int seat;
    protected Signup() {}
    public Signup(Course course, Customer customer) { this.course = course; this.customer = customer; }
    public Signup(SignupId id, Course course, Customer customer) { this.id = id; this.course = course; this.customer = customer; }
}

@Entity
class Trip {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    @ElementCollection private Set<String> places = new HashSet<>();
    protected Trip() {}
    public Trip(String name) { this.name = name; }
    public Long getId() { return id; }
    public void setPlaces(Set<String> places) { this.places = places; }
}

@Embeddable
class Place {
    @Column(name = "place_row") private String row;
    private Integer seat;
    public String getRow() { return row; }
    public void setRow(String row) { this.row = row; }
}

@Entity
class Ticket {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) private Long id;
    private String name;
    @Embedded private Place place;
    protected Ticket() {}
    public Ticket(String name) { this.name = name; }
    public Place getPlace() {
        if (place == null) {
            place = new Place();
        }
        return place;
    }
    public void setPlace(Place place) { this.place = place; }
}

interface CustomerRepository extends JpaRepository<Customer, Long> {
    Optional<Customer> findByEmail(String email);
    boolean existsByName(String name);
}
interface PurchaseRepository extends JpaRepository<Purchase, Long> {}
interface PurchaseLineRepository extends JpaRepository<PurchaseLine, Long> { void deleteByPurchaseId(Long id); }
interface PostRepository extends JpaRepository<Post, Long> {}
interface ReplyRepository extends JpaRepository<Reply, Long> {}
interface PaperRepository extends JpaRepository<Paper, String> {}
interface SheetRepository extends JpaRepository<Sheet, UUID> {}
interface CouponRepository extends JpaRepository<Coupon, String> {}
interface CourseRepository extends JpaRepository<Course, Long> {}
interface SignupRepository extends JpaRepository<Signup, SignupId> {}
interface TripRepository extends JpaRepository<Trip, Long> {}
interface TicketRepository extends JpaRepository<Ticket, Long> {}

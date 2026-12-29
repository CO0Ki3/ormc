package shop;

import jakarta.persistence.*;
import java.time.LocalDateTime;
import java.util.*;

@Entity
@Table(name = "orders")
public class Order extends BaseEntity {
    @ManyToOne(fetch = FetchType.LAZY)
    @JoinColumn(name = "buyer_id")
    Customer customer;
    @ManyToOne
    Customer referredBy;
    @Enumerated(EnumType.STRING)
    OrderStatus status;
    LocalDateTime placedAt;
    @OneToMany(mappedBy = "order")
    List<OrderLine> lines = new ArrayList<>();
    @OneToMany(mappedBy = "order")
    List<Review> reviews = new ArrayList<>();
    @ManyToMany
    List<Tag> tags = new ArrayList<>();
    @ManyToMany
    @JoinTable(
        name = "order_watchers",
        joinColumns = @JoinColumn(name = "watched_id"),
        inverseJoinColumns = @JoinColumn(name = "watcher_id"))
    Set<Customer> watchers = new HashSet<>();
    @OneToMany
    @JoinColumn(name = "paid_order_id")
    List<Payment> payments = new ArrayList<>();
    @OneToMany
    List<Parcel> parcels = new ArrayList<>();
    @ElementCollection
    List<String> notes = new ArrayList<>();
    @ElementCollection
    @CollectionTable(name = "order_codes", joinColumns = @JoinColumn(name = "coded_id"))
    @Column(name = "code")
    Set<String> codes = new HashSet<>();
}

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
}

package shop;

import jakarta.persistence.*;
import java.time.LocalDateTime;

@Entity
@Table(name = "orders")
class Order {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    @ManyToOne(fetch = FetchType.LAZY)
    private Customer customer;

    // Loaded at once, which is the default.
    @ManyToOne
    private Courier courier;

    @Enumerated(EnumType.STRING)
    private OrderStatus status;

    private LocalDateTime placedAt;
}

@Entity
class Customer {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String email;
}

@Entity
class Courier {
    @Id
    @GeneratedValue(strategy = GenerationType.IDENTITY)
    private Long id;

    private String name;
}

enum OrderStatus {
    PLACED,
    PAID
}

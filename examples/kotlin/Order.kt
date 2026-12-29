package shop

import jakarta.persistence.*

@Entity
@Table(name = "orders")
class Order(
    @Id @GeneratedValue val id: Long,
    @ManyToOne(fetch = FetchType.LAZY) val customer: Customer,
    @Enumerated(EnumType.STRING) var status: OrderStatus,
)

@Entity
class Customer(
    @Id @GeneratedValue val id: Long,
    val email: String,
)

enum class OrderStatus { PLACED, PAID }

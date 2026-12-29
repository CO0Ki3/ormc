package shop;

import jakarta.persistence.*;

@Entity
public class OrderLine extends BaseEntity {
    @ManyToOne(fetch = FetchType.LAZY)
    Order order;
    String sku;
    int quantity;
    long unitPrice;
}

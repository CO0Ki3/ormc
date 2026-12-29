package shop;

import jakarta.persistence.*;

@Entity
public class Profile {
    @Id
    Long id;
    @OneToOne(fetch = FetchType.LAZY)
    @MapsId
    @JoinColumn(name = "customer_id")
    Customer customer;
    String motto;
}

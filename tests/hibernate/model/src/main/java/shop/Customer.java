package shop;

import jakarta.persistence.*;

@Entity
@Table(name = "customers")
public class Customer extends BaseEntity {
    @Column(name = "full_name")
    String name;
    String email;
    boolean active;
    @Embedded
    Address home;
    @Transient
    int visits;
}

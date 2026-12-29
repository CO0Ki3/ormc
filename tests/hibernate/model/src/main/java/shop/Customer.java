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
    @Embedded
    @AttributeOverride(name = "zipCode", column = @Column(name = "work_zip"))
    @AttributeOverride(name = "city", column = @Column(name = "work_city"))
    Address work;
    @Transient
    int visits;
}

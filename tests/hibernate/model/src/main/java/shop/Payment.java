package shop;

import jakarta.persistence.*;

@Entity
@DiscriminatorColumn(name = "kind")
public abstract class Payment extends BaseEntity {
    long amount;
}

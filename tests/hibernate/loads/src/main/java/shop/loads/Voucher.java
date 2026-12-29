package shop.loads;

import jakarta.persistence.*;

/** Nothing can stand in for an object of a final class. */
@Entity
public final class Voucher {
    @Id Long id;
    String text;
    @ManyToOne Maker maker;
}

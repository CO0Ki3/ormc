package shop.saves;

import jakarta.persistence.*;
import java.io.Serializable;
import java.time.Instant;
import java.util.Objects;
import java.util.UUID;
import org.hibernate.annotations.CreationTimestamp;
import org.hibernate.annotations.DynamicInsert;
import org.hibernate.annotations.DynamicUpdate;
import org.hibernate.annotations.Formula;
import org.hibernate.annotations.Immutable;
import org.hibernate.annotations.SQLDelete;
import org.hibernate.annotations.SQLRestriction;
import org.hibernate.annotations.UpdateTimestamp;
import org.springframework.data.domain.Persistable;

// One entity for each way to get an id, and for each thing that changes what is written.

@Entity class Maker {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

enum Color { RED, BLUE }

/** The most common one: the database gives the id. */
@Entity class Mug {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    int price;
    @Enumerated(EnumType.STRING) Color color;
    boolean isSold;
    @ManyToOne(fetch = FetchType.LAZY) Maker maker;
}

@Entity class Cup {
    @Id @GeneratedValue Long id;
    String name;
}

@Entity class Jar {
    @Id
    @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "jar_ids")
    @SequenceGenerator(name = "jar_ids", sequenceName = "jar_numbers", allocationSize = 1)
    Long id;
    String name;
}

@Entity
@SequenceGenerator(name = "pot_ids", sequenceName = "pot_numbers", allocationSize = 20)
class Pot {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE, generator = "pot_ids") Long id;
    String name;
}

@Entity class Pan {
    @Id @GeneratedValue(strategy = GenerationType.TABLE) Long id;
    String name;
}

@Entity class Lid {
    @Id @GeneratedValue(strategy = GenerationType.UUID) String id;
    String name;
}

@Entity class Tin {
    @Id @GeneratedValue UUID id;
    String name;
}

@Entity class Fork {
    @Id String id;
    String name;
}

@Entity class Spoon {
    @Id String id;
    @Version Long version;
    String name;
}

@Entity class Plate {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @Version int version;
    String name;
}

@Entity class Knife {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) long id;
    String name;
}

@Entity class Tray implements Persistable<String> {
    @Id String id;
    String name;
    @Transient boolean isNew = true;

    @Override public String getId() {
        return id;
    }

    @Override public boolean isNew() {
        return isNew;
    }

    @PostLoad @PostPersist void stored() {
        isNew = false;
    }
}

@Embeddable class DishId implements Serializable {
    Long shop;
    String code;

    @Override public boolean equals(Object o) {
        return o instanceof DishId d && d.shop.equals(shop) && d.code.equals(code);
    }

    @Override public int hashCode() {
        return code.hashCode();
    }
}

@Entity class Dish {
    @EmbeddedId DishId id;
    String name;
}

/** Only the columns that have a value, or that changed. */
@Entity @DynamicInsert @DynamicUpdate class Wok {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    Integer price;
}

@Entity class Kettle {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @CreationTimestamp Instant createdAt;
    @UpdateTimestamp Instant updatedAt;
}

@Entity @DiscriminatorColumn(name = "kind") class Drink {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity @DiscriminatorValue("TEA") class Tea extends Drink {
    String leaf;
}

@Entity @Inheritance(strategy = InheritanceType.JOINED) class Lamp {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity class DeskLamp extends Lamp {
    int height;
}

@Embeddable class Size {
    int width;
    int height;
}

@Entity class Crate {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @Embedded Size size;
    String name;
}

/** Values that others may not write. */
@Entity class Note {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @Column(updatable = false) String author;
    @Column(insertable = false) String editor;
    @Column(name = "maker_id", insertable = false, updatable = false) Long makerId;
    @ManyToOne(fetch = FetchType.LAZY) @JoinColumn(name = "maker_id") Maker maker;
    @Formula("upper(name)") String title;
    String name;
}

/** A row that stays and only looks deleted. */
@Entity
@SQLDelete(sql = "update toy set is_gone = true where id = ?")
@SQLRestriction("is_gone = false")
class Toy {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    boolean isGone;
}

/** What a class above says about the rows of others. */
@MappedSuperclass
@DynamicUpdate
@SQLDelete(sql = "update doll set is_gone = true where id = ?")
@SQLRestriction("is_gone = false")
abstract class Kept {
    boolean isGone;
}

@Entity class Doll extends Kept {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity @Immutable class Rule {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

/** An id of two columns, without a class of its own in the entity. */
class PriceId implements Serializable {
    Long shop;
    String code;

    PriceId() {}

    PriceId(Long shop, String code) {
        this.shop = shop;
        this.code = code;
    }

    @Override public boolean equals(Object o) {
        return o instanceof PriceId p && p.shop.equals(shop) && p.code.equals(code);
    }

    @Override public int hashCode() {
        return code.hashCode();
    }
}

@Entity @IdClass(PriceId.class) class Price {
    @Id Long shop;
    @Id String code;
    String name;
}

@Entity class Plan {
    @Id String id;
}

@Entity class Guest {
    @Id String id;
}

@Embeddable class SeatId implements Serializable {
    String planId;
    String guestId;

    @Override public boolean equals(Object o) {
        return o instanceof SeatId s && Objects.equals(s.planId, planId)
            && Objects.equals(s.guestId, guestId);
    }

    @Override public int hashCode() {
        return Objects.hash(planId, guestId);
    }
}

/** An id whose parts come from two others. */
@Entity class Seat {
    @EmbeddedId SeatId id;
    @MapsId("planId") @ManyToOne(fetch = FetchType.LAZY) Plan plan;
    @MapsId("guestId") @ManyToOne(fetch = FetchType.LAZY) Guest guest;
    String name;
}

/** Tables of their own, and a column that says which it is all the same. */
@Entity
@Inheritance(strategy = InheritanceType.JOINED)
@DiscriminatorColumn(name = "kind")
abstract class Bill {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity @DiscriminatorValue("ONCE") class OnceBill extends Bill {
    int paid;
}

@Entity class MonthlyBill extends Bill {
    int due;
}

/** Its name in queries is not that of the class. */
@Entity(name = "shop_info") class ShopInfo {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

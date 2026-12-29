package shop.loads;

import jakarta.persistence.*;
import java.util.*;
import org.hibernate.annotations.SQLRestriction;

// More ways to say where a key is and what counts.

/** Always has a key, which is in the table of that. */
@Entity
class Safe {
    @Id Long id;
    String name;
    @OneToOne(mappedBy = "safe", optional = false) SafeKey safeKey;
}

@Entity
class SafeKey {
    @Id Long id;
    String shape;
    @OneToOne(fetch = FetchType.LAZY) Safe safe;
}

@Entity
class SafeUse {
    @Id Long id;
    @ManyToOne Safe safe;
}

/** Has the same id as its letter. */
@Entity
class Invoice {
    @Id Long id;
    String number;
    @OneToOne @PrimaryKeyJoinColumn Letter letter;
}

@Entity
class Letter {
    @Id Long id;
    String text;
    @OneToOne(mappedBy = "letter") Invoice invoice;
}

@Entity
class InvoiceUse {
    @Id Long id;
    @ManyToOne Invoice invoice;
}

/** Shows only some of what it has. */
@Entity
class Board {
    @Id Long id;
    String name;
    @OneToMany(mappedBy = "board", fetch = FetchType.EAGER)
    @SQLRestriction("hidden = false")
    List<Notice> notices = new ArrayList<>();
}

@Entity
class Notice {
    @Id Long id;
    boolean hidden;
    String text;
    @ManyToOne(fetch = FetchType.LAZY) Board board;
}

@Entity
class BoardUse {
    @Id Long id;
    @ManyToOne Board board;
}

/** The other side has the same id as this. */
@Entity
class Vendor {
    @Id Long id;
    String name;
    @OneToOne(mappedBy = "vendor") VendorInfo info;
}

@Entity
class VendorInfo {
    @Id Long id;
    String text;
    @OneToOne(fetch = FetchType.LAZY) @MapsId Vendor vendor;
    @OneToMany(mappedBy = "info", fetch = FetchType.EAGER) List<VendorPhone> phones = new ArrayList<>();
}

@Entity
class VendorPhone {
    @Id Long id;
    String number;
    @ManyToOne(fetch = FetchType.LAZY) VendorInfo info;
}

/** Has nothing but an id, and those that inherit from it inherit from each other. */
@Entity
@Inheritance
class Vehicle {
    @Id Long id;
}

@Entity
class Truck extends Vehicle {
    int volume;
    @ManyToOne Maker maker;
}

@Entity
class CoolTruck extends Truck {
    @ManyToOne Region region;
}

@Entity
class VehicleUse {
    @Id Long id;
    @ManyToOne Vehicle vehicle;
}

/** Knows others, who do not know that. */
@Entity
class Neighbor {
    @Id Long id;
    @ManyToOne Neighbor best;
    @ManyToMany(fetch = FetchType.EAGER) Set<Neighbor> friends = new HashSet<>();
}

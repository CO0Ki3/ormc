package shop.loads;

import jakarta.persistence.*;
import jakarta.validation.constraints.NotNull;
import java.util.*;
import org.hibernate.annotations.BatchSize;
import org.hibernate.annotations.Fetch;
import org.hibernate.annotations.FetchMode;
import org.hibernate.annotations.NotFound;
import org.hibernate.annotations.NotFoundAction;
import org.hibernate.annotations.SQLRestriction;

// What annotations of Hibernate and other mappings change.

@Entity
@BatchSize(size = 5)
class Shelf {
    @Id Long id;
    String name;
    @ManyToOne Maker maker;
}

@Entity
class Box {
    @Id Long id;
    @ManyToOne Shelf shelf;
}

@Entity
class Crate {
    @Id Long id;
    String name;
    @OneToMany(mappedBy = "crate", fetch = FetchType.EAGER)
    @BatchSize(size = 5)
    List<Bottle> bottles = new ArrayList<>();
}

@Entity
class Bottle {
    @Id Long id;
    String name;
    @ManyToOne(fetch = FetchType.LAZY) Crate crate;
}

@Entity
class Rack {
    @Id Long id;
    String name;
    @OneToMany(mappedBy = "rack", fetch = FetchType.EAGER)
    @Fetch(FetchMode.SUBSELECT)
    List<Coat> coats = new ArrayList<>();
}

@Entity
class Coat {
    @Id Long id;
    String name;
    @ManyToOne(fetch = FetchType.LAZY) Rack rack;
}

@Entity
class Ticket {
    @Id Long id;
    @ManyToOne @Fetch(FetchMode.SELECT) Maker by;
    @ManyToOne(fetch = FetchType.LAZY) @Fetch(FetchMode.JOIN) Region region;
    @ManyToOne @NotFound(action = NotFoundAction.IGNORE) Label label;
    @ManyToOne(fetch = FetchType.LAZY) @NotFound(action = NotFoundAction.IGNORE) Shelf shelf;
}

@Entity
class TicketUse {
    @Id Long id;
    @ManyToOne Ticket ticket;
}

@Entity
@Inheritance
@DiscriminatorColumn(name = "kind")
class Pay {
    @Id Long id;
    long amount;
}

@Entity
class CashPay extends Pay {
    String note;
    @ManyToOne Maker till;
}

@Entity
class CardPay extends Pay {
    String number;
}

@Entity
class Bill {
    @Id Long id;
    @ManyToOne Pay pay;
}

@Entity
class CashBill {
    @Id Long id;
    @ManyToOne CashPay pay;
}

@Entity
@Inheritance(strategy = InheritanceType.JOINED)
class Delivery {
    @Id Long id;
    String place;
    @ManyToOne Region region;
}

@Entity
class CourierDelivery extends Delivery {
    String courier;
    @ManyToOne Maker vehicle;
}

@Entity
class PickupDelivery extends Delivery {
    String door;
}

@Entity
class Shipment {
    @Id Long id;
    @ManyToOne Delivery delivery;
}

@Entity
class CourierShipment {
    @Id Long id;
    @ManyToOne CourierDelivery delivery;
}

@Entity
class Route {
    @Id Long id;
    @OneToMany(fetch = FetchType.EAGER) List<Delivery> stops = new ArrayList<>();
    @OneToMany(fetch = FetchType.EAGER) @JoinColumn(name = "paid_on") Set<Pay> pays = new HashSet<>();
}

@Embeddable
class Contact {
    String phone;
    @ManyToOne @JoinColumn(name = "via_id") Maker via;
}

@Entity
class Branch {
    @Id Long id;
    @Embedded Contact contact;
}

@Entity
class Sign {
    @Id Long id;
    @ManyToOne Branch branch;
}

@Entity
@SQLRestriction("hidden = false")
class Offer {
    @Id Long id;
    boolean hidden;
    @ManyToOne Maker maker;
    @ManyToOne(fetch = FetchType.LAZY) Leaflet leaflet;
}

@Entity
class Leaflet {
    @Id Long id;
    @OneToMany(mappedBy = "leaflet", fetch = FetchType.EAGER) List<Offer> offers = new ArrayList<>();
}

@Entity
class Ad {
    @Id Long id;
    @ManyToOne @NotNull Offer offer;
}

@Entity
class AdSpace {
    @Id Long id;
    @ManyToOne Ad ad;
}

@Entity
class Coded {
    @Id Long id;
    @Column(unique = true) String code;
    String name;
}

@Entity
class Scan {
    @Id Long id;
    @ManyToOne @JoinColumn(name = "coded", referencedColumnName = "code") Coded coded;
    @ManyToOne(fetch = FetchType.LAZY) @JoinColumn(name = "later", referencedColumnName = "code") Coded later;
}

@Entity
class ScanCheck {
    @Id Long id;
    @ManyToOne Scan scan;
}

@Embeddable
class SeatId implements java.io.Serializable {
    Long hall;
    Long number;

    public boolean equals(Object o) {
        return o instanceof SeatId s && s.hall.equals(hall) && s.number.equals(number);
    }

    public int hashCode() {
        return Objects.hash(hall, number);
    }
}

@Entity
class Seat {
    @EmbeddedId SeatId id;
    String name;
    @ManyToOne Maker maker;
}

@Entity
class Booking {
    @Id Long id;
    @ManyToOne
    @JoinColumns({@JoinColumn(name = "hall"), @JoinColumn(name = "seat_number")})
    Seat seat;
}

@Entity
class Album {
    @Id Long id;
    @OneToMany(mappedBy = "album", fetch = FetchType.EAGER)
    @MapKey(name = "name")
    Map<String, Photo> photos = new HashMap<>();
}

@Entity
class Photo {
    @Id Long id;
    String name;
    @ManyToOne(fetch = FetchType.LAZY) Album album;
}

@Entity
class Playlist {
    @Id Long id;
    @ManyToMany(fetch = FetchType.EAGER) @OrderColumn List<Label> songs = new ArrayList<>();
}

@Entity
class Fair {
    @Id Long id;
    @ManyToMany(fetch = FetchType.EAGER) Set<Offer> offers = new HashSet<>();
}

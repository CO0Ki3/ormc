package shop.flushes;

import jakarta.persistence.*;
import java.util.*;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

/** With every kind of collection, each of which starts empty. */
@Entity class Basket {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "basket", cascade = CascadeType.ALL, orphanRemoval = true) List<BasketLine> lines = new ArrayList<>();
}

@Entity class BasketLine {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Basket basket;
}

/** Without a cascade. */
@Entity class Rack {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "rack", orphanRemoval = true) List<RackPlace> places = new ArrayList<>();
}

@Entity class RackPlace {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Rack rack;
}

/** Nothing happens to those that are gone. */
@Entity class Stand {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "stand", cascade = CascadeType.ALL) List<StandPart> parts = new ArrayList<>();
    @OneToMany(mappedBy = "stand") List<StandNote> notes = new ArrayList<>();
}

@Entity class StandPart {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Stand stand;
}

@Entity class StandNote {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Stand stand;
}

/** The rows belong to the object itself. */
@Entity class Hat {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ElementCollection List<String> colors = new ArrayList<>();
    @ElementCollection Set<String> sizes = new HashSet<>();
}

@Entity class Club {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ManyToMany List<Guest> members = new ArrayList<>();
    @ManyToMany @JoinTable(name = "club_helpers") Set<Guest> helpers = new HashSet<>();
}

@Entity class Till {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany @JoinColumn(name = "till_id") List<Drawer> drawers = new ArrayList<>();
}

@Entity class Drawer {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
}

/** Loaded with the object. */
@Entity class Vault {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "vault", cascade = CascadeType.ALL, orphanRemoval = true, fetch = FetchType.EAGER) List<VaultBox> boxes = new ArrayList<>();
    @ElementCollection(fetch = FetchType.EAGER) Set<String> codes = new HashSet<>();
}

@Entity class VaultBox {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Vault vault;
}

/** Most of this is loaded at once, over several steps. */
@Entity class Guest {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ElementCollection(fetch = FetchType.EAGER) List<String> roles = new ArrayList<>();
}

@Entity class Scent {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity class Soap {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "soap", fetch = FetchType.EAGER) @OrderBy("id") Set<Review> reviews;
    @OneToMany(mappedBy = "soap", fetch = FetchType.EAGER) @OrderBy("id") Set<SoapImage> images;
    @OneToMany(mappedBy = "soap", fetch = FetchType.EAGER) @OrderBy("id") Set<SoapKind> kinds;
}

@Entity class SoapImage {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne Soap soap;
}

@Entity class SoapKind {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne Soap soap;
    @ManyToOne Guest guest;
    @ManyToOne Scent scent;
}

@Entity class Review {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String text;
    @ManyToOne Soap soap;
    @ManyToOne Guest guest;
    @ManyToOne(fetch = FetchType.LAZY) Review parent;
    @OneToMany(mappedBy = "parent", orphanRemoval = true) List<Review> answers = new ArrayList<>();
}

@Entity class Trip {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Stop start;
    @ManyToOne(fetch = FetchType.LAZY) Stop end;
}

@Entity class Stop {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;

    void setName(String name) {
        this.name = name;
    }
}

interface Baskets extends JpaRepository<Basket, Long> {}
interface Racks extends JpaRepository<Rack, Long> {}
interface Stands extends JpaRepository<Stand, Long> {}
interface Hats extends JpaRepository<Hat, Long> {}
interface Clubs extends JpaRepository<Club, Long> {}
interface Tills extends JpaRepository<Till, Long> {}
interface Vaults extends JpaRepository<Vault, Long> {}
interface Reviews extends JpaRepository<Review, Long> {}
interface Soaps extends JpaRepository<Soap, Long> {}
interface Trips extends JpaRepository<Trip, Long> {}

/** Objects that the code makes itself, with the id of a row that is there. */
@Service
@Transactional
public class Merges {
    private final Baskets baskets;
    private final Racks racks;
    private final Stands stands;
    private final Hats hats;
    private final Clubs clubs;
    private final Tills tills;
    private final Vaults vaults;
    private final Reviews reviews;
    private final Soaps soaps;
    private final Trips trips;

    Merges(Baskets baskets, Racks racks, Stands stands, Hats hats, Clubs clubs, Tills tills, Vaults vaults,
        Reviews reviews, Soaps soaps, Trips trips) {
        this.baskets = baskets;
        this.racks = racks;
        this.stands = stands;
        this.hats = hats;
        this.clubs = clubs;
        this.tills = tills;
        this.vaults = vaults;
        this.reviews = reviews;
        this.soaps = soaps;
        this.trips = trips;
    }

    public void basketEmpty() {
        Basket basket = new Basket();
        basket.id = 1L;
        basket.name = "x";
        baskets.save(basket);
    }

    public void basketNull() {
        Basket basket = new Basket();
        basket.id = 1L;
        basket.name = "x";
        basket.lines = null;
        baskets.save(basket);
    }

    public void basketFilled() {
        Basket basket = new Basket();
        basket.id = 1L;
        basket.name = "x";
        BasketLine line = new BasketLine();
        line.basket = basket;
        basket.lines.add(line);
        baskets.save(basket);
    }

    public void rackEmpty() {
        Rack rack = new Rack();
        rack.id = 1L;
        rack.name = "x";
        racks.save(rack);
    }

    public void rackNull() {
        Rack rack = new Rack();
        rack.id = 1L;
        rack.name = "x";
        rack.places = null;
        racks.save(rack);
    }

    public void standEmpty() {
        Stand stand = new Stand();
        stand.id = 1L;
        stand.name = "x";
        stands.save(stand);
    }

    public void standNull() {
        Stand stand = new Stand();
        stand.id = 1L;
        stand.name = "x";
        stand.parts = null;
        stand.notes = null;
        stands.save(stand);
    }

    public void hatEmpty() {
        Hat hat = new Hat();
        hat.id = 1L;
        hat.name = "x";
        hats.save(hat);
    }

    public void hatNull() {
        Hat hat = new Hat();
        hat.id = 1L;
        hat.name = "x";
        hat.colors = null;
        hat.sizes = null;
        hats.save(hat);
    }

    public void hatFilled() {
        Hat hat = new Hat();
        hat.id = 1L;
        hat.name = "x";
        hat.colors.add("blue");
        hat.sizes.add("L");
        hats.save(hat);
    }

    public void clubEmpty() {
        Club club = new Club();
        club.id = 1L;
        club.name = "x";
        clubs.save(club);
    }

    public void clubNull() {
        Club club = new Club();
        club.id = 1L;
        club.name = "x";
        club.members = null;
        club.helpers = null;
        clubs.save(club);
    }

    public void tillEmpty() {
        Till till = new Till();
        till.id = 1L;
        till.name = "x";
        tills.save(till);
    }

    public void tillNull() {
        Till till = new Till();
        till.id = 1L;
        till.name = "x";
        till.drawers = null;
        tills.save(till);
    }

    public void vaultEmpty() {
        Vault vault = new Vault();
        vault.id = 1L;
        vault.name = "x";
        vaults.save(vault);
    }

    public void vaultNull() {
        Vault vault = new Vault();
        vault.id = 1L;
        vault.name = "x";
        vault.boxes = null;
        vault.codes = null;
        vaults.save(vault);
    }

    public void findReview() {
        reviews.findById(1L);
    }

    public void saveReview() {
        Review review = new Review();
        review.id = 1L;
        review.text = "x";
        reviews.save(review);
    }

    public void findSoap() {
        soaps.findById(1L);
    }

    public void saveSoap() {
        Soap soap = new Soap();
        soap.id = 1L;
        soap.name = "x";
        soaps.save(soap);
    }

    /** The updates go by when the code has read them. */
    public void changeBothEnds() {
        Trip trip = trips.findById(1L).orElseThrow();
        trip.end.setName("b");
        trip.start.setName("a");
    }
}

/** Without a transaction, each call has its own. */
@Service
class Alone {
    private final Carts carts;
    private final Bills bills;
    private final Baskets baskets;

    Alone(Carts carts, Bills bills, Baskets baskets) {
        this.carts = carts;
        this.bills = bills;
        this.baskets = baskets;
    }

    public void saveAll() {
        Cart cart = carts.findById(1L).orElseThrow();
        cart.setOwner("x");
        carts.saveAll(List.of(cart, new Cart("a"), new Cart("b")));
    }

    public void saveAllNumbered() {
        Bill bill = bills.findById(1L).orElseThrow();
        bill.setNote("x");
        bills.saveAll(List.of(bill, new Bill("a"), new Bill("b")));
    }

    public void saveAllGiven(List<Cart> given) {
        carts.saveAll(given);
    }

    public void saveAllGivenAndFlush(List<Cart> given) {
        carts.saveAllAndFlush(given);
    }

    public void deleteAllGiven(List<Cart> given) {
        carts.deleteAll(given);
    }

    public void deleteAllCarts() {
        carts.deleteAll();
    }

    public void deleteAllById() {
        carts.deleteAllById(List.of(1L, 2L));
    }

    public void saveBasket() {
        Basket basket = new Basket();
        basket.id = 1L;
        basket.name = "x";
        basket.lines.add(new BasketLine());
        baskets.save(basket);
    }
}

package shop.loads;

import jakarta.persistence.*;

// One association after the other, most of them with the default of JPA.

@Entity
class Region {
    @Id Long id;
    String name;
}

@Entity
class Country {
    @Id Long id;
    String name;
    @ManyToOne Region region;
}

@Entity
class City {
    @Id Long id;
    String name;
    @ManyToOne Country country;
}

@Entity
class Buyer {
    @Id Long id;
    String name;
    @ManyToOne City city;
}

@Entity
class Purchase {
    @Id Long id;
    int total;
    @ManyToOne Buyer buyer;
    @ManyToOne Buyer giftFor;
    @ManyToOne(fetch = FetchType.LAZY) City sentTo;
}

@Entity
class Refund {
    @Id Long id;
    @ManyToOne(optional = false) Purchase purchase;
    @ManyToOne @JoinColumn(name = "made_in", nullable = false) Region region;
    @ManyToOne(fetch = FetchType.LAZY) Purchase replacement;
}

/** Has a list of what always has something else. */
@Entity
class Audit {
    @Id Long id;
    @OneToMany(fetch = FetchType.EAGER) @JoinColumn(name = "audit_id") java.util.List<Refund> refunds = new java.util.ArrayList<>();
}

@Entity
class Complaint {
    @Id Long id;
    @ManyToOne Refund refund;
}

@Entity
class Escalation {
    @Id Long id;
    @ManyToOne Complaint complaint;
}

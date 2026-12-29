package shop.saves;

import jakarta.persistence.*;
import java.io.Serializable;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Objects;
import java.util.Set;

// One entity for each way to hold others.

@Entity class Shirt {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ElementCollection Set<String> colors = new HashSet<>();
}

@Entity class Coat {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ElementCollection List<String> sizes = new ArrayList<>();
}

@Entity class Writer {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ManyToMany(mappedBy = "writers") Set<Book> books = new HashSet<>();
}

@Entity class Book {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ManyToMany Set<Writer> writers = new HashSet<>();
}

@Entity class Film {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ManyToMany List<Writer> writers = new ArrayList<>();
}

/** The most common group, with a group below. */
@Entity class Cart {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "cart", cascade = CascadeType.ALL, orphanRemoval = true)
    List<CartItem> items = new ArrayList<>();
}

@Entity class CartItem {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    int amount;
    @ManyToOne(fetch = FetchType.LAZY) Cart cart;
    @OneToMany(mappedBy = "item", cascade = CascadeType.ALL)
    List<CartOption> options = new ArrayList<>();
}

@Entity class CartOption {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String text;
    @ManyToOne(fetch = FetchType.LAZY) CartItem item;
}

/** With ids that are there before the row. */
@Entity @Table(name = "orders") class Order {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE) Long id;
    String name;
    @OneToMany(mappedBy = "order", cascade = CascadeType.ALL)
    List<OrderLine> lines = new ArrayList<>();
}

@Entity class OrderLine {
    @Id @GeneratedValue(strategy = GenerationType.SEQUENCE) Long id;
    int amount;
    @ManyToOne(fetch = FetchType.LAZY) Order order;
}

@Entity class Shelf {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(mappedBy = "shelf") List<ShelfItem> items = new ArrayList<>();
}

@Entity class ShelfItem {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    @ManyToOne(fetch = FetchType.LAZY) Shelf shelf;
}

@Entity class Box {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(cascade = CascadeType.ALL, orphanRemoval = true) @JoinColumn(name = "box_id")
    List<BoxPart> parts = new ArrayList<>();
}

@Entity class BoxPart {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity class Chest {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(cascade = CascadeType.ALL) List<ChestPart> parts = new ArrayList<>();
}

@Entity class ChestPart {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
}

@Entity class Person {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToOne(mappedBy = "person", cascade = CascadeType.ALL, orphanRemoval = true) Profile profile;
}

@Entity class Profile {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String text;
    @OneToOne(fetch = FetchType.LAZY) Person person;
}

@Entity class Address {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String city;
}

@Entity class Parcel {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ManyToOne(fetch = FetchType.LAZY, cascade = CascadeType.ALL) Address address;
}

@Entity class Letter {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToOne(fetch = FetchType.LAZY, cascade = CascadeType.PERSIST) Address address;
}

/** The id is that of the owner. */
@Entity class Permit {
    @Id Long id;
    @MapsId @OneToOne(fetch = FetchType.LAZY) Person owner;
    String name;
}

/** What it leads to is loaded with it. */
@Entity class Chair {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @ManyToOne Maker maker;
    @OneToMany(mappedBy = "chair", fetch = FetchType.EAGER, cascade = CascadeType.ALL)
    List<ChairPart> parts = new ArrayList<>();
}

@Entity class ChairPart {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    int height;
    @ManyToOne Chair chair;
}

/** Its parts have an id of two columns, and the key to this in another one. */
@Entity class Rack {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY) Long id;
    String name;
    @OneToMany(cascade = CascadeType.ALL, orphanRemoval = true) @JoinColumn(name = "rack_id")
    List<RackSlot> slots = new ArrayList<>();
}

class SlotId implements Serializable {
    Long line;
    String code;

    @Override public boolean equals(Object o) {
        return o instanceof SlotId s && Objects.equals(s.line, line) && Objects.equals(s.code, code);
    }

    @Override public int hashCode() {
        return Objects.hash(line, code);
    }
}

@Entity @IdClass(SlotId.class) class RackSlot {
    @Id Long line;
    @Id String code;
    String name;
}

/** The key is a part of the id. */
@Entity class Ledge {
    @Id String id;
    String name;
    @OneToMany(cascade = CascadeType.ALL, orphanRemoval = true) @JoinColumn(name = "ledge_id")
    List<LedgeSlot> slots = new ArrayList<>();
}

class LedgeSlotId implements Serializable {
    String code;
    String ledgeId;

    @Override public boolean equals(Object o) {
        return o instanceof LedgeSlotId s && Objects.equals(s.code, code) && Objects.equals(s.ledgeId, ledgeId);
    }

    @Override public int hashCode() {
        return Objects.hash(code, ledgeId);
    }
}

@Entity @IdClass(LedgeSlotId.class) class LedgeSlot {
    @Id String code;
    @Id @Column(name = "ledge_id") String ledgeId;
    String name;
}

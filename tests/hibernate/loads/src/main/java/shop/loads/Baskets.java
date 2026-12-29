package shop.loads;

import jakarta.persistence.*;
import java.util.*;

// Collections that are loaded at once.

@Entity
class Maker {
    @Id Long id;
    String name;
}

@Entity
class Label {
    @Id Long id;
    String text;
}

@Entity
class Product {
    @Id Long id;
    String name;
    @ManyToOne Maker maker;
    @ManyToMany(fetch = FetchType.EAGER) Set<Label> labels = new HashSet<>();
    @ElementCollection(fetch = FetchType.EAGER) Set<String> colors = new HashSet<>();
}

@Entity
class Basket {
    @Id Long id;
    String name;
    @OneToMany(mappedBy = "basket", fetch = FetchType.EAGER) List<BasketItem> items = new ArrayList<>();
}

@Entity
class BasketItem {
    @Id Long id;
    int amount;
    @ManyToOne Basket basket;
    @ManyToOne Product product;
}

@Entity
class Stock {
    @Id Long id;
    @ManyToOne Product product;
}

/** Two lists, a set and plain values. */
@Entity
class Catalog {
    @Id Long id;
    String name;
    @ManyToOne Maker maker;
    @OneToMany(mappedBy = "catalog", fetch = FetchType.EAGER)
    @OrderBy("title desc, id")
    List<Page> pages = new ArrayList<>();
    @OneToMany(fetch = FetchType.EAGER)
    @JoinColumn(name = "part_of")
    Set<Section> sections = new HashSet<>();
    @ElementCollection(fetch = FetchType.EAGER) List<String> words = new ArrayList<>();
}

@Entity
class Page {
    @Id Long id;
    String title;
    @ManyToOne(fetch = FetchType.LAZY) Catalog catalog;
    @ManyToOne Maker printer;
    @ManyToMany(fetch = FetchType.EAGER) Set<Label> labels = new HashSet<>();
}

@Entity
class Section {
    @Id Long id;
    String title;
    @ManyToOne Maker printer;
    @ManyToMany(fetch = FetchType.EAGER) Set<Label> labels = new HashSet<>();
    @ElementCollection(fetch = FetchType.EAGER) List<String> words = new ArrayList<>();
}

@Entity
class CatalogOrder {
    @Id Long id;
    @ManyToOne Catalog catalog;
}

/** A list whose key both sides have, and only one of them says so. */
@Entity
class PenCase {
    @Id Long id;
    @OneToMany(fetch = FetchType.EAGER)
    @JoinColumn(name = "pen_case_id")
    @OrderBy
    List<Pen> pens = new ArrayList<>();
}

/** Not loaded at once, so only a query brings the labels in order. */
@Entity
class Display {
    @Id Long id;
    String name;
    @ManyToMany @OrderBy("text desc") List<Label> labels = new ArrayList<>();
    @ManyToMany @JoinTable(name = "display_back") @OrderBy Set<Label> back = new HashSet<>();
    @ElementCollection List<String> notes = new ArrayList<>();
    @ElementCollection @OrderBy Set<String> hints = new HashSet<>();
}

@Entity
class Poster {
    @Id Long id;
    @ManyToMany(fetch = FetchType.EAGER) @OrderBy("id desc") List<Label> labels = new ArrayList<>();
    @ElementCollection(fetch = FetchType.EAGER) @OrderBy Set<String> notes = new HashSet<>();
}

@Entity
class PosterOrder {
    @Id Long id;
    @ManyToOne Poster poster;
}

@Entity
class Pen {
    @Id Long id;
    String color;
    @ManyToOne PenCase penCase;
}

@Entity
class Topic {
    @Id Long id;
    String name;
    @ManyToMany(mappedBy = "topics", fetch = FetchType.EAGER) Set<Article> articles = new HashSet<>();
}

@Entity
class Article {
    @Id Long id;
    String title;
    @ManyToMany(fetch = FetchType.EAGER) Set<Topic> topics = new HashSet<>();
    @ManyToOne Maker subject;
}

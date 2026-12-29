package shop.loads;

import jakarta.persistence.*;

// One to one, where only one side has the key.

@Entity
class Member {
    @Id Long id;
    String name;
    @OneToOne(mappedBy = "member") Card card;
    @OneToOne(mappedBy = "member", fetch = FetchType.LAZY) Locker locker;
}

@Entity
class Card {
    @Id Long id;
    String number;
    @OneToOne Member member;
}

@Entity
class Locker {
    @Id Long id;
    int number;
    @OneToOne(fetch = FetchType.LAZY) Member member;
}

@Entity
class Visit {
    @Id Long id;
    @ManyToOne Member member;
}

@Entity
class Receipt {
    @Id Long id;
    @ManyToOne Visit visit;
}

@Entity
class ReceiptCopy {
    @Id Long id;
    @ManyToOne Receipt receipt;
}

@Entity
class Clerk {
    @Id Long id;
    String name;
    @ManyToOne Desk desk;
}

@Entity
class Desk {
    @Id Long id;
    String name;
    @ManyToOne Clerk clerk;
}

/** Has the id of the clerk. */
@Entity
class Badge {
    @Id Long id;
    String code;
    @OneToOne @MapsId Region region;
}

@Entity
class BadgeScan {
    @Id Long id;
    @ManyToOne Badge badge;
}

/** Has the id of something that has the id of something else. */
@Entity
class Pin {
    @Id Long id;
    @OneToOne @MapsId Badge badge;
    @ElementCollection(fetch = FetchType.EAGER) java.util.Set<String> colors = new java.util.HashSet<>();
}

@Entity
class PinUse {
    @Id Long id;
    @ManyToOne Pin pin;
}

@Entity
class Lanyard {
    @Id Long id;
    @ManyToMany(fetch = FetchType.EAGER) java.util.Set<Pin> pins = new java.util.HashSet<>();
}

@Entity
class Category {
    @Id Long id;
    String name;
    @ManyToOne Category parent;
}

@Entity
class Folder {
    @Id Long id;
    String name;
    @ManyToOne(fetch = FetchType.LAZY) Folder parent;
    @OneToMany(mappedBy = "parent", fetch = FetchType.EAGER) java.util.List<Folder> children = new java.util.ArrayList<>();
}

@Entity
class FolderLink {
    @Id Long id;
    @ManyToOne Folder folder;
}

@Entity
class Depot {
    @Id Long id;
    @OneToMany(mappedBy = "origin", fetch = FetchType.EAGER) java.util.Set<Transfer> outgoing = new java.util.HashSet<>();
    @OneToMany(mappedBy = "target", fetch = FetchType.EAGER) java.util.Set<Transfer> incoming = new java.util.HashSet<>();
}

@Entity
class Transfer {
    @Id Long id;
    @ManyToOne Depot origin;
    @ManyToOne Depot target;
}

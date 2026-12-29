package shop.loads;

import jakarta.persistence.EntityManager;
import jakarta.persistence.EntityManagerFactory;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.TreeSet;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.logging.LogManager;
import org.hibernate.boot.model.naming.CamelCaseToUnderscoresNamingStrategy;
import org.hibernate.cfg.Configuration;
import org.hibernate.resource.jdbc.spi.StatementInspector;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.support.JpaRepositoryFactory;

/**
 * Prints what Hibernate sends for queries whose entities have associations that are loaded at
 * once. Unlike for the other queries there are rows, since nothing is loaded without them.
 */
public class Main {
    private static final Class<?>[] ENTITIES = {
        Region.class, Country.class, City.class, Buyer.class, Purchase.class, Refund.class,
        Complaint.class, Escalation.class, Audit.class, Maker.class, Label.class, Product.class, Basket.class,
        BasketItem.class, Stock.class, Catalog.class, Page.class, Section.class,
        CatalogOrder.class, PenCase.class, Pen.class, Topic.class, Article.class, Member.class,
        Card.class, Locker.class, Visit.class, Receipt.class, ReceiptCopy.class, Clerk.class,
        Desk.class, Badge.class, BadgeScan.class, Pin.class, PinUse.class, Lanyard.class, Display.class, Poster.class, PosterOrder.class, Category.class, Folder.class, FolderLink.class,
        Depot.class, Transfer.class, Shelf.class, Box.class, Crate.class, Bottle.class,
        Rack.class, Coat.class, Ticket.class, TicketUse.class, Pay.class, CashPay.class,
        CardPay.class, Bill.class, CashBill.class, Delivery.class, CourierDelivery.class,
        PickupDelivery.class, Shipment.class, CourierShipment.class, Route.class, Branch.class,
        Sign.class, Offer.class, Leaflet.class, Ad.class, AdSpace.class, Voucher.class, Flyer.class,
        Sticker.class, Stamp.class, Coupon.class, CouponUse.class, Coded.class, Scan.class,
        ScanCheck.class, Seat.class, Booking.class, Album.class, Photo.class, Playlist.class,
        Fair.class, Safe.class, SafeKey.class, SafeUse.class, Invoice.class, Letter.class,
        InvoiceUse.class, Board.class, Notice.class, BoardUse.class, Vendor.class,
        VendorInfo.class, VendorPhone.class, Vehicle.class, Truck.class, CoolTruck.class,
        VehicleUse.class, Neighbor.class,
    };
    static final List<String> SENT = new ArrayList<>();

    public static void main(String[] args) throws Exception {
        try (var factory = factory(args[0], args.length > 1 ? args[1] : null)) {
            try (var manager = factory.createEntityManager()) {
                manager.getTransaction().begin();
                // Each has a row for everything it refers to, and shares it with no other.
                for (long i = 1; i <= 5; i++) {
                    new Rows(manager, i).store();
                }
                manager.getTransaction().commit();
            }
            calls(factory, Queries.class, Queries::new);
            calls(factory, StickerQueries.class, StickerQueries::new);
            for (Class<?> type : List.of(
                PurchaseRepository.class, VisitRepository.class, CatalogRepository.class,
                MemberRepository.class, RefundRepository.class)) {
                calls(factory, type, manager -> new JpaRepositoryFactory(manager).getRepository(type));
            }
        }
    }

    /** For a database without rows. */
    static EntityManagerFactory factory(String database, String batch) {
        LogManager.getLogManager().reset();
        Configuration configuration = new Configuration();
        for (Class<?> entity : ENTITIES) {
            configuration.addAnnotatedClass(entity);
        }
        configuration
            .setPhysicalNamingStrategy(new CamelCaseToUnderscoresNamingStrategy())
            .setProperty("hibernate.dialect", "org.hibernate.dialect." + database + "Dialect")
            .setProperty("hibernate.connection.url", "jdbc:h2:mem:t;MODE=" + database)
            .setProperty("hibernate.hbm2ddl.auto", "create");
        if (batch != null) {
            configuration.setProperty("hibernate.default_batch_fetch_size", batch);
        }
        configuration.setStatementInspector((StatementInspector) sql -> {
            SENT.add(sql);
            return sql;
        });
        return configuration.buildSessionFactory();
    }

    private static void calls(EntityManagerFactory factory, Class<?> type, Function<EntityManager, Object> make)
        throws Exception {
        Method[] methods = type.getDeclaredMethods();
        Arrays.sort(methods, Comparator.comparing(Method::getName));
        for (Method method : methods) {
            if (!Modifier.isPublic(method.getModifiers()) || method.isSynthetic()) {
                continue;
            }
            method.setAccessible(true);
            var all = new TreeSet<String>();
            // For one row, and for several.
            for (long most : new long[] {0, 1, 2, 3, 4, 5}) {
                for (int choice = 0; choice < 3; choice++) {
                    // A new session has nothing yet.
                    try (var manager = factory.createEntityManager()) {
                        SENT.clear();
                        manager.getTransaction().begin();
                        method.invoke(make.apply(manager), arguments(method, most, choice));
                        manager.getTransaction().rollback();
                        all.addAll(SENT);
                    } catch (InvocationTargetException e) {
                        throw new IllegalStateException(method + " failed", e.getCause());
                    }
                }
            }
            System.out.println("-- " + type.getSimpleName() + "." + method.getName());
            all.forEach(System.out::println);
        }
    }

    private static Object[] arguments(Method method, long most, int choice) {
        var values = new ArrayList<Object>();
        for (Class<?> type : method.getParameterTypes()) {
            if (type == long.class) values.add(most);
            else if (type == boolean.class) values.add(choice > 0);
            else if (type == Pageable.class) values.add(choice > 0 ? PageRequest.of(choice - 1, 1) : Pageable.unpaged());
            else throw new IllegalArgumentException("no values for " + type);
        }
        return values.toArray();
    }

    /**
     * The rows that belong to one number. Others that they need have a higher one. The first
     * ones refer to as little as possible, so that a batch can be of one.
     */
    private record Rows(EntityManager manager, long number) {
        /** Not the same twice, since what is loaded already is not loaded again. */
        private static long last = 100;

        private <T> T row(T entity, long id, Consumer<T> fill) {
            try {
                var field = entity.getClass().getDeclaredField("id");
                field.setAccessible(true);
                field.set(entity, id);
            } catch (ReflectiveOperationException e) {
                return child(entity, id, fill);
            }
            fill.accept(entity);
            manager.persist(entity);
            return entity;
        }

        /** The id is in the class above. */
        private <T> T child(T entity, long id, Consumer<T> fill) {
            try {
                entity.getClass().getSuperclass().getDeclaredField("id").set(entity, id);
            } catch (ReflectiveOperationException e) {
                throw new IllegalStateException(e);
            }
            fill.accept(entity);
            manager.persist(entity);
            return entity;
        }

        private Maker maker() {
            return row(new Maker(), ++last, m -> {});
        }

        private Label label() {
            return row(new Label(), ++last, l -> {});
        }

        private Region region() {
            return row(new Region(), ++last, r -> {});
        }

        private Buyer buyer(long id) {
            var country = row(new Country(), ++last, c -> c.region = region());
            var city = row(new City(), ++last, c -> c.country = country);
            return row(new Buyer(), id, b -> b.city = city);
        }

        private Purchase purchase(long id) {
            return row(new Purchase(), id, p -> {
                p.buyer = buyer(id);
                p.giftFor = number == 1 ? null : buyer(++last);
                p.sentTo = number < 3 ? null : row(new City(), ++last, c -> {});
            });
        }

        private Refund refund(long id) {
            return row(new Refund(), id, r -> {
                r.purchase = purchase(id > 100 ? ++last : id);
                r.region = region();
                r.replacement = r.purchase;
            });
        }

        void store() {
            // Only a gift, so nothing else has a city.
            if (number == 1) row(new Purchase(), 0, p -> p.giftFor = buyer(++last));
            refund(number);
            row(new Audit(), number, a -> a.refunds.add(refund(++last)));
            var complaint = row(new Complaint(), number, c -> c.refund = refund(++last));
            row(new Escalation(), number, e -> e.complaint = row(new Complaint(), ++last, c -> c.refund = refund(++last)));
            baskets();
            members();
            circles();
            special();
            inheritance();
            others();
            otherSides();
        }

        private Product product(long id) {
            return row(new Product(), id, p -> {
                p.maker = maker();
                p.labels.add(label());
                p.colors.add("red");
            });
        }

        private Catalog catalog(long id) {
            var catalog = row(new Catalog(), id, c -> {
                c.maker = maker();
                c.words.add("new");
                c.sections.add(row(new Section(), ++last, s -> {
                    s.printer = number == 1 ? null : maker();
                    s.labels.add(label());
                    s.words.add("old");
                }));
            });
            row(new Page(), ++last, p -> {
                p.catalog = catalog;
                p.printer = number == 1 ? null : maker();
                p.labels.add(label());
            });
            return catalog;
        }

        private Poster poster(long id) {
            return row(new Poster(), id, p -> {
                p.labels.add(label());
                p.notes.add("new");
            });
        }

        private void baskets() {
            product(number);
            row(new Stock(), number, s -> s.product = product(++last));
            var basket = row(new Basket(), number, b -> {});
            row(new BasketItem(), number, i -> {
                // Without a basket, nothing else brings the product along.
                i.basket = number % 2 == 1 && number < 5 ? null : basket;
                i.product = number == 2 ? null : product(++last);
            });
            // Only the basket brings these along.
            for (int extra = 1; extra < number; extra++) {
                row(new BasketItem(), ++last, i -> {
                    i.basket = basket;
                    i.product = product(++last);
                });
            }
            catalog(number);
            row(new Display(), number, d -> {
                d.labels.add(label());
                d.back.add(label());
            });
            poster(number);
            row(new PosterOrder(), number, o -> o.poster = poster(++last));
            row(new CatalogOrder(), number, o -> o.catalog = catalog(++last));
            row(new PenCase(), number, c -> c.pens.add(row(new Pen(), number, p -> {})));
            var topic = row(new Topic(), number, t -> {});
            var second = row(new Topic(), ++last, t -> {});
            row(new Article(), number, a -> {
                a.subject = maker();
                a.topics.add(topic);
                if (number > 1) a.topics.add(second);
            });
            row(new Article(), ++last, a -> {
                a.subject = maker();
                a.topics.add(second);
            });
        }

        private Member member(long id) {
            var member = row(new Member(), id, m -> {});
            row(new Card(), id, c -> c.member = member);
            row(new Locker(), id, l -> l.member = member);
            return member;
        }

        private Visit visit(long id) {
            return row(new Visit(), id, v -> v.member = member(++last));
        }

        private void members() {
            member(number);
            visit(number);
            row(new Receipt(), number, r -> r.visit = visit(++last));
            row(new ReceiptCopy(), number, c -> c.receipt = row(new Receipt(), ++last, r -> r.visit = visit(++last)));
            row(new Badge(), number, b -> {
                b.region = row(new Region(), number, r -> {});
                b.id = null;
            });
            // Regions have the numbers from 1 on, and the badges above have those of the first.
            row(new Pin(), 0, p -> {
                p.badge = manager.find(Badge.class, number);
                p.id = null;
                p.colors.add("red");
            });
            row(new PinUse(), number, u -> u.pin = pin(region()));
            row(new Lanyard(), number, l -> {
                l.pins.add(pin(region()));
                if (number > 1) l.pins.add(pin(region()));
            });
            row(new BadgeScan(), number, s -> s.badge = row(new Badge(), 0, b -> {
                b.region = region();
                b.id = null;
            }));
        }

        /** The id comes from the region of the badge. */
        private Pin pin(Region region) {
            var badge = row(new Badge(), 0, b -> {
                b.region = region;
                b.id = null;
            });
            return row(new Pin(), 0, p -> {
                p.badge = badge;
                p.id = null;
                p.colors.add("red");
            });
        }

        private void circles() {
            Desk desk = null;
            Category category = null;
            Depot depot = null;
            for (int i = number == 1 ? 0 : 5; i >= 0; i--) {
                long id = number + 10 * i;
                Desk next = desk;
                var clerk = row(new Clerk(), id, c -> c.desk = next);
                desk = row(new Desk(), id, d -> d.clerk = clerk);
                Category above = category;
                category = row(new Category(), id, c -> c.parent = above);
                Depot target = depot;
                var from = row(new Depot(), number == 1 ? ++last : id, d -> {});
                row(new Transfer(), id, t -> {
                    t.origin = from;
                    t.target = target;
                });
                depot = from;
            }
            if (number == 1) row(new Depot(), number, d -> {});
            Depot origin = depot;
            row(new Transfer(), ++last, t -> {
                t.origin = origin;
                t.target = row(new Depot(), ++last, d -> {});
            });
            folder(number);
            row(new FolderLink(), number, l -> l.folder = folder(++last));
        }

        private Folder folder(long id) {
            var folder = row(new Folder(), id, f -> {});
            for (int i = 0; i < 2 && i < number; i++) {
                var child = row(new Folder(), ++last, f -> f.parent = folder);
                row(new Folder(), ++last, f -> f.parent = child);
            }
            return folder;
        }

        private void special() {
            row(new Box(), number, b -> b.shelf = shelf());
            var crate = row(new Crate(), number, c -> {});
            row(new Bottle(), number, b -> b.crate = crate);
            var rack = row(new Rack(), number, r -> {});
            row(new Coat(), number, c -> c.rack = rack);
            ticket(number);
            row(new TicketUse(), number, u -> u.ticket = ticket(++last));
            coupon(number);
            row(new CouponUse(), number, u -> u.setCoupon(coupon(++last)));
        }

        private Shelf shelf() {
            return row(new Shelf(), ++last, s -> s.maker = maker());
        }

        private Ticket ticket(long id) {
            return row(new Ticket(), id, t -> {
                t.by = maker();
                t.region = region();
                t.label = label();
                t.shelf = shelf();
            });
        }

        private Coupon coupon(long id) {
            return row(new Coupon(), id, c -> {
                c.setVoucher(row(new Voucher(), ++last, v -> v.maker = maker()));
                c.setFlyer(row(new Flyer(), ++last, f -> {}));
                c.setSticker(row(new Sticker(), ++last, s -> {}));
                c.setStamp(row(new Stamp(), ++last, s -> {}));
            });
        }

        private CashPay cash(long id) {
            return row(new CashPay(), id, p -> p.till = maker());
        }

        private CourierDelivery courier(long id) {
            return row(new CourierDelivery(), id, d -> {
                d.region = region();
                d.vehicle = maker();
            });
        }

        private void inheritance() {
            cash(number);
            row(new CardPay(), ++last, p -> {});
            row(new Bill(), number, b -> b.pay = cash(++last));
            row(new CashBill(), number, b -> b.pay = cash(++last));
            courier(number);
            row(new PickupDelivery(), ++last, d -> d.region = region());
            row(new Shipment(), number, s -> s.delivery = courier(++last));
            row(new CourierShipment(), number, s -> s.delivery = courier(++last));
            row(new Route(), number, r -> {
                r.stops.add(courier(++last));
                r.pays.add(cash(++last));
            });
        }

        private Safe safe(long id) {
            var safe = row(new Safe(), id, s -> {});
            row(new SafeKey(), id, k -> k.safe = safe);
            return safe;
        }

        private Letter letter(long id) {
            return row(new Letter(), id, l -> {});
        }

        private Invoice invoice(long id) {
            var letter = letter(id);
            return row(new Invoice(), id, i -> i.letter = letter);
        }

        private Board board(long id) {
            var board = row(new Board(), id, b -> {});
            row(new Notice(), id, n -> n.board = board);
            return board;
        }

        private <T extends Truck> T truck(T truck, long id) {
            truck.id = id;
            truck.maker = maker();
            if (truck instanceof CoolTruck cool) cool.region = region();
            manager.persist(truck);
            return truck;
        }

        private Neighbor neighbor(long id, Neighbor best) {
            return row(new Neighbor(), id, n -> {
                n.best = best;
                if (best != null) n.friends.add(row(new Neighbor(), ++last, f -> f.best = best));
            });
        }

        private void otherSides() {
            safe(number);
            row(new SafeUse(), number, u -> u.safe = safe(++last));
            invoice(number);
            row(new InvoiceUse(), number, u -> u.invoice = invoice(++last));
            board(number);
            row(new BoardUse(), number, u -> u.board = board(++last));
            var vendor = row(new Vendor(), number, v -> {});
            var info = row(new VendorInfo(), 0, i -> {
                i.vendor = vendor;
                i.id = null;
            });
            row(new VendorPhone(), number, p -> p.info = info);
            truck(number % 2 == 0 ? new CoolTruck() : new Truck(), number);
            row(new VehicleUse(), number, u -> u.vehicle = truck(new CoolTruck(), ++last));
            Neighbor best = null;
            for (int i = number == 1 ? 1 : 6; i > 0; i--) {
                best = neighbor(++last, best);
            }
            neighbor(number, best);
        }

        private Offer offer(long id) {
            return row(new Offer(), id, o -> o.maker = maker());
        }

        private Branch branch(long id) {
            return row(new Branch(), id, b -> {
                b.contact = new Contact();
                b.contact.phone = "1";
                b.contact.via = maker();
            });
        }

        private void others() {
            branch(number);
            row(new Sign(), number, s -> s.branch = branch(++last));
            offer(number);
            var leaflet = row(new Leaflet(), number, l -> {});
            row(new Offer(), ++last, o -> {
                o.leaflet = leaflet;
                o.maker = maker();
            });
            row(new Ad(), number, a -> a.offer = offer(++last));
            row(new AdSpace(), number, s -> s.ad = row(new Ad(), ++last, a -> a.offer = offer(++last)));
            row(new ScanCheck(), number, c -> c.scan = row(new Scan(), number, s -> {
                s.coded = row(new Coded(), ++last, d -> d.code = "a" + number);
                s.later = row(new Coded(), ++last, d -> d.code = "b" + number);
            }));
            var seat = new Seat();
            seat.id = new SeatId();
            seat.id.hall = seat.id.number = number;
            seat.maker = row(new Maker(), number, m -> {});
            manager.persist(seat);
            row(new Booking(), number, b -> b.seat = seat);
            var album = row(new Album(), number, a -> {});
            row(new Photo(), number, p -> {
                p.name = "sea";
                p.album = album;
            });
            row(new Playlist(), number, p -> p.songs.add(label()));
            row(new Fair(), number, f -> f.offers.add(offer(++last)));
        }
    }
}

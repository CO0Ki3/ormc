package shop.saves;

import jakarta.persistence.EntityManager;
import jakarta.persistence.EntityManagerFactory;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.ParameterizedType;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.Comparator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.function.BiConsumer;
import java.util.function.Consumer;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogManager;
import java.util.logging.LogRecord;
import java.util.logging.Logger;
import org.hibernate.Hibernate;
import org.hibernate.boot.model.naming.CamelCaseToUnderscoresNamingStrategy;
import org.hibernate.cfg.Configuration;
import org.springframework.data.jpa.repository.support.JpaRepositoryFactory;

/**
 * Prints what Hibernate sends for the calls that repositories and entity managers have
 * without a query, in order, for each state that the object can be in.
 */
public class Main {
    /** A way to make an object, with or without others in it, and one to change it. */
    record Kind<T>(Class<T> type, Maker<T> make, Consumer<T> change, BiConsumer<T, EntityManager> replace) {
        Kind(Class<T> type, Maker<T> make, Consumer<T> change) {
            this(type, make, change, null);
        }
    }

    interface Maker<T> {
        T make(EntityManager manager, boolean full);
    }

    static final List<String> SENT = new ArrayList<>();
    private static int last = 0;

    private static final List<Class<?>> OTHERS = List.of(
        shop.saves.Maker.class, CartItem.class, CartOption.class, OrderLine.class,
        ShelfItem.class, Plan.class, Guest.class, MonthlyBill.class, BoxPart.class, RackSlot.class, LedgeSlot.class, ChestPart.class, Address.class, ChairPart.class);

    static shop.saves.Maker maker(EntityManager manager) {
        var maker = new shop.saves.Maker();
        manager.persist(maker);
        return maker;
    }

    private static final List<Kind<?>> KINDS = List.of(
        new Kind<>(Mug.class, (m, full) -> {
            var mug = new Mug();
            if (full) mug.maker = maker(m);
            return mug;
        }, m -> m.name = "other"),
        new Kind<>(Cup.class, (m, full) -> new Cup(), c -> c.name = "other"),
        new Kind<>(Jar.class, (m, full) -> new Jar(), j -> j.name = "other"),
        new Kind<>(Pot.class, (m, full) -> new Pot(), p -> p.name = "other"),
        new Kind<>(Pan.class, (m, full) -> new Pan(), p -> p.name = "other"),
        new Kind<>(Lid.class, (m, full) -> new Lid(), l -> l.name = "other"),
        new Kind<>(Tin.class, (m, full) -> new Tin(), t -> t.name = "other"),
        new Kind<>(Fork.class, (m, full) -> {
            var fork = new Fork();
            fork.id = "f" + ++last;
            return fork;
        }, f -> f.name = "other"),
        new Kind<>(Spoon.class, (m, full) -> {
            var spoon = new Spoon();
            spoon.id = "s" + ++last;
            return spoon;
        }, s -> s.name = "other"),
        new Kind<>(Plate.class, (m, full) -> new Plate(), p -> p.name = "other"),
        new Kind<>(Knife.class, (m, full) -> new Knife(), k -> k.name = "other"),
        new Kind<>(Tray.class, (m, full) -> {
            var tray = new Tray();
            tray.id = "t" + ++last;
            return tray;
        }, t -> t.name = "other"),
        new Kind<>(Dish.class, (m, full) -> {
            var dish = new Dish();
            dish.id = new DishId();
            dish.id.shop = 1L;
            dish.id.code = "d" + ++last;
            return dish;
        }, d -> d.name = "other"),
        new Kind<>(Wok.class, (m, full) -> {
            var wok = new Wok();
            if (full) wok.price = 1;
            return wok;
        }, w -> w.name = "other"),
        new Kind<>(Kettle.class, (m, full) -> new Kettle(), k -> k.name = "other"),
        new Kind<>(Drink.class, (m, full) -> full ? new Tea() : new Drink(), d -> d.name = "other"),
        new Kind<>(Tea.class, (m, full) -> new Tea(), t -> t.name = "other"),
        new Kind<>(Lamp.class, (m, full) -> full ? new DeskLamp() : new Lamp(), l -> l.name = "other"),
        new Kind<>(DeskLamp.class, (m, full) -> new DeskLamp(), l -> { l.name = "other"; l.height++; }),
        new Kind<>(Crate.class, (m, full) -> {
            var crate = new Crate();
            if (full) crate.size = new Size();
            return crate;
        }, c -> c.name = "other"),
        new Kind<>(Note.class, (m, full) -> {
            var note = new Note();
            if (full) note.maker = maker(m);
            return note;
        }, n -> n.name = "other"),
        new Kind<>(Toy.class, (m, full) -> new Toy(), t -> t.name = "other"),
        new Kind<>(Doll.class, (m, full) -> new Doll(), d -> d.name = "other"),
        new Kind<>(Price.class, (m, full) -> {
            var price = new Price();
            price.shop = 1L;
            price.code = "p" + ++last;
            return price;
        }, p -> p.name = "other"),
        new Kind<>(Seat.class, (m, full) -> {
            var seat = new Seat();
            seat.plan = new Plan();
            seat.plan.id = "p" + ++last;
            m.persist(seat.plan);
            seat.guest = new Guest();
            seat.guest.id = "g" + last;
            m.persist(seat.guest);
            seat.id = new SeatId();
            if (full) {
                seat.id.planId = seat.plan.id;
                seat.id.guestId = seat.guest.id;
            }
            return seat;
        }, s -> s.name = "other"),
        new Kind<>(Bill.class, (m, full) -> full ? new OnceBill() : new MonthlyBill(), b -> b.name = "other"),
        new Kind<>(OnceBill.class, (m, full) -> new OnceBill(), b -> { b.name = "other"; b.paid++; }),
        new Kind<>(ShopInfo.class, (m, full) -> new ShopInfo(), s -> s.name = "other"),
        new Kind<>(Rule.class, (m, full) -> new Rule(), r -> r.name = "other"),
        new Kind<>(Shirt.class, (m, full) -> {
            var shirt = new Shirt();
            if (full) shirt.colors.addAll(List.of("red", "blue"));
            return shirt;
        }, s -> { s.name = "other"; s.colors.remove("red"); s.colors.add("new"); },
            (s, m) -> s.colors = new java.util.HashSet<>(List.of("green"))),
        new Kind<>(Coat.class, (m, full) -> {
            var coat = new Coat();
            if (full) coat.sizes.addAll(List.of("S", "M"));
            return coat;
        }, c -> { c.name = "other"; c.sizes.remove("S"); c.sizes.add("L"); },
            (c, m) -> c.sizes = new ArrayList<>(List.of("XL"))),
        new Kind<>(Writer.class, (m, full) -> {
            var writer = new Writer();
            if (full) {
                var book = new Book();
                m.persist(book);
                writer.books.add(book);
            }
            return writer;
        }, w -> w.name = "other"),
        new Kind<>(Book.class, (m, full) -> {
            var book = new Book();
            if (full) for (int i = 0; i < 2; i++) {
                var writer = new Writer();
                m.persist(writer);
                book.writers.add(writer);
            }
            return book;
        }, b -> { b.name = "other"; removeOne(b.writers); }, (b, m) -> b.writers.add(writer(m))),
        new Kind<>(Film.class, (m, full) -> {
            var film = new Film();
            if (full) for (int i = 0; i < 2; i++) {
                var writer = new Writer();
                m.persist(writer);
                film.writers.add(writer);
            }
            return film;
        }, f -> { f.name = "other"; removeOne(f.writers); }, (f, m) -> f.writers.add(writer(m))),
        new Kind<>(Cart.class, (m, full) -> {
            var cart = new Cart();
            if (full) for (int i = 0; i < 2; i++) cart.items.add(item(cart));
            return cart;
        }, c -> {
            c.name = "other";
            if (!c.items.isEmpty()) c.items.get(0).amount++;
            if (c.items.size() > 1) c.items.remove(1);
            c.items.add(item(c));
            changeOne(c);
        }),
        new Kind<>(Order.class, (m, full) -> {
            var order = new Order();
            if (full) for (int i = 0; i < 2; i++) order.lines.add(line(order));
            return order;
        }, o -> { o.name = "other"; o.lines.forEach(l -> l.amount++); o.lines.add(line(o)); }),
        new Kind<>(Shelf.class, (m, full) -> {
            var shelf = new Shelf();
            if (full) {
                var item = new ShelfItem();
                m.persist(item);
                shelf.items.add(item);
            }
            return shelf;
        }, s -> s.name = "other"),
        new Kind<>(Box.class, (m, full) -> {
            var box = new Box();
            if (full) for (int i = 0; i < 2; i++) box.parts.add(new BoxPart());
            return box;
        }, b -> {
            b.name = "other";
            removeOne(b.parts);
            b.parts.forEach(p -> p.name = "other");
            b.parts.add(new BoxPart());
        }),
        new Kind<>(Rack.class, (m, full) -> {
            var rack = new Rack();
            if (full) for (int i = 0; i < 2; i++) rack.slots.add(slot());
            return rack;
        }, r -> {
            r.name = "other";
            removeOne(r.slots);
            r.slots.forEach(s -> s.name = "other");
            r.slots.add(slot());
        }),
        new Kind<>(Ledge.class, (m, full) -> {
            var ledge = new Ledge();
            ledge.id = "l" + ++last;
            if (full) for (int i = 0; i < 2; i++) ledge.slots.add(slot(ledge));
            return ledge;
        }, l -> {
            l.name = "other";
            removeOne(l.slots);
            l.slots.forEach(s -> s.name = "other");
            l.slots.add(slot(l));
        }),
        new Kind<>(Chest.class, (m, full) -> {
            var chest = new Chest();
            if (full) for (int i = 0; i < 2; i++) chest.parts.add(new ChestPart());
            return chest;
        }, c -> {
            c.name = "other";
            removeOne(c.parts);
            c.parts.forEach(p -> p.name = "other");
            c.parts.add(new ChestPart());
        }),
        new Kind<>(Person.class, (m, full) -> {
            var person = new Person();
            if (full) {
                person.profile = new Profile();
                person.profile.person = person;
            }
            return person;
        }, p -> {
            p.name = "other";
            if (p.profile != null) p.profile.text = "other";
        }, (p, m) -> {
            p.profile = p.profile == null ? new Profile() : null;
            if (p.profile != null) p.profile.person = p;
        }),
        new Kind<>(Profile.class, (m, full) -> {
            var profile = new Profile();
            if (full) {
                profile.person = new Person();
                m.persist(profile.person);
            }
            return profile;
        }, p -> p.text = "other"),
        new Kind<>(Parcel.class, (m, full) -> {
            var parcel = new Parcel();
            if (full) parcel.address = new Address();
            return parcel;
        }, p -> {
            p.name = "other";
            if (p.address != null) ((Address) Hibernate.unproxy(p.address)).city = "other";
        }, (p, m) -> p.address = new Address()),
        new Kind<>(Letter.class, (m, full) -> {
            var letter = new Letter();
            if (full) letter.address = new Address();
            return letter;
        }, l -> l.name = "other", (l, m) -> l.address = address(m)),
        new Kind<>(Permit.class, (m, full) -> {
            var permit = new Permit();
            permit.owner = new Person();
            m.persist(permit.owner);
            return permit;
        }, p -> p.name = "other"),
        new Kind<>(Chair.class, (m, full) -> {
            var chair = new Chair();
            if (full) {
                chair.maker = maker(m);
                for (int i = 0; i < 2; i++) {
                    var part = new ChairPart();
                    part.chair = chair;
                    chair.parts.add(part);
                }
            }
            return chair;
        }, c -> {
            c.name = "other";
            for (var part : c.parts) part.height++;
        }, (c, m) -> {
            c.maker = maker(m);
            var part = new ChairPart();
            part.chair = c;
            c.parts.add(part);
        }));

    private static Writer writer(EntityManager manager) {
        var writer = new Writer();
        manager.persist(writer);
        return writer;
    }

    private static Address address(EntityManager manager) {
        var address = new Address();
        manager.persist(address);
        return address;
    }

    private static void removeOne(Collection<?> all) {
        if (!all.isEmpty()) all.remove(all.iterator().next());
    }

    private static CartItem item(Cart cart) {
        var item = new CartItem();
        item.cart = cart;
        var option = new CartOption();
        option.item = item;
        item.options.add(option);
        return item;
    }

    private static RackSlot slot() {
        var slot = new RackSlot();
        slot.line = 1L;
        slot.code = "s" + ++last;
        return slot;
    }

    private static LedgeSlot slot(Ledge ledge) {
        var slot = new LedgeSlot();
        slot.code = "s" + ++last;
        slot.ledgeId = ledge.id;
        return slot;
    }

    private static OrderLine line(Order order) {
        var line = new OrderLine();
        line.order = order;
        return line;
    }

    private static void changeOne(Cart cart) {
        for (var item : cart.items) for (var option : item.options) option.text = "other";
    }

    private static final Logger LOG = Logger.getLogger("org.hibernate.SQL");

    public static void main(String[] args) throws Exception {
        // An inspector does not get what is sent for the numbers of a sequence.
        LogManager.getLogManager().reset();
        LOG.setLevel(Level.FINE);
        LOG.addHandler(new Handler() {
            @Override public void publish(LogRecord record) {
                SENT.add(record.getMessage());
            }

            @Override public void flush() {}

            @Override public void close() {}
        });
        for (Kind<?> kind : KINDS) {
            try (var factory = factory(args[0])) {
                calls(factory, kind, args[0]);
            }
        }
        flows(args[0]);
    }

    /** Each with a row that is there, and with one that is not. */
    private static void flows(String database) throws Exception {
        Method[] methods = Flows.class.getDeclaredMethods();
        Arrays.sort(methods, Comparator.comparing(Method::getName));
        for (Method method : methods) {
            if (method.isSynthetic()) continue;
            method.setAccessible(true);
            var blocks = new LinkedHashMap<List<String>, List<String>>();
            for (String state : List.of("there", "gone")) {
                try (var factory = factory(database)) {
                    long id = 0;
                    try (var manager = factory.createEntityManager()) {
                        manager.getTransaction().begin();
                        var cart = new Cart();
                        for (int i = 0; i < 2; i++) cart.items.add(item(cart));
                        manager.persist(cart);
                        manager.persist(new Mug());
                        manager.persist(new DeskLamp());
                        manager.getTransaction().commit();
                        if (state.equals("there")) id = cart.id;
                    }
                    try (var manager = factory.createEntityManager()) {
                        manager.getTransaction().begin();
                        var constructor = Flows.class.getDeclaredConstructors()[0];
                        constructor.setAccessible(true);
                        var arguments = new ArrayList<Object>();
                        for (Class<?> type : constructor.getParameterTypes()) {
                            arguments.add(type == EntityManager.class ? manager
                                : new JpaRepositoryFactory(manager).getRepository(type));
                        }
                        var target = constructor.newInstance(arguments.toArray());
                        SENT.clear();
                        List<String> sent;
                        try {
                            method.invoke(target, id);
                            SENT.add("-- flush");
                            manager.getTransaction().commit();
                            sent = new ArrayList<>(SENT);
                        } catch (InvocationTargetException e) {
                            sent = new ArrayList<>(SENT);
                            sent.add("-- fails with " + e.getCause().getClass().getSimpleName());
                            manager.getTransaction().rollback();
                        } catch (RuntimeException e) {
                            sent = new ArrayList<>(SENT);
                            Throwable cause = e;
                            while (cause.getCause() != null) cause = cause.getCause();
                            sent.add("-- fails with " + cause.getClass().getSimpleName());
                        }
                        blocks.computeIfAbsent(sent, s -> new ArrayList<>()).add(state);
                    }
                }
            }
            blocks.forEach((sent, states) -> {
                System.out.println("-- Flows." + method.getName() + " [" + String.join(", ", states) + "]");
                sent.forEach(System.out::println);
            });
        }
    }

    private static EntityManagerFactory factory(String database) {
        Configuration configuration = new Configuration();
        KINDS.forEach(kind -> configuration.addAnnotatedClass(kind.type));
        OTHERS.forEach(configuration::addAnnotatedClass);
        configuration
            .setPhysicalNamingStrategy(new CamelCaseToUnderscoresNamingStrategy())
            .setProperty("hibernate.dialect", "org.hibernate.dialect." + database + "Dialect")
            .setProperty("hibernate.connection.url", "jdbc:h2:mem:" + ++last + ";MODE=" + database)
            .setProperty("hibernate.hbm2ddl.auto", "create-drop");
        return configuration.buildSessionFactory();
    }

    private static final List<Class<?>> NUMBERED =
        List.of(Cup.class, Jar.class, Pot.class, Pan.class, Order.class);
    private static final List<String> NEW = List.of("new", "new empty");
    private static final List<String> STORED = List.of(
        "same", "same empty", "changed", "changed empty", "loaded", "loaded changed", "gone",
        // Detached before anybody has read what it holds.
        "unread");
    private static final List<String> REPLACED =
        List.of("replaced", "replaced empty", "loaded replaced", "loaded replaced empty");
    private static final List<String> IDS = List.of("there", "there empty", "loaded", "gone");

    private static <T> void calls(EntityManagerFactory factory, Kind<T> kind, String database) throws Exception {
        Class<?> calls = Class.forName(kind.type.getName() + "Calls");
        Class<?> repository = Class.forName(kind.type.getName() + "Repository");
        Method[] methods = calls.getDeclaredMethods();
        Arrays.sort(methods, Comparator.comparing(Method::getName));
        for (Method method : methods) {
            method.setAccessible(true);
            var types = method.getGenericParameterTypes();
            boolean several = types.length > 0 && types[0] instanceof ParameterizedType;
            var type = types.length == 0 ? null
                : several ? ((ParameterizedType) types[0]).getActualTypeArguments()[0] : types[0];
            var states = new ArrayList<String>();
            if (type == kind.type) {
                states.addAll(NEW);
                states.addAll(STORED);
                if (kind.replace != null) states.addAll(REPLACED);
            } else if (type != null) {
                states.addAll(method.getName().endsWith("ByName") ? List.of("there", "there empty", "gone") : IDS);
            } else {
                states.addAll(List.of("there", "there empty", "gone"));
            }
            var blocks = new LinkedHashMap<List<String>, List<String>>();
            for (String state : states) {
                List<String> sent;
                boolean isEntity = type == kind.type;
                if (NUMBERED.contains(kind.type) && NEW.contains(state)) {
                    // The numbers of a sequence start again with each factory.
                    try (var own = factory(database)) {
                        sent = call(own, kind, calls, repository, method, state, isEntity, several);
                    }
                } else {
                    clean(factory, kind.type);
                    sent = call(factory, kind, calls, repository, method, state, isEntity, several);
                }
                if (method.getName().equals("existsById")) sent = sent.stream().map(Main::inOrder).toList();
                blocks.computeIfAbsent(sent, s -> new ArrayList<>()).add(state);
            }
            for (Map.Entry<List<String>, List<String>> block : blocks.entrySet()) {
                System.out.println("-- " + calls.getSimpleName() + "." + method.getName()
                    + " [" + String.join(", ", block.getValue()) + "]");
                block.getKey().forEach(System.out::println);
            }
        }
    }

    /** Spring takes the columns of an {@code @IdClass} from a set, in another order each time. */
    private static String inOrder(String sql) {
        String[] parts = sql.split(" where ", 2);
        if (parts.length == 1) return sql;
        String[] tests = parts[1].split(" and ");
        Arrays.sort(tests);
        return parts[0] + " where " + String.join(" and ", tests);
    }

    private static void clean(EntityManagerFactory factory, Class<?> type) {
        try (var manager = factory.createEntityManager()) {
            manager.getTransaction().begin();
            manager.createNativeQuery("set referential_integrity false").executeUpdate();
            for (Object table : manager.createNativeQuery(
                "select table_name from information_schema.tables where table_schema = 'PUBLIC'"
                    + " or table_schema = 'public'").getResultList()) {
                if (!table.toString().toLowerCase().matches(".*(_seq|_numbers|sequences)"))
                    manager.createNativeQuery("delete from \"" + table + "\"").executeUpdate();
            }
            manager.createNativeQuery("set referential_integrity true").executeUpdate();
            manager.getTransaction().commit();
        }
    }

    /** So that deletes by name find it. */
    private static void name(Object one) throws IllegalAccessException {
        for (Class<?> type = one.getClass(); type != Object.class; type = type.getSuperclass()) {
            for (var field : type.getDeclaredFields()) {
                if (field.getName().equals("name") || field.getName().equals("text")) {
                    field.setAccessible(true);
                    field.set(one, "x");
                }
            }
        }
    }

    private static <T> List<String> call(EntityManagerFactory factory, Kind<T> kind, Class<?> calls,
        Class<?> repository, Method method, String state, boolean isEntity, boolean several) throws Exception {
        boolean full = !state.contains("empty");
        var ids = new ArrayList<Object>();
        var objects = new ArrayList<T>();
        int count = several || method.getParameterCount() == 0 ? 2 : 1;
        var util = factory.getPersistenceUnitUtil();
        if (!NEW.contains(state)) {
            try (var manager = factory.createEntityManager()) {
                manager.getTransaction().begin();
                for (int i = 0; i < count; i++) {
                    T one = kind.make.make(manager, full);
                    name(one);
                    store(manager, one);
                    ids.add(util.getIdentifier(one));
                }
                manager.getTransaction().commit();
            }
            try (var manager = factory.createEntityManager()) {
                for (Object id : ids) {
                    T one = manager.find(kind.type, id);
                    if (!state.equals("unread")) initialize(one);
                    objects.add(one);
                }
            }
        }
        try (var manager = factory.createEntityManager()) {
            manager.getTransaction().begin();
            if (NEW.contains(state)) {
                for (int i = 0; i < count; i++) objects.add(kind.make.make(manager, full));
                manager.flush();
            }
            if (state.contains("loaded")) {
                objects.clear();
                for (Object id : ids) {
                    T one = manager.find(kind.type, id);
                    initialize(one);
                    objects.add(one);
                }
            }
            if (state.contains("changed")) objects.forEach(kind.change);
            if (state.contains("replaced")) {
                // What comes is stored, but not loaded.
                try (var other = factory.createEntityManager()) {
                    other.getTransaction().begin();
                    objects.forEach(one -> kind.replace.accept(one, other));
                    other.getTransaction().commit();
                }
            }
            if (state.equals("gone")) {
                manager.getTransaction().commit();
                clean(factory, kind.type);
                manager.getTransaction().begin();
            }
            var constructor = calls.getDeclaredConstructors()[0];
            constructor.setAccessible(true);
            var target = constructor.newInstance(new JpaRepositoryFactory(manager).getRepository(repository), manager);
            Object[] arguments = method.getParameterCount() == 0 ? new Object[0]
                : new Object[] {method.getName().endsWith("ByName") ? "x" : isEntity ? several ? objects : objects.get(0) : several ? ids : ids.get(0)};
            SENT.clear();
            var sent = new ArrayList<String>();
            try {
                method.invoke(target, arguments);
                SENT.add("-- flush");
                manager.getTransaction().commit();
                sent.addAll(SENT);
            } catch (InvocationTargetException e) {
                sent.addAll(SENT);
                sent.add("-- fails with " + e.getCause().getClass().getSimpleName());
                manager.getTransaction().rollback();
            } catch (RuntimeException e) {
                sent.addAll(SENT);
                Throwable cause = e;
                while (cause.getCause() != null) cause = cause.getCause();
                sent.add("-- fails with " + cause.getClass().getSimpleName());
            }
            return sent;
        }
    }

    /** With the other side of what it holds, which has the keys. */
    private static void store(EntityManager manager, Object one) {
        manager.persist(one);
        if (one instanceof Writer writer) writer.books.forEach(book -> book.writers.add(writer));
        if (one instanceof Shelf shelf) shelf.items.forEach(item -> item.shelf = shelf);
    }

    private static void initialize(Object one) throws IllegalAccessException {
        for (Class<?> type = one.getClass(); type != Object.class; type = type.getSuperclass()) {
            for (var field : type.getDeclaredFields()) {
                field.setAccessible(true);
                Object value = field.get(one);
                Hibernate.initialize(value);
                if (value instanceof Collection<?> all) {
                    for (Object inner : all) if (inner instanceof CartItem item) Hibernate.initialize(item.options);
                }
            }
        }
    }
}

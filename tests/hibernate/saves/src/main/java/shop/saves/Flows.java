package shop.saves;

import jakarta.persistence.EntityManager;
import java.util.List;
import java.util.Optional;
import org.springframework.data.jpa.domain.Specification;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.transaction.annotation.Transactional;

interface LampQueries extends JpaRepository<DeskLamp, Long> {
    @Modifying @Query("update DeskLamp l set l.height = 1") void raise();

    @Modifying @Query("update DeskLamp l set l.name = 'x'") void name();

    @Modifying @Query("delete from DeskLamp l where l.height = 1") void deleteLow();
}

interface UpperLampQueries extends JpaRepository<Lamp, Long> {
    @Modifying @Query("update Lamp l set l.name = 'x'") void name();

    @Modifying @Query("delete from Lamp l where l.name = 'x'") void deleteNamed();
}

/** Spring has this method, and it is no `delete` of an object. */
interface MugSpecs extends JpaRepository<Mug, Long> {
    long delete(Specification<Mug> which);
}

/** What the code says about the object, and what a call does for that. */
@Transactional
class Flows {
    private final EntityManager em;
    private final MugRepository mugs;
    private final CartRepository carts;
    private final OrderRepository orders;
    private final ForkRepository forks;
    private final SpoonRepository spoons;
    private final PersonRepository persons;
    private final ParcelRepository parcels;
    private final BookRepository books;
    private final WriterRepository writers;
    private final LampQueries lamps;
    private final UpperLampQueries upperLamps;
    private final MugSpecs mugSpecs;

    Flows(EntityManager em, MugRepository mugs, CartRepository carts, OrderRepository orders,
        ForkRepository forks, SpoonRepository spoons, PersonRepository persons,
        ParcelRepository parcels, BookRepository books, WriterRepository writers, LampQueries lamps,
        UpperLampQueries upperLamps, MugSpecs mugSpecs) {
        this.em = em;
        this.mugs = mugs;
        this.carts = carts;
        this.orders = orders;
        this.forks = forks;
        this.spoons = spoons;
        this.persons = persons;
        this.parcels = parcels;
        this.books = books;
        this.writers = writers;
        this.lamps = lamps;
        this.upperLamps = upperLamps;
        this.mugSpecs = mugSpecs;
    }

    void newMug(long id) {
        Mug mug = new Mug();
        mug.name = "new";
        mugs.save(mug);
    }

    void newMugAndChange(long id) {
        Mug mug = mugs.save(new Mug());
        mug.name = "other";
        mugs.save(mug);
    }

    void newMugWithId(long id) {
        Mug mug = new Mug();
        mug.id = id;
        mug.name = "other";
        mugs.save(mug);
    }

    void newMugs(long id) {
        mugs.saveAll(List.of(new Mug(), new Mug()));
    }

    void newAndDeleted(long id) {
        Mug mug = new Mug();
        mugs.save(mug);
        mugs.delete(mug);
    }

    void deleteWhich(long id) {
        mugSpecs.delete((mug, query, builder) -> builder.equal(mug.get("name"), "x"));
    }

    void neverStored(long id) {
        mugs.delete(new Mug());
    }

    void emptyCart(long id) {
        carts.save(new Cart());
    }

    void cartWithItem(long id) {
        Cart cart = new Cart();
        CartItem item = new CartItem();
        item.cart = cart;
        cart.items.add(item);
        carts.save(cart);
    }

    void cartWithOption(long id) {
        Cart cart = new Cart();
        CartItem item = new CartItem();
        item.cart = cart;
        CartOption option = new CartOption();
        option.item = item;
        item.options.add(option);
        cart.items.add(item);
        carts.save(cart);
    }

    void itemForCart(long id) {
        Cart cart = carts.findById(id).orElseThrow();
        CartItem item = new CartItem();
        item.cart = cart;
        cart.items.add(item);
        carts.save(cart);
    }

    void clearCart(long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.items.clear();
        carts.save(cart);
    }

    void emptyOrder(long id) {
        orders.save(new Order());
    }

    void forkWithId(long id) {
        Fork fork = new Fork();
        fork.id = "new";
        forks.save(fork);
    }

    void spoonWithId(long id) {
        Spoon spoon = new Spoon();
        spoon.id = "new";
        spoons.save(spoon);
    }

    void personWithoutProfile(long id) {
        persons.save(new Person());
    }

    void parcelForStoredAddress(long id) {
        Address address = new Address();
        em.persist(address);
        Parcel parcel = new Parcel();
        parcel.address = address;
        parcels.save(parcel);
    }

    void parcelForNewAddress(long id) {
        Parcel parcel = new Parcel();
        parcel.address = new Address();
        parcels.save(parcel);
    }

    void bookByStoredWriter(long id) {
        Writer writer = writers.save(new Writer());
        Book book = new Book();
        book.writers.add(writer);
        books.save(book);
    }

    void changeIfThere(long id) {
        Optional<Mug> found = mugs.findById(id);
        if (found.isPresent()) {
            Mug mug = found.get();
            mug.name = "other";
            mugs.save(mug);
        }
    }

    void deleteIfThere(long id) {
        mugs.findById(id).ifPresent(mug -> mugs.delete(mug));
    }

    void deleteEach(long id) {
        mugs.findById(id).ifPresent(mugs::delete);
    }

    void findOrMake(long id) {
        Mug mug = mugs.findById(id).orElseGet(() -> new Mug());
        mug.name = "other";
        mugs.save(mug);
    }

    void persistNew(long id) {
        em.persist(new Mug());
    }

    void mergeNew(long id) {
        em.merge(new Mug());
    }

    void findAndRemove(long id) {
        em.remove(em.find(Cart.class, id));
    }

    void removeReference(long id) {
        mugs.delete(mugs.getReferenceById(id));
    }

    void raiseLamps(long id) {
        lamps.raise();
    }

    void nameLamps(long id) {
        lamps.name();
    }

    void nameUpperLamps(long id) {
        upperLamps.name();
    }

    void deleteNamedUpperLamps(long id) {
        upperLamps.deleteNamed();
    }

    void deleteLowLamps(long id) {
        lamps.deleteLow();
    }
}

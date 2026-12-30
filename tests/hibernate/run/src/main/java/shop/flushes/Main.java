package shop.flushes;

import jakarta.persistence.EntityManager;
import jakarta.persistence.EntityManagerFactory;
import java.lang.StackWalker.StackFrame;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogManager;
import java.util.logging.LogRecord;
import java.util.logging.Logger;
import java.util.stream.Stream;
import javax.sql.DataSource;
import org.springframework.context.annotation.AnnotationConfigApplicationContext;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.ComponentScan;
import org.springframework.context.annotation.Configuration;
import org.springframework.data.jpa.repository.config.EnableJpaRepositories;
import org.springframework.jdbc.datasource.DriverManagerDataSource;
import org.springframework.orm.jpa.EntityManagerFactoryUtils;
import org.springframework.orm.jpa.EntityManagerHolder;
import org.springframework.orm.jpa.JpaTransactionManager;
import org.springframework.orm.jpa.LocalContainerEntityManagerFactoryBean;
import org.springframework.orm.jpa.vendor.HibernateJpaVendorAdapter;
import org.springframework.transaction.PlatformTransactionManager;
import org.springframework.transaction.annotation.EnableTransactionManagement;
import org.springframework.transaction.support.TransactionSynchronizationManager;
import org.springframework.transaction.support.TransactionTemplate;

/** Prints in which order services send their statements, and which line of the code sends each. */
public class Main {
    private static final List<String> SENT = new ArrayList<>();
    private static final Logger LOG = Logger.getLogger("org.hibernate.SQL");
    private static String database;
    private static int count = 0;

    @Configuration
    @EnableTransactionManagement(proxyTargetClass = true)
    @EnableJpaRepositories(basePackages = "shop.flushes", considerNestedRepositories = true)
    @ComponentScan("shop.flushes")
    static class Setup {
        @Bean DataSource dataSource() {
            return new DriverManagerDataSource("jdbc:h2:mem:u" + ++count + ";MODE=" + database + ";DB_CLOSE_DELAY=-1");
        }

        @Bean LocalContainerEntityManagerFactoryBean entityManagerFactory(DataSource source) {
            var factory = new LocalContainerEntityManagerFactoryBean();
            factory.setDataSource(source);
            factory.setPackagesToScan("shop.flushes");
            factory.setJpaVendorAdapter(new HibernateJpaVendorAdapter());
            factory.setJpaPropertyMap(Map.of(
                "hibernate.dialect", "org.hibernate.dialect." + database + "Dialect",
                "hibernate.hbm2ddl.auto", "create",
                "hibernate.physical_naming_strategy",
                "org.hibernate.boot.model.naming.CamelCaseToUnderscoresNamingStrategy"));
            return factory;
        }

        @Bean PlatformTransactionManager transactionManager(EntityManagerFactory factory) {
            return new JpaTransactionManager(factory);
        }

        @Bean TransactionTemplate template(PlatformTransactionManager manager) {
            return new TransactionTemplate(manager);
        }
    }

    private static void rows(EntityManager manager) {
        for (String name : List.of("one", "two")) {
            var product = new Product(name);
            product.getTags().add("t");
            product.getTags().add("u");
            manager.persist(product);
            var cart = new Cart(name);
            cart.setStatus("open");
            cart.add(1);
            cart.add(2);
            cart.getItems().forEach(item -> item.setProduct(product));
            manager.persist(cart);
            var bill = new Bill(name);
            bill.add("p");
            bill.add("q");
            manager.persist(bill);
            var parcel = new Parcel(name);
            parcel.getStamps().add(new Stamp(1));
            parcel.setReceipt(new Receipt("r"));
            manager.persist(parcel);
            var shelf = new Shelf(name.equals("one") ? "a" : "b");
            if (name.equals("two")) shelf.getProducts().add(product);
            manager.persist(shelf);
            var crate = new Crate(name);
            crate.add(1);
            manager.persist(crate);
            manager.persist(new Label(name));
            manager.persist(new Lamp());
            var route = new Route(name);
            route.getStops().add("a");
            if (name.equals("two")) route.getStops().add("b");
            manager.persist(route);
        }
        More.rows(manager);
        var closed = new Cart("three");
        closed.setStatus("closed");
        manager.persist(closed);
    }

    /** The line that sends a statement, or the method whose end does. */
    private static String place(Stream<StackFrame> frames) {
        // Repositories and entities have proxies in this package as well.
        var ours = frames.filter(f -> f.getClassName().startsWith("shop.flushes."))
            .filter(f -> !f.getClassName().startsWith("shop.flushes.Main"))
            .filter(f -> f.getFileName() != null && f.getLineNumber() > 0 || f.getClassName().contains("$$SpringCGLIB"))
            .findFirst().orElseThrow();
        var name = ours.getClassName().substring("shop.flushes.".length());
        // Only the proxy is around the method by then.
        if (name.contains("$$")) return "end of " + name.split("\\$\\$")[0] + "." + ours.getMethodName() + ":";
        return ours.getFileName() + ":" + ours.getLineNumber();
    }

    interface Call<T> {
        void run(T service) throws Exception;
    }

    private static <T> void flow(Class<T> type, String name, String state, Call<T> call) {
        try (var context = new AnnotationConfigApplicationContext(Setup.class)) {
            var factory = context.getBean(EntityManagerFactory.class);
            new TransactionTemplate(context.getBean(PlatformTransactionManager.class)).executeWithoutResult(
                s -> rows(EntityManagerFactoryUtils.getTransactionalEntityManager(factory)));
            var service = context.getBean(type);
            // As for a request to a web application, unless it is told not to.
            if (state.equals("web")) {
                TransactionSynchronizationManager.bindResource(factory, new EntityManagerHolder(factory.createEntityManager()));
            }
            SENT.clear();
            String fails = null;
            try {
                call.run(service);
            } catch (Exception e) {
                Throwable cause = e;
                while (cause.getCause() != null) cause = cause.getCause();
                fails = "-- fails with " + cause.getClass().getSimpleName();
            }
            if (state.equals("web")) TransactionSynchronizationManager.unbindResource(factory);
            System.out.println("-- " + type.getSimpleName() + "." + name + " [" + state + "]");
            SENT.forEach(System.out::println);
            if (fails != null) System.out.println(fails);
        }
    }

    private static void change(String name, String state, Call<Changes> call) {
        flow(Changes.class, name, state, call);
    }

    private static void bound(String name, String state, Call<Bounds> call) {
        flow(Bounds.class, name, state, call);
    }

    private static void read(String name, String state, Call<Reads> call) {
        flow(Reads.class, name, state, call);
    }

    private static void lazy(String name, String state, Call<Lazies> call) {
        flow(Lazies.class, name, state, call);
    }

    /** With the session of a request, and without one. */
    private static void page(String name, Call<Pages> call) {
        flow(Pages.class, name, "web", call);
        flow(Pages.class, name, "", call);
    }

    private static void merge(String name, Call<Merges> call) {
        flow(Merges.class, name, "", call);
    }

    private static void alone(String name, String state, Call<Alone> call) {
        flow(Alone.class, name, state, call);
    }

    private static void kind(String name, String state, Call<Kinds> call) {
        flow(Kinds.class, name, state, call);
    }

    private static Cart given(Long id) {
        try {
            var cart = new Cart("given");
            var field = Cart.class.getDeclaredField("id");
            field.setAccessible(true);
            field.set(cart, id);
            return cart;
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException(e);
        }
    }

    public static void main(String[] args) {
        database = args[0];
        LogManager.getLogManager().reset();
        LOG.setLevel(Level.FINE);
        LOG.addHandler(new Handler() {
            @Override public void publish(LogRecord record) {
                SENT.add(StackWalker.getInstance().walk(Main::place) + " " + record.getMessage());
            }

            @Override public void flush() {}

            @Override public void close() {}
        });
        change("rename", "another", s -> s.rename(1L, "x"));
        change("rename", "the same", s -> s.rename(1L, "one"));
        change("renameIfSet", "set", s -> s.renameIfSet(1L, "x"));
        change("renameIfSet", "null", s -> s.renameIfSet(1L, null));
        change("renameUnlessClosed", "open", s -> s.renameUnlessClosed(1L, "x"));
        change("renameUnlessClosed", "closed", s -> s.renameUnlessClosed(3L, "x"));
        change("renameOpen", "open", s -> s.renameOpen(1L, "x"));
        change("renameOpen", "closed", s -> s.renameOpen(3L, "x"));
        change("renameByHelper", "", s -> s.renameByHelper(1L, "x"));
        change("renameReference", "", s -> s.renameReference(1L, "x"));
        change("takeOne", "", s -> s.takeOne(1L));
        change("renameNew", "", s -> s.renameNew());
        change("renameNewCart", "", s -> s.renameNewCart());
        change("renameBeforeSave", "", s -> s.renameBeforeSave());
        change("persistAndRename", "", s -> s.persistAndRename());
        change("getOrCreate", "there", s -> s.getOrCreate("one"));
        change("getOrCreate", "none", s -> s.getOrCreate("x"));
        change("createIfNone", "there", s -> s.createIfNone("one"));
        change("createIfNone", "none", s -> s.createIfNone("x"));
        change("saveGivenThenChange", "new", s -> s.saveGivenThenChange(given(null)));
        change("saveGivenThenChange", "stored", s -> s.saveGivenThenChange(given(1L)));
        change("changeWhatSaveGives", "new", s -> s.changeWhatSaveGives(given(null)));
        change("changeWhatSaveGives", "stored", s -> s.changeWhatSaveGives(given(1L)));
        change("addLineThenSaveOther", "", s -> s.addLineThenSaveOther(1L));
        change("clearLinesThenDeleteOther", "", s -> s.clearLinesThenDeleteOther(1L, 2L));
        change("changeItemThenCart", "", s -> s.changeItemThenCart(1L));
        change("changeTwo", "", s -> s.changeTwo(1L, 1L));
        change("everything", "", s -> s.everything(1L, 2L));
        change("deleteThenSave", "", s -> s.deleteThenSave(1L));
        change("changeThenDelete", "", s -> s.changeThenDelete(1L));
        change("saveThenDelete", "", s -> s.saveThenDelete());
        change("saveTwo", "", s -> s.saveTwo());
        change("changeAndSaveOther", "", s -> s.changeAndSaveOther(1L));
        change("changeAndSave", "", s -> s.changeAndSave(1L));
        change("addItem", "", s -> s.addItem(1L));
        change("addLine", "", s -> s.addLine(1L));
        change("clearItems", "", s -> s.clearItems(1L));
        change("replaceLines", "", s -> s.replaceLines(1L));
        change("removeSome", "", s -> s.removeSome(1L));
        change("changeFirstItem", "", s -> s.changeFirstItem(1L));
        change("changeEachItem", "", s -> s.changeEachItem(1L));
        change("takeFromStock", "", s -> s.takeFromStock(1L));
        change("takeFromStockInLambda", "", s -> s.takeFromStockInLambda(1L));
        change("changeProductOfItem", "", s -> s.changeProductOfItem(1L));
        change("setProduct", "", s -> s.setProduct(1L, 2L));
        change("addTag", "", s -> s.addTag(1L));
        change("clearTags", "", s -> s.clearTags(1L));
        change("setTags", "", s -> s.setTags(1L, new ArrayList<>(List.of("x"))));
        change("addProduct", "", s -> s.addProduct("a", 1L));
        change("clearShelf", "", s -> s.clearShelf("b"));
        change("replaceProducts", "", s -> s.replaceProducts("b", 1L));
        change("removeProduct", "", s -> s.removeProduct("b", 2L));
        change("replaceTags", "", s -> s.replaceTags(1L));
        change("setNewProduct", "", s -> s.setNewProduct(1L));
        change("addLoad", "", s -> s.addLoad(1L));
        change("clearLoads", "", s -> s.clearLoads(1L));
        change("changeLoad", "", s -> s.changeLoad(1L));
        change("addLoadAndLabel", "", s -> s.addLoadAndLabel(1L));
        change("addStamp", "", s -> s.addStamp(1L));
        change("clearStamps", "", s -> s.clearStamps(1L));
        change("replaceReceipt", "", s -> s.replaceReceipt(1L));
        change("changeReceipt", "", s -> s.changeReceipt(1L));
        change("thenQueryIt", "", s -> s.thenQueryIt(1L));
        change("thenQueryAnother", "", s -> s.thenQueryAnother(1L));
        change("thenQueryThroughIt", "", s -> s.thenQueryThroughIt(1L));
        change("thenFindAnother", "", s -> s.thenFindAnother(1L, 2L));
        change("thenCount", "", s -> s.thenCount(1L));
        change("thenAskIfThere", "", s -> s.thenAskIfThere(1L, 2L));
        change("thenFindAll", "", s -> s.thenFindAll(1L));
        change("thenSql", "", s -> s.thenSql(1L));
        change("thenSqlAboutAnother", "", s -> s.thenSqlAboutAnother(1L));
        change("thenJpql", "", s -> s.thenJpql(1L));
        change("thenCriteria", "", s -> s.thenCriteria(1L));
        change("thenUpdateAll", "", s -> s.thenUpdateAll(1L));
        change("thenUpdateAllAfterFlush", "", s -> s.thenUpdateAllAfterFlush(1L));
        change("thenUpdateOthers", "", s -> s.thenUpdateOthers(1L));
        change("thenUpdateOthersAndClear", "", s -> s.thenUpdateOthersAndClear(1L));
        change("thenUpdateAllInSql", "", s -> s.thenUpdateAllInSql(1L));
        change("thenDeleteAllInBatch", "", s -> s.thenDeleteAllInBatch(1L));
        change("thenDeleteByStatus", "", s -> s.thenDeleteByStatus(1L));
        change("addItemThenQueryAnother", "", s -> s.addItemThenQueryAnother(1L));
        change("addLineThenQueryAnother", "", s -> s.addLineThenQueryAnother(1L));
        change("addLineThenQueryIt", "", s -> s.addLineThenQueryIt(1L));
        change("saveThenQueryIt", "", s -> s.saveThenQueryIt());
        change("saveThenQueryAnother", "", s -> s.saveThenQueryAnother());
        change("deleteThenQueryIt", "", s -> s.deleteThenQueryIt(1L));
        change("deleteThenQueryAnother", "", s -> s.deleteThenQueryAnother(1L));
        change("queryAnotherWithTwoWaiting", "", s -> s.queryAnotherWithTwoWaiting(1L));
        change("queryIfSet", "set", s -> s.queryIfSet(1L, "x"));
        change("queryIfSet", "null", s -> s.queryIfSet(1L, null));
        change("thenFlush", "", s -> s.thenFlush(1L));
        change("thenFlushManager", "", s -> s.thenFlushManager(1L));
        change("thenSaveAndFlush", "", s -> s.thenSaveAndFlush(1L));
        change("thenClear", "", s -> s.thenClear(1L));
        change("thenFlushAndClear", "", s -> s.thenFlushAndClear(1L));
        change("thenDetach", "", s -> s.thenDetach(1L));
        change("thenRefresh", "", s -> s.thenRefresh(1L));
        change("queryAtCommitOnly", "", s -> s.queryAtCommitOnly(1L));
        change("changeEach", "", s -> s.changeEach("open"));
        change("changeEachById", "", s -> s.changeEachById(List.of(1L, 2L)));
        change("queryThenChangeEach", "", s -> s.queryThenChangeEach("open"));
        change("changeThenQueryEach", "", s -> s.changeThenQueryEach("open"));
        change("saveEach", "", s -> s.saveEach(List.of("x", "y")));
        change("saveEachIfNone", "none", s -> s.saveEachIfNone(List.of("x", "y")));
        change("saveEachIfNone", "some", s -> s.saveEachIfNone(List.of("one", "y", "two")));
        change("saveAndFlushEach", "", s -> s.saveAndFlushEach(List.of("a", "b")));
        change("changeCollected", "", s -> s.changeCollected(List.of(1L, 2L)));
        change("saveCollected", "", s -> s.saveCollected(List.of(1L, 2L)));
        change("changeInTwoLoops", "", s -> s.changeInTwoLoops("open"));
        change("changeMapped", "", s -> s.changeMapped("open"));
        change("readReference", "", s -> s.readReference(1L));
        change("changeWhatCameAlong", "", s -> s.changeWhatCameAlong());
        change("saveWhatCameAlong", "", s -> s.saveWhatCameAlong(1L));
        change("changeBeforeLoop", "one", s -> s.changeBeforeLoop(1L, List.of("x")));
        change("changeBeforeLoop", "two", s -> s.changeBeforeLoop(1L, List.of("x", "y")));
        change("changeThroughDefault", "", s -> s.changeThroughDefault(1L));
        change("changeNoted", "", s -> s.changeNoted());
        change("createThroughDefault", "", s -> s.createThroughDefault());
        change("changeInDefault", "", s -> s.changeInDefault(1L));
        change("changeWhatJpqlFinds", "", s -> s.changeWhatJpqlFinds());
        change("changeAllThatJpqlFinds", "", s -> s.changeAllThatJpqlFinds());
        change("changeWhatSqlFinds", "", s -> s.changeWhatSqlFinds());
        change("changeWhatCriteriaFind", "", s -> s.changeWhatCriteriaFind());
        change("changeAndGive", "", s -> s.changeAndGive(1L));
        change("changeInsideOfAnother", "", s -> s.changeInsideOfAnother());
        change("throwOnlyIfEmpty", "one", s -> s.throwOnlyIfEmpty(1L, List.of("a")));
        change("throwOnlyIfEmpty", "none", s -> s.throwOnlyIfEmpty(1L, List.of()));
        change("changeInArgument", "", s -> s.changeInArgument(1L));

        kind("changeText", "", s -> s.changeText(1L));
        kind("changeTextAndColor", "", s -> s.changeTextAndColor(1L));
        kind("changeHeight", "", s -> s.changeHeight(1L));
        kind("changeName", "", s -> s.changeName(1L));
        kind("changeHeightThenQueryAbove", "", s -> s.changeHeightThenQueryAbove(1L));
        kind("changeNameThenQueryBelow", "", s -> s.changeNameThenQueryBelow(1L));
        kind("addStop", "", s -> s.addStop(1L));
        kind("removeStop", "the only one", s -> s.removeStop(1L, "a"));
        kind("removeStop", "one of two", s -> s.removeStop(2L, "a"));
        kind("clearStops", "", s -> s.clearStops(2L));
        kind("setStops", "", s -> s.setStops(1L, new HashSet<>(List.of("x", "y"))));
        kind("addStopThenQueryRoutes", "", s -> s.addStopThenQueryRoutes(1L));
        kind("addStopThenQueryStops", "", s -> s.addStopThenQueryStops(1L));
        kind("addProductThenQueryShelves", "", s -> s.addProductThenQueryShelves("a", 1L));
        kind("addProductThenQueryProducts", "", s -> s.addProductThenQueryProducts("a", 1L));
        kind("removeProductThenQueryProducts", "", s -> s.removeProductThenQueryProducts("b"));

        bound("changeOutside", "", s -> s.changeOutside(1L));
        bound("changeOutsideAndSaveOther", "", s -> s.changeOutsideAndSaveOther(1L));
        bound("changeOutsideAndSaveOther", "web", s -> s.changeOutsideAndSaveOther(1L));
        bound("changeOutsideAndSave", "", s -> s.changeOutsideAndSave(1L));
        bound("changeWhatAnotherLoads", "", s -> s.changeWhatAnotherLoads(1L));
        bound("callsOne", "", s -> s.callsOne(1L));
        bound("callsWithout", "", s -> s.callsWithout(1L));
        bound("callsPackage", "", s -> s.callsPackage(1L));
        bound("callsIfAny", "", s -> s.callsIfAny(1L));
        bound("callsItself", "", s -> s.callsItself(1L));
        bound("inTemplate", "", s -> s.inTemplate(1L));
        bound("inTemplateWithResult", "", s -> s.inTemplateWithResult(1L));
        bound("joins", "", s -> s.joins(1L));
        bound("joinsWith", "", s -> s.joinsWith(1L));
        bound("joinsWithout", "", s -> s.joinsWithout(1L));
        bound("joinsIfAny", "", s -> s.joinsIfAny(1L));
        bound("joinsInside", "", s -> s.joinsInside(1L));
        bound("joinsNever", "", s -> s.joinsNever(1L));
        bound("joinsNested", "", s -> s.joinsNested(1L));
        bound("apart", "", s -> s.apart(1L, 2L));
        bound("apartWith", "", s -> s.apartWith(1L));
        bound("savedApart", "", s -> s.savedApart(1L));
        bound("apartOfItself", "", s -> s.apartOfItself(1L, 2L));
        bound("outside", "", s -> s.outside(1L, 2L));
        bound("joinsReading", "", s -> s.joinsReading(1L));
        bound("joinsSaveReading", "", s -> s.joinsSaveReading());
        bound("readingApart", "", s -> s.readingApart(1L, 2L));
        bound("inTemplateInside", "", s -> s.inTemplateInside(1L));
        bound("savesApart", "", s -> s.savesApart(1L));
        bound("failsAfterApart", "", s -> s.failsAfterApart(1L, 2L));
        bound("fails", "", s -> s.fails(1L));
        bound("failsChecked", "", s -> s.failsChecked(1L));
        bound("failsCheckedAndGoesBack", "", s -> s.failsCheckedAndGoesBack(1L));
        bound("failsAndStays", "", s -> s.failsAndStays(1L));
        bound("failsAfterFlush", "", s -> s.failsAfterFlush(1L));
        bound("catchesInner", "", s -> s.catchesInner(1L));
        bound("catchesInnerWithout", "", s -> s.catchesInnerWithout(1L));
        bound("catchesApart", "", s -> s.catchesApart(1L, 2L));
        bound("catchesRepository", "", s -> s.catchesRepository(1L));
        bound("catchesOwn", "", s -> s.catchesOwn(1L));
        bound("marksItself", "", s -> s.marksItself(1L));
        bound("changeInDefaultOutside", "", s -> s.changeInDefaultOutside(1L));
        bound("createThroughDefaultOutside", "", s -> s.createThroughDefaultOutside());

        read("change", "", s -> s.change(1L));
        read("changeAndSave", "", s -> s.changeAndSave(1L));
        read("changeAndFlush", "", s -> s.changeAndFlush(1L));
        read("changeAndSaveAndFlush", "", s -> s.changeAndSaveAndFlush(1L));
        read("saveNew", "", s -> s.saveNew());
        read("saveNewWithItem", "", s -> s.saveNewWithItem());
        read("saveNewWithNumber", "", s -> s.saveNewWithNumber());
        read("saveNewAndFlush", "", s -> s.saveNewAndFlush());
        read("changeNewAndFlush", "", s -> s.changeNewAndFlush());
        read("saveNewAndQuery", "", s -> s.saveNewAndQuery());
        read("saveGiven", "new", s -> s.saveGiven(given(null)));
        read("saveGiven", "stored", s -> s.saveGiven(given(1L)));
        read("saveGivenAndFlush", "new", s -> s.saveGivenAndFlush(given(null)));
        read("saveGivenAndFlush", "stored", s -> s.saveGivenAndFlush(given(1L)));
        read("delete", "", s -> s.delete(1L));
        read("deleteAndFlush", "", s -> s.deleteAndFlush(1L));
        read("deleteAllInBatch", "", s -> s.deleteAllInBatch());
        read("updateAll", "", s -> s.updateAll());
        read("deleteByStatus", "", s -> s.deleteByStatus());
        read("addItem", "", s -> s.addItem(1L));
        read("addItemAndFlush", "", s -> s.addItemAndFlush(1L));
        read("addItemAndSave", "", s -> s.addItemAndSave(1L));
        read("callsWriter", "", s -> s.callsWriter(1L));
        read("callsSave", "", s -> s.callsSave());
        read("callsWriterApart", "", s -> s.callsWriterApart(1L));
        read("callsSaveApart", "", s -> s.callsSaveApart());
        read("callsItself", "", s -> s.callsItself(1L));
        read("saveIfAny", "", s -> s.saveIfAny());
        read("changeIfAny", "", s -> s.changeIfAny(1L));

        lazy("one", "", s -> s.one(1L));
        lazy("onlyItsId", "", s -> s.onlyItsId(1L));
        lazy("onlyIfThere", "", s -> s.onlyIfThere(1L));
        lazy("twice", "", s -> s.twice(1L));
        lazy("knownBefore", "the same", s -> s.knownBefore(1L, 1L));
        lazy("knownBefore", "another", s -> s.knownBefore(1L, 2L));
        lazy("ifWanted", "wanted", s -> s.ifWanted(1L, true));
        lazy("ifWanted", "not", s -> s.ifWanted(1L, false));
        lazy("oneOfOne", "", s -> s.oneOfOne(1L));
        lazy("upAndUp", "", s -> s.upAndUp(1L));
        lazy("byHelper", "", s -> s.byHelper(1L));
        lazy("size", "", s -> s.size(1L));
        lazy("isEmpty", "", s -> s.isEmpty(1L));
        lazy("onlyGiven", "", s -> s.onlyGiven(1L));
        lazy("loop", "", s -> s.loop(1L));
        lazy("loopTwice", "", s -> s.loopTwice(1L));
        lazy("stream", "", s -> s.stream(1L));
        lazy("streamOfNames", "", s -> s.streamOfNames(1L));
        lazy("tags", "", s -> s.tags(1L));
        lazy("products", "some", s -> s.products("b"));
        lazy("products", "none", s -> s.products("a"));
        lazy("stamps", "", s -> s.stamps(1L));
        lazy("itemsOfAll", "", s -> s.itemsOfAll());
        lazy("itemsOfOpen", "", s -> s.itemsOfOpen("open"));
        lazy("ownersOfAll", "", s -> s.ownersOfAll());
        lazy("ownersInStream", "", s -> s.ownersInStream());
        lazy("ownersByReference", "", s -> s.ownersByReference());
        lazy("idsOfAll", "", s -> s.idsOfAll());
        lazy("namesOfAll", "", s -> s.namesOfAll());
        lazy("views", "", s -> s.views());
        lazy("viewsByConstructor", "", s -> s.viewsByConstructor());
        lazy("fetched", "", s -> s.fetched());
        lazy("fetchedOneLevel", "", s -> s.fetchedOneLevel());
        lazy("fetchedByGraph", "", s -> s.fetchedByGraph());
        lazy("notInTheGraph", "", s -> s.notInTheGraph());
        lazy("joinedOnly", "", s -> s.joinedOnly());
        lazy("fetchedOne", "", s -> s.fetchedOne(1L));
        lazy("loadedWithTheList", "", s -> s.loadedWithTheList(1L));
        lazy("fetchedList", "", s -> s.fetchedList());
        lazy("joinedList", "", s -> s.joinedList());
        lazy("fetchedBelow", "", s -> s.fetchedBelow());
        lazy("fetchedIfWanted", "wanted", s -> s.fetchedIfWanted(true));
        lazy("fetchedIfWanted", "not", s -> s.fetchedIfWanted(false));

        page("one", s -> s.one(1L));
        page("onlyItsId", s -> s.onlyItsId(1L));
        page("size", s -> s.size(1L));
        page("ownersOfAll", s -> s.ownersOfAll());
        page("foundByAnother", s -> s.foundByAnother(1L));
        page("viewsOfAnother", s -> s.viewsOfAnother());
        page("loadedByAnother", s -> s.loadedByAnother(1L));
        page("nameAndSize", s -> s.nameAndSize(1L));

        merge("basketEmpty", s -> s.basketEmpty());
        merge("basketNull", s -> s.basketNull());
        merge("basketFilled", s -> s.basketFilled());
        merge("rackEmpty", s -> s.rackEmpty());
        merge("rackNull", s -> s.rackNull());
        merge("standEmpty", s -> s.standEmpty());
        merge("standNull", s -> s.standNull());
        merge("hatEmpty", s -> s.hatEmpty());
        merge("hatNull", s -> s.hatNull());
        merge("hatFilled", s -> s.hatFilled());
        merge("clubEmpty", s -> s.clubEmpty());
        merge("clubNull", s -> s.clubNull());
        merge("tillEmpty", s -> s.tillEmpty());
        merge("tillNull", s -> s.tillNull());
        merge("vaultEmpty", s -> s.vaultEmpty());
        merge("vaultNull", s -> s.vaultNull());
        merge("findReview", s -> s.findReview());
        merge("saveReview", s -> s.saveReview());
        merge("findSoap", s -> s.findSoap());
        merge("saveSoap", s -> s.saveSoap());
        merge("changeBothEnds", s -> s.changeBothEnds());
        alone("saveAll", "", s -> s.saveAll());
        alone("saveAllNumbered", "", s -> s.saveAllNumbered());
        alone("saveAllGiven", "new", s -> s.saveAllGiven(List.of(given(null), given(null))));
        alone("saveAllGiven", "stored", s -> s.saveAllGiven(List.of(given(1L), given(2L))));
        alone("saveAllGiven", "both", s -> s.saveAllGiven(List.of(given(1L), given(null), given(2L), given(null))));
        alone("saveAllGivenAndFlush", "both", s -> s.saveAllGivenAndFlush(List.of(given(1L), given(null), given(2L))));
        alone("deleteAllGiven", "stored", s -> s.deleteAllGiven(List.of(given(1L), given(2L))));
        alone("deleteAllCarts", "", s -> s.deleteAllCarts());
        alone("deleteAllById", "", s -> s.deleteAllById());
        alone("saveBasket", "", s -> s.saveBasket());
    }
}

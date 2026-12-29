package shop.flows;

import jakarta.persistence.EntityManager;
import jakarta.persistence.EntityManagerFactory;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogManager;
import java.util.logging.LogRecord;
import java.util.logging.Logger;
import javax.sql.DataSource;
import org.springframework.context.annotation.AnnotationConfigApplicationContext;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.ComponentScan;
import org.springframework.context.annotation.Configuration;
import org.springframework.data.jpa.repository.config.EnableJpaAuditing;
import org.springframework.data.jpa.repository.config.EnableJpaRepositories;
import org.springframework.jdbc.datasource.DriverManagerDataSource;
import org.springframework.orm.jpa.EntityManagerFactoryUtils;
import org.springframework.orm.jpa.JpaTransactionManager;
import org.springframework.orm.jpa.LocalContainerEntityManagerFactoryBean;
import org.springframework.orm.jpa.vendor.HibernateJpaVendorAdapter;
import org.springframework.transaction.PlatformTransactionManager;
import org.springframework.transaction.annotation.EnableTransactionManagement;
import org.springframework.transaction.support.TransactionTemplate;

/** Prints what a service sends whose methods have the transactions of Spring. */
public class Main {
    private static final List<String> SENT = new ArrayList<>();
    private static final Logger LOG = Logger.getLogger("org.hibernate.SQL");
    private static String database;
    private static int count = 0;

    @Configuration
    @EnableTransactionManagement(proxyTargetClass = true)
    @EnableJpaAuditing
    @EnableJpaRepositories(basePackages = "shop.flows", considerNestedRepositories = true)
    @ComponentScan("shop.flows")
    static class Setup {
        @Bean DataSource dataSource() {
            return new DriverManagerDataSource("jdbc:h2:mem:f" + ++count + ";MODE=" + database + ";DB_CLOSE_DELAY=-1");
        }

        @Bean LocalContainerEntityManagerFactoryBean entityManagerFactory(DataSource source) {
            var factory = new LocalContainerEntityManagerFactoryBean();
            factory.setDataSource(source);
            factory.setPackagesToScan("shop.flows");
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

    interface Call {
        void run(FlowService service, long id) throws Exception;
    }

    private static void rows(EntityManager manager) {
        var customer = new Customer("old");
        customer.setEmail("e@x");
        manager.persist(customer);
        var purchase = new Purchase(customer);
        purchase.addLine("a", 1);
        purchase.addLine("b", 1);
        manager.persist(purchase);
        var post = new Post("t");
        manager.persist(post);
        manager.persist(new Reply(post, "1"));
        manager.persist(new Reply(post, "2"));
        manager.persist(new Course("k"));
        manager.persist(new Coupon("OLD", 1));
        var trip = new Trip("t");
        trip.setPlaces(new HashSet<>(List.of("x")));
        manager.persist(trip);
        manager.persist(new Ticket("none"));
        var ticket = new Ticket("placed");
        ticket.getPlace().setRow("z");
        manager.persist(ticket);
    }

    private static void flow(String name, String state, Call call) {
        try (var context = new AnnotationConfigApplicationContext(Setup.class)) {
            var factory = context.getBean(EntityManagerFactory.class);
            new TransactionTemplate(context.getBean(PlatformTransactionManager.class)).executeWithoutResult(
                s -> rows(EntityManagerFactoryUtils.getTransactionalEntityManager(factory)));
            SENT.clear();
            String fails = null;
            try {
                call.run(context.getBean(FlowService.class), 1L);
            } catch (Exception e) {
                Throwable cause = e;
                while (cause.getCause() != null) cause = cause.getCause();
                fails = "-- fails with " + cause.getClass().getSimpleName();
            }
            System.out.println("-- FlowService." + name + " [" + state + "]");
            SENT.forEach(System.out::println);
            if (fails != null) System.out.println(fails);
        }
    }

    public static void main(String[] args) {
        database = args[0];
        LogManager.getLogManager().reset();
        LOG.setLevel(Level.FINE);
        LOG.addHandler(new Handler() {
            @Override public void publish(LogRecord record) {
                SENT.add(record.getMessage());
            }

            @Override public void flush() {}

            @Override public void close() {}
        });
        flow("f01ChangeTwo", "there", (s, id) -> s.f01ChangeTwo(id));
        flow("f02ChangeTwoNoTx", "there", (s, id) -> s.f02ChangeTwoNoTx(id));
        flow("f03SaveInLoop", "there", (s, id) -> s.f03SaveInLoop(List.of("p", "q")));
        flow("f04ReplyTo", "there", (s, id) -> s.f04ReplyTo(id));
        flow("f05NewAndOldLines", "there", (s, id) -> s.f05NewAndOldLines(id));
        flow("f06RemoveFirstLine", "there", (s, id) -> s.f06RemoveFirstLine(id));
        flow("f07RemoveLineById", "there", (s, id) -> s.f07RemoveLineById(id, 1L));
        flow("f08DeletePost", "there", (s, id) -> s.f08DeletePost(id));
        flow("f09SaveTwice", "there", (s, id) -> s.f09SaveTwice("n"));
        flow("f10SaveThenQuery", "there", (s, id) -> s.f10SaveThenQuery(id));
        flow("f11ExistsThenSave", "there", (s, id) -> s.f11ExistsThenSave(UUID.randomUUID()));
        flow("f12ChangeWithHelper", "there", (s, id) -> s.f12ChangeWithHelper(id));
        flow("f13SaveMapped", "there", (s, id) -> s.f13SaveMapped(List.of("p", "q")));
        flow("f14SaveMappedLambda", "there", (s, id) -> s.f14SaveMappedLambda(List.of("p", "q"), id));
        flow("f15NewPaper", "there", (s, id) -> s.f15NewPaper("t"));
        flow("f16NewSheet", "there", (s, id) -> s.f16NewSheet("t"));
        flow("f17NewCoupon", "there", (s, id) -> s.f17NewCoupon("NEW"));
        flow("f18ChangeCoupon", "there", (s, id) -> s.f18ChangeCoupon("OLD"));
        flow("f19DeleteNoTx", "there", (s, id) -> s.f19DeleteNoTx(id));
        flow("f20DeleteByIdNoTx", "there", (s, id) -> s.f20DeleteByIdNoTx(id));
        flow("f21DeleteAllBatch", "there", (s, id) -> s.f21DeleteAllBatch());
        flow("f22AddAfterSave", "there", (s, id) -> s.f22AddAfterSave(id));
        flow("f23DeleteLineOfLoaded", "there", (s, id) -> s.f23DeleteLineOfLoaded(id));
        flow("f24DeleteLineAlone", "there", (s, id) -> s.f24DeleteLineAlone(1L));
        flow("f25ReplaceLines", "there", (s, id) -> s.f25ReplaceLines(id));
        flow("f26DeleteThenSaveLines", "there", (s, id) -> s.f26DeleteThenSaveLines(id));
        flow("f27Upsert", "there", (s, id) -> s.f27Upsert("e@x"));
        flow("f27Upsert", "none", (s, id) -> s.f27Upsert("no"));
        flow("f28ReplyByReference", "there", (s, id) -> s.f28ReplyByReference(id));
        flow("f29FromRequest", "there", (s, id) -> s.f29FromRequest(id, "r"));
        flow("f29FromRequest", "gone", (s, id) -> s.f29FromRequest(77L, "r"));
        flow("f29FromRequest", "null", (s, id) -> s.f29FromRequest(null, "r"));
        flow("f30View", "there", (s, id) -> s.f30View(id));
        flow("f31Signup", "there", (s, id) -> s.f31Signup(id, id));
        flow("f32SignupWithId", "there", (s, id) -> s.f32SignupWithId(id, id));
        flow("f33GuardedDelete", "there", (s, id) -> s.f33GuardedDelete(id, "no"));
        flow("f34SetPlaces", "there", (s, id) -> s.f34SetPlaces(id, new HashSet<>(List.of("y", "z"))));
        flow("f35NewPurchaseWithLines", "there", (s, id) -> s.f35NewPurchaseWithLines(id, List.of("p", "q")));
        flow("f36SaveEach", "there", (s, id) -> s.f36SaveEach(List.of(new Customer("n"), new Customer(1L, "m"))));
        flow("f37DirtyOnly", "there", (s, id) -> s.f37DirtyOnly(id));
        flow("f38DeletePostWithReplies", "there", (s, id) -> s.f38DeletePostWithReplies(id));
        flow("f39ChangeNoTxLines", "there", (s, id) -> s.f39ChangeNoTxLines(id));
        flow("f40MapSave", "there", (s, id) -> s.f40MapSave(id));
        flow("f41InTemplate", "there", (s, id) -> s.f41InTemplate(id));
        flow("f42DeleteAllOneByOne", "there", (s, id) -> s.f42DeleteAllOneByOne());
        flow("f43NewCouponIfNone", "there", (s, id) -> s.f43NewCouponIfNone("OLD"));
        flow("f43NewCouponIfNone", "none", (s, id) -> s.f43NewCouponIfNone("NO"));
        flow("f44CountBySave", "there", (s, id) -> s.f44CountBySave("zz"));
        flow("f45ReadPlace", "there", (s, id) -> s.f45ReadPlace(id));
        flow("f46FillPlace", "there", (s, id) -> s.f46FillPlace(id));
        flow("f46FillPlace", "filled", (s, id) -> s.f46FillPlace(2L));
        flow("f47EmptyPlace", "there", (s, id) -> s.f47EmptyPlace(id));
        flow("f47EmptyPlace", "filled", (s, id) -> s.f47EmptyPlace(2L));
        flow("f48ChangeReadOnly", "there", (s, id) -> s.f48ChangeReadOnly(id));
        flow("f49ChangeFoundByEmail", "there", (s, id) -> s.f49ChangeFoundByEmail("e@x"));
    }
}

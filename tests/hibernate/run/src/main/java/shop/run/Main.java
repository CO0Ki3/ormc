package shop.run;

import com.querydsl.jpa.impl.JPAQueryFactory;
import jakarta.persistence.EntityManager;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.Type;
import java.time.LocalDateTime;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.TreeSet;
import java.util.logging.LogManager;
import org.hibernate.boot.model.naming.CamelCaseToUnderscoresNamingStrategy;
import org.hibernate.cfg.Configuration;
import org.hibernate.resource.jdbc.spi.StatementInspector;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.support.JpaRepositoryFactory;
import shop.BankPayment;
import shop.CardPayment;
import shop.ColdParcel;
import shop.AuditLog;
import shop.Customer;
import shop.CustomerRepository;
import shop.GiftParcel;
import shop.Entities;
import shop.KotlinSearch;
import shop.Order;
import shop.OrderRepository;
import shop.OrderFinder;
import shop.OrderLine;
import shop.OrderStatus;
import shop.OrderSummary;
import shop.Parcel;
import shop.Payment;
import shop.Profile;
import shop.Review;
import shop.Search;
import shop.Shapes;
import shop.SortedOrderRepository;
import shop.SortedOrders;
import shop.SpecifiedOrders;
import shop.Tag;

/** Calls every query with every combination of arguments, and prints the SQL that Hibernate sends. */
public class Main {
    private static final List<String> SENT = new ArrayList<>();
    private static Customer CUSTOMER;
    private static Order ORDER;
    private static Tag TAG;

    public static void main(String[] args) throws Exception {
        LogManager.getLogManager().reset();
        try (var factory = configuration(args[0], SENT).buildSessionFactory(); var manager = factory.createEntityManager()) {
            CUSTOMER = manager.getReference(Customer.class, 1L);
            ORDER = manager.getReference(Order.class, 1L);
            TAG = manager.getReference(Tag.class, 1L);
            var queries = new JPAQueryFactory(manager);
            for (Object target : List.of(new Shapes(queries), new Search(queries), new KotlinSearch(queries))) {
                calls(target, target.getClass(), manager);
            }
            var repositories = new JpaRepositoryFactory(manager);
            var specified = new SpecifiedOrders(repositories.getRepository(OrderFinder.class));
            var sorted = new SortedOrders(repositories.getRepository(SortedOrderRepository.class));
            for (Object target : List.of(new Entities(manager), specified, sorted)) {
                calls(target, target.getClass(), manager);
            }
            for (Class<?> type : List.of(CustomerRepository.class, OrderRepository.class)) {
                calls(repositories.getRepository(type), type, manager);
            }
        }
    }

    /** Writes for this database, and adds what it sends to a list. */
    public static Configuration configuration(String database, List<String> sent) {
        Configuration configuration = new Configuration()
            .addAnnotatedClass(AuditLog.class)
            .addAnnotatedClass(Customer.class)
            .addAnnotatedClass(Order.class)
            .addAnnotatedClass(OrderLine.class)
            .addAnnotatedClass(Profile.class)
            .addAnnotatedClass(Review.class)
            .addAnnotatedClass(BankPayment.class)
            .addAnnotatedClass(CardPayment.class)
            .addAnnotatedClass(ColdParcel.class)
            .addAnnotatedClass(GiftParcel.class)
            .addAnnotatedClass(Parcel.class)
            .addAnnotatedClass(Payment.class)
            .addAnnotatedClass(Tag.class)
            .setPhysicalNamingStrategy(new CamelCaseToUnderscoresNamingStrategy())
            .setProperty("hibernate.dialect", "org.hibernate.dialect." + database + "Dialect")
            // Hibernate writes for the other database. What H2 thinks of it does not matter.
            .setProperty("hibernate.connection.url", "jdbc:h2:mem:t;MODE=" + database)
            .setProperty("hibernate.hbm2ddl.auto", "create");
        configuration.setStatementInspector((StatementInspector) sql -> {
            sent.add(sql);
            return sql;
        });
        return configuration;
    }

    private static void calls(Object target, Class<?> type, EntityManager manager) throws Exception {
        Method[] methods = type.getDeclaredMethods();
        Arrays.sort(methods, Comparator.comparing(Method::getName));
        for (Method method : methods) {
            if (Modifier.isPublic(method.getModifiers()) && !method.isSynthetic()) {
                call(target, type, method, manager);
            }
        }
    }

    private static void call(Object target, Class<?> owner, Method method, EntityManager manager) throws Exception {
        var all = new TreeSet<String>();
        String problem = null;
        for (List<Object> arguments : combinations(method.getGenericParameterTypes())) {
            SENT.clear();
            manager.getTransaction().begin();
            try {
                method.invoke(target, arguments.toArray());
            } catch (InvocationTargetException e) {
                problem = String.valueOf(e.getCause());
            }
            manager.getTransaction().rollback();
            all.addAll(SENT);
        }
        if (all.isEmpty()) {
            throw new IllegalStateException(method + " sent nothing: " + problem);
        }
        System.out.println("-- " + owner.getSimpleName() + "." + method.getName());
        all.forEach(System.out::println);
    }

    private static List<List<Object>> combinations(Type[] types) {
        List<List<Object>> all = List.of(List.of());
        for (Type type : types) {
            List<List<Object>> longer = new ArrayList<>();
            for (List<Object> start : all) {
                for (Object value : values(type)) {
                    var next = new ArrayList<>(start);
                    next.add(value);
                    longer.add(next);
                }
            }
            all = longer;
        }
        return all;
    }

    private static List<Object> values(Type type) {
        String name = type.getTypeName();
        if (name.contains("<") && name.contains("OrderStatus")) return List.of(List.of(OrderStatus.PAID, OrderStatus.PLACED));
        if (name.endsWith("List<java.lang.Long>")) return List.of(List.of(1L, 2L));
        if (name.endsWith("List<java.lang.String>")) return List.of(List.of("a", "b"));
        if (name.endsWith("List<shop.Order>")) return List.of(List.of(ORDER, ORDER));
        if (name.endsWith("List<shop.Customer>")) return List.of(List.of(CUSTOMER, CUSTOMER));
        if (type == Customer.class) return Arrays.asList(null, CUSTOMER);
        if (type == OrderSummary.class) return List.of(new OrderSummary(1L, OrderStatus.PAID));
        if (type == Tag.class) return List.of(TAG);
        if (type == Order.class) return Arrays.asList(null, ORDER);
        if (type == LocalDateTime.class) return Arrays.asList(null, LocalDateTime.of(2026, 1, 1, 0, 0));
        // Only the second page counts, since an empty first one has nothing to count.
        if (type == Pageable.class) return List.of(PageRequest.of(1, 10), PageRequest.of(0, 10), Pageable.unpaged());
        if (type == boolean.class) return List.of(true, false);
        if (type == long.class) return List.of(1L);
        if (type == int.class) return List.of(1);
        if (type == String.class) return Arrays.asList(null, "", "a");
        if (type == Long.class) return Arrays.asList(null, 1L);
        if (type == Integer.class) return Arrays.asList(null, 1);
        if (type == OrderStatus.class) {
            var values = new ArrayList<Object>(Arrays.asList(OrderStatus.values()));
            values.add(null);
            return values;
        }
        throw new IllegalArgumentException("no values for " + type);
    }
}

package shop.loads;

import com.querydsl.jpa.impl.JPAQueryFactory;
import jakarta.persistence.EntityManager;
import jakarta.persistence.EntityManagerFactory;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.ParameterizedType;
import java.lang.reflect.Type;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.TreeSet;
import java.util.function.Function;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.support.JpaRepositoryFactory;

/**
 * Prints what Hibernate sends for every kind of association in every clause. There are no
 * rows, so that is the query alone.
 */
public class Kinds {
    public static void main(String[] args) throws Exception {
        try (var factory = Main.factory(args[0], null)) {
            for (Class<?> type : List.of(
                PlainKind.class, RequiredKind.class, RequiredKeyKind.class, OtherColumnKind.class,
                EmbeddedKind.class, OtherSideKind.class, RequiredOtherSideKind.class,
                SameKeyKind.class, RestrictedKind.class, ListKind.class, RestrictedListKind.class,
                LinkKind.class, ValuesKind.class, OrderedValuesKind.class)) {
                calls(factory, type, manager -> new JpaRepositoryFactory(manager).getRepository(type));
            }
            calls(factory, KindsOfQueryDsl.class, manager -> new KindsOfQueryDsl(new JPAQueryFactory(manager)));
            calls(factory, KindsOfCriteria.class, KindsOfCriteria::new);
        }
    }

    private static void calls(EntityManagerFactory factory, Class<?> type, Function<EntityManager, Object> make)
        throws Exception {
        Method[] methods = type.getDeclaredMethods();
        Arrays.sort(methods, Comparator.comparing(Method::getName));
        for (Method method : methods) {
            if (method.isSynthetic()) {
                continue;
            }
            var all = new TreeSet<String>();
            Throwable problem = null;
            for (int i = 0; i < 6; i++) {
                Pageable page = i < 2 ? Pageable.unpaged() : PageRequest.of(i / 2 - 1, 2);
                boolean isNull = i % 2 == 1;
                Main.SENT.clear();
                try (var manager = factory.createEntityManager()) {
                    manager.getTransaction().begin();
                    try {
                        method.invoke(make.apply(manager), arguments(method, page, isNull, manager));
                    } catch (InvocationTargetException | RuntimeException e) {
                        // What H2 thinks of the statement does not matter.
                        problem = e;
                    }
                    manager.getTransaction().rollback();
                }
                all.addAll(Main.SENT);
            }
            if (all.isEmpty()) {
                throw new IllegalStateException(method + " sent nothing", problem);
            }
            System.out.println("-- " + type.getSimpleName() + "." + method.getName());
            all.forEach(System.out::println);
        }
    }

    private static Object[] arguments(Method method, Pageable page, boolean isNull, EntityManager manager) {
        var values = new ArrayList<Object>();
        for (Type type : method.getGenericParameterTypes()) {
            if (type == long.class) values.add(1L);
            else if (type == int.class) values.add(1);
            else if (type == String.class) values.add(isNull ? null : "x");
            else if (type == Pageable.class) values.add(page);
            else if (type instanceof ParameterizedType list) values.add(List.of(list.getActualTypeArguments()[0] == Coded.class ? coded() : manager.getReference((Class<?>) list.getActualTypeArguments()[0], 1L)));
            // Its key is a code, which a stand-in would have to load first.
            else if (type == Coded.class && !isNull) values.add(coded());
            else values.add(isNull ? null : manager.getReference((Class<?>) type, 1L));
        }
        return values.toArray();
    }

    private static Coded coded() {
        var coded = new Coded();
        coded.id = 1L;
        coded.code = "x";
        return coded;
    }
}

package shop.loops;

import com.querydsl.jpa.impl.JPAQueryFactory;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.logging.LogManager;
import java.util.stream.LongStream;
import shop.Loops;

/** Calls every query with lists of different lengths, and prints what Hibernate sends for each length. */
public class Main {
    public static void main(String[] args) throws Exception {
        LogManager.getLogManager().reset();
        List<String> sent = new ArrayList<>();
        var configuration = shop.run.Main.configuration(args[0], sent);
        try (var factory = configuration.buildSessionFactory(); var manager = factory.createEntityManager()) {
            var loops = new Loops(new JPAQueryFactory(manager), manager);
            Method[] methods = Loops.class.getDeclaredMethods();
            Arrays.sort(methods, Comparator.comparing(Method::getName));
            for (Method method : methods) {
                if (method.isSynthetic()) {
                    continue;
                }
                System.out.println("-- Loops." + method.getName());
                for (int length = 0; length <= 3; length++) {
                    sent.clear();
                    try {
                        method.invoke(loops, LongStream.rangeClosed(1, length).boxed().toList());
                    } catch (InvocationTargetException e) {
                        sent.add("fails: " + e.getCause().getClass().getSimpleName());
                    }
                    for (String sql : sent) {
                        System.out.println(length + " " + sql);
                    }
                }
            }
        }
    }
}

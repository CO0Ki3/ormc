package shop;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.lang.reflect.Type;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.TreeSet;
import org.jooq.SQLDialect;
import org.jooq.impl.DSL;
import org.jooq.tools.jdbc.MockConnection;
import org.jooq.tools.jdbc.MockResult;

/** Calls every query with every combination of arguments, and prints the SQL that jOOQ sends. */
public class Main {
    private static final List<String> SENT = new ArrayList<>();

    public static void main(String[] args) throws Exception {
        System.setProperty("org.jooq.no-logo", "true");
        System.setProperty("org.jooq.no-tips", "true");
        // No database: every statement is written down, and changes one row.
        var connection = new MockConnection(context -> {
            for (String sql : context.batchSQL()) {
                SENT.add(sql.replaceAll("\\s+", " ").trim());
            }
            return new MockResult[] {new MockResult(1, null)};
        });
        var dsl = DSL.using(connection, SQLDialect.valueOf(args[0]));
        for (Object target : List.of(new Search(dsl), new Writes(dsl))) {
            Method[] methods = target.getClass().getDeclaredMethods();
            Arrays.sort(methods, Comparator.comparing(Method::getName));
            for (Method method : methods) {
                if (Modifier.isPublic(method.getModifiers()) && !method.isSynthetic()) {
                    call(target, method);
                }
            }
        }
    }

    private static void call(Object target, Method method) throws Exception {
        var all = new TreeSet<String>();
        Throwable problem = null;
        for (List<Object> arguments : combinations(method.getGenericParameterTypes())) {
            SENT.clear();
            try {
                method.invoke(target, arguments.toArray());
            } catch (InvocationTargetException e) {
                problem = e.getCause();
            }
            all.addAll(SENT);
        }
        System.out.println("-- " + target.getClass().getSimpleName() + "." + method.getName());
        if (all.isEmpty()) {
            throw new IllegalStateException(method + " sent nothing", problem);
        }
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
        if (type == Long.class) return Arrays.asList(null, 1L);
        if (type == String.class) return Arrays.asList(null, "a");
        if (type.getTypeName().endsWith("List<java.lang.Long>")) return List.of(List.of(1L), List.of(1L, 2L), List.of());
        throw new IllegalArgumentException("no values for " + type);
    }
}

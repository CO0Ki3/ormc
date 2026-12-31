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
import org.jooq.Field;
import org.jooq.SQLDialect;
import org.jooq.exception.NoDataFoundException;
import org.jooq.impl.DSL;
import org.jooq.tools.jdbc.MockConnection;
import org.jooq.tools.jdbc.MockResult;
import depot.Kinds;

/** Calls every query with every combination of arguments, and prints the SQL that jOOQ sends. */
public class Main {
    private static final List<String> SENT = new ArrayList<>();

    public static void main(String[] args) throws Exception {
        System.setProperty("org.jooq.no-logo", "true");
        System.setProperty("org.jooq.no-tips", "true");
        // No database: every statement is written down. It changes one row, or finds none.
        var connection = new MockConnection(context -> {
            for (String sql : context.batchSQL()) {
                // One line is one statement, so a comment cannot end with its line.
                SENT.add(sql.replaceAll("--[^\n]*", "").replaceAll("\\s+", " ").trim());
            }
            if (context.batchSQL().length == 1 && context.batchSQL()[0].startsWith("set @t")) {
                // MySQL gets four statements in one text, for lists that are long.
                return new MockResult[] {answer("select")};
            }
            var answers = new MockResult[context.batchSQL().length];
            Arrays.setAll(answers, i -> answer(context.batchSQL()[i]));
            return answers;
        });
        var dsl = DSL.using(connection, SQLDialect.valueOf(args[0]));
        var all = new ArrayList<Object>(List.of(new Search(dsl), new Writes(dsl), new Selects(dsl), new Fields(dsl), new Conditions(dsl), new Changes(dsl), new Records(dsl), new Texts(dsl), new Kinds(dsl)));
        if (args[0].equals("POSTGRES")) {
            all.add(new depot.Arrays(dsl));
        }
        for (Object target : all) {
            Method[] methods = target.getClass().getDeclaredMethods();
            Arrays.sort(methods, Comparator.comparing(Method::getName));
            for (Method method : methods) {
                if (Modifier.isPublic(method.getModifiers()) && !method.isSynthetic()) {
                    call(target, method);
                }
            }
        }
    }

    /** A count is always 1, and so is every key that a statement gives back. */
    private static MockResult answer(String sql) {
        boolean isNumber = sql.matches("select (count\\(\\*\\)( as .c.)? from |exists |1 where exists |nextval).*");
        int back = sql.lastIndexOf(" returning ");
        // A database that has no `returning` gives the new key back on its own.
        if (!isNumber && back < 0 && !sql.startsWith("insert into")) {
            return sql.startsWith("select") || sql.startsWith("with") ? new MockResult(0, DSL.using(SQLDialect.DEFAULT).newResult()) : new MockResult(1);
        }
        String key = sql.contains("parcels") ? "00000000-0000-0000-0000-000000000001" : "1";
        int count = back < 0 ? 1 : sql.endsWith("*") ? 5 : sql.substring(back).split(", ").length;
        Field<?>[] fields = new Field<?>[count];
        Arrays.setAll(fields, i -> DSL.field(DSL.name("c" + i), String.class));
        var result = DSL.using(SQLDialect.DEFAULT).newResult(fields);
        var row = DSL.using(SQLDialect.DEFAULT).newRecord(fields);
        for (int i = 0; i < (count > 2 ? 1 : count); i++) {
            row.setValue(DSL.field(DSL.name("c" + i), String.class), key);
        }
        result.add(row);
        return new MockResult(1, result);
    }

    private static void call(Object target, Method method) throws Exception {
        var all = new TreeSet<String>();
        Throwable problem = null;
        for (List<Object> arguments : combinations(method.getGenericParameterTypes())) {
            SENT.clear();
            try {
                method.invoke(target, arguments.toArray());
            } catch (InvocationTargetException e) {
                // There is no row to read again.
                problem = e.getCause() instanceof NoDataFoundException ? problem : e.getCause();
            }
            all.addAll(SENT);
        }
        if (problem != null) {
            throw new IllegalStateException(method + " failed", problem);
        }
        System.out.println("-- " + target.getClass().getSimpleName() + "." + method.getName());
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

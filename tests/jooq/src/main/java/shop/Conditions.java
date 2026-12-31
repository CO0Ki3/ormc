package shop;

import static org.jooq.impl.DSL.*;
import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.List;
import java.util.stream.Collectors;
import org.jooq.Condition;
import org.jooq.DSLContext;
import org.jooq.impl.DSL;

/** What stands behind `where`. */
public class Conditions {
    private final DSLContext dsl;

    public Conditions(DSLContext dsl) {
        this.dsl = dsl;
    }

    private void when(Condition... all) {
        for (Condition one : all) {
            dsl.select(ORDERS.ID).from(ORDERS).where(one).fetch();
        }
    }

    public void compared() {
        when(ORDERS.ID.equal(1L), ORDERS.ID.ne(1L), ORDERS.ID.notEqual(1L), ORDERS.ID.lessThan(1L), ORDERS.ID.lessOrEqual(1L), ORDERS.ID.greaterThan(1L), ORDERS.ID.greaterOrEqual(1L), ORDERS.ID.eq(ORDERS.BUYER_ID), ORDERS.ID.eq(inline(1L)), ORDERS.ID.eq(ORDERS.BUYER_ID.plus(1)));
        when(ORDERS.STATUS.isDistinctFrom("a"), ORDERS.STATUS.isNotDistinctFrom("a"), ORDERS.STATUS.notEqualIgnoreCase("a"), ORDERS.ID.compare(org.jooq.Comparator.GREATER, 1L));
    }

    public void ranges() {
        when(ORDERS.ID.between(1L).and(2L), ORDERS.ID.notBetween(1L, 2L), ORDERS.ID.betweenSymmetric(1L, 2L), ORDERS.ID.between(ORDERS.BUYER_ID, val(3L)));
        when(ORDERS.ID.between(1L, 2L).and(ORDERS.STATUS.eq("a")).or(ORDERS.ID.isNull()));
    }

    public void texts() {
        when(ORDERS.STATUS.like("a%"), ORDERS.STATUS.notLike("a%"), ORDERS.STATUS.likeIgnoreCase("a%"), ORDERS.STATUS.notLikeIgnoreCase("a%"), ORDERS.STATUS.like("a!%", '!'), ORDERS.STATUS.like("a").escape('#'), ORDERS.STATUS.like(concat(inline("%"), val("a"), inline("%"))), ORDERS.STATUS.likeIgnoreCase(ORDERS.STATUS));
        when(ORDERS.STATUS.contains("a"), ORDERS.STATUS.notContains("a"), ORDERS.STATUS.startsWith("a"), ORDERS.STATUS.endsWith("a"), ORDERS.STATUS.containsIgnoreCase("a"), ORDERS.STATUS.startsWithIgnoreCase("a"), ORDERS.STATUS.endsWithIgnoreCase("a"), ORDERS.STATUS.notContainsIgnoreCase("a"), ORDERS.STATUS.contains(ORDERS.STATUS), ORDERS.STATUS.contains(inline("b")));
        when(ORDERS.STATUS.likeRegex("a.*"), ORDERS.STATUS.notLikeRegex("a.*"), ORDERS.ID.like("1%"), lower(ORDERS.STATUS).eq("a"), lower(ORDERS.STATUS).like("%" + "a".toLowerCase() + "%"), ORDERS.ID.likeIgnoreCase("1"));
    }

    public void empty() {
        when(ORDERS.STATUS.isNull(), ORDERS.STATUS.isNotNull(), CUSTOMERS.ACTIVE.isTrue(), CUSTOMERS.ACTIVE.isFalse(), ORDERS.STATUS.isTrue(), ORDERS.STATUS.eq((String) null), ORDERS.STATUS.ne((String) null));
    }

    public void lists(List<Long> ids) {
        when(ORDERS.ID.in(1L, 2L), ORDERS.ID.in(List.of(1L)), ORDERS.ID.notIn(List.of(1L, 2L)), ORDERS.ID.in(ORDERS.BUYER_ID, val(1L)), ORDERS.ID.in(ids), ORDERS.ID.notIn(ids), ORDERS.ID.in(List.of()), ORDERS.ID.notIn(List.of()), ORDERS.STATUS.in("a", "b"), ORDERS.STATUS.in(Arrays.asList("a", "b", "c")));
    }

    public void values(List<Long> ids) {
        List<Long> more = ids.stream().map(id -> id + 1).collect(Collectors.toList());
        when(ORDERS.ID.in(more));
    }

    public void combined() {
        Condition a = ORDERS.ID.eq(1L), b = ORDERS.ID.eq(2L), c = ORDERS.ID.eq(3L);
        when(and(a, b, c), or(a, b, c), and(a), or(a), and(List.of(a, b)), or(List.of(a, b)), a.and(or(b, c)), a.or(b).or(c), a.or(b.and(c)), a.and(b).or(c), not(a), not(a.and(b)), a.not(), a.andNot(b), a.orNot(b), a.and(not(b.or(c))), and(), or(), condition(ORDERS.STATUS.eq("x")));
        when(noCondition().and(a), noCondition().or(a), a.and(noCondition()), a.or(noCondition()), noCondition(), trueCondition().and(a), falseCondition().or(a), falseCondition(), trueCondition(), noCondition().not(), not(noCondition()), and(noCondition(), a), or(noCondition(), a, b), a.or(and(noCondition(), b)), a.xor(b), and(a, trueCondition()), not(trueCondition()));
    }

    public void several() {
        Condition a = ORDERS.ID.eq(1L), b = ORDERS.ID.eq(2L), c = ORDERS.ID.eq(3L);
        dsl.selectFrom(ORDERS).where(a, b).fetch();
        dsl.selectFrom(ORDERS).where(List.of(a, b)).and(c).fetch();
        dsl.selectFrom(ORDERS).where(a).or(b).and(c).fetch();
        dsl.selectFrom(ORDERS).where(a).orExists(selectOne()).andNot(b).fetch();
        dsl.selectFrom(ORDERS).where(noCondition()).and(a).fetch();
        dsl.selectFrom(ORDERS).where(noCondition()).or(a).fetch();
        dsl.selectFrom(ORDERS).where(List.of()).fetch();
        dsl.selectFrom(ORDERS).where(a.or(b), c).fetch();
        dsl.selectFrom(ORDERS).where().fetch();
    }

    public void rows() {
        when(row(ORDERS.ID, ORDERS.STATUS).eq(1L, "a"), row(ORDERS.ID, ORDERS.STATUS).in(row(1L, "a"), row(2L, "b")), row(ORDERS.ID, ORDERS.STATUS).in(select(CUSTOMERS.ID, CUSTOMERS.NAME).from(CUSTOMERS)), row(ORDERS.ID, ORDERS.STATUS).gt(1L, "a"), row(ORDERS.ID, ORDERS.STATUS).ne(row(1L, "a")));
    }

    public void subqueries() {
        when(ORDERS.ID.eq(any(select(CUSTOMERS.ID).from(CUSTOMERS))), ORDERS.ID.gt(all(select(CUSTOMERS.ID).from(CUSTOMERS))), ORDERS.ID.ne(select(max(CUSTOMERS.ID)).from(CUSTOMERS)), exists(select(CUSTOMERS.ID).from(CUSTOMERS)), notExists(select().from(CUSTOMERS)), exists(selectOne().from(CUSTOMERS)).and(ORDERS.ID.eq(1L)));
    }

    public void plain() {
        when(condition("a = 1"), condition("a = ?", 5), condition("{0} = {1}", ORDERS.ID, val(1)), condition("a = ?", 5).and(ORDERS.ID.eq(1L)), ORDERS.ID.eq(1L).and("b > ?", 2), ORDERS.ID.eq(1L).or("b"), condition(field("done", Boolean.class)), condition(CUSTOMERS.ACTIVE), condition(true), CUSTOMERS.ACTIVE.eq(CUSTOMERS.ACTIVE), condition(val(true)), not(condition("a = 1")), not(condition(CUSTOMERS.ACTIVE)));
        dsl.selectFrom(ORDERS).where("a = ?", 5).fetch();
        dsl.selectFrom(ORDERS).where("a = 5").and("b").fetch();
    }

    public void helper(String status, Long buyer) {
        dsl.selectFrom(ORDERS).where(of(status), by(buyer)).fetch();
    }

    private Condition of(String status) {
        return status == null ? noCondition() : ORDERS.STATUS.eq(status);
    }

    private Condition by(Long buyer) {
        if (buyer == null) {
            return DSL.trueCondition();
        }
        return ORDERS.BUYER_ID.eq(buyer);
    }

    public void reduced(String status, Long buyer) {
        Collection<Condition> all = new ArrayList<>();
        if (status != null) {
            all.add(ORDERS.STATUS.eq(status));
        }
        if (buyer != null) {
            all.add(ORDERS.BUYER_ID.eq(buyer));
        }
        dsl.selectFrom(ORDERS).where(all.stream().reduce(noCondition(), Condition::and)).fetch();
        dsl.selectFrom(ORDERS).where(DSL.or(all)).fetch();
        dsl.selectFrom(ORDERS).where(all.isEmpty() ? falseCondition() : DSL.and(all)).fetch();
    }

    public void eachOf(List<Long> ids) {
        Condition where = noCondition();
        for (Long id : ids) {
            where = where.or(ORDERS.ID.eq(id));
        }
        dsl.selectFrom(ORDERS).where(where).fetch();
        dsl.selectFrom(ORDERS).where(DSL.or(ids.stream().map(ORDERS.ID::eq).toList())).fetch();
        dsl.selectFrom(ORDERS).where(ORDERS.STATUS.eq("a").and(DSL.or(ids.stream().map(id -> ORDERS.ID.eq(id)).collect(Collectors.toList())))).fetch();
    }
}

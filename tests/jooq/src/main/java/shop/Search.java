package shop;

import static org.jooq.impl.DSL.count;
import static org.jooq.impl.DSL.noCondition;
import static org.jooq.impl.DSL.sum;
import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;
import static shop.Tables.ORDER_LINES;

import java.util.ArrayList;
import java.util.List;
import org.jooq.Condition;
import org.jooq.DSLContext;
import org.jooq.impl.DSL;

/** Reads, with conditions that code puts together. */
public class Search {
    private final DSLContext dsl;

    public Search(DSLContext dsl) {
        this.dsl = dsl;
    }

    public Object all() {
        return dsl.selectFrom(ORDERS).fetch();
    }

    public Object byId(Long id) {
        return dsl.selectFrom(ORDERS).where(ORDERS.ID.eq(id)).fetchOne();
    }

    public Object some(Long id) {
        return dsl.select(ORDERS.ID, ORDERS.STATUS).from(ORDERS).where(ORDERS.ID.gt(id)).orderBy(ORDERS.ID.desc(), ORDERS.STATUS).limit(10).offset(5).fetch();
    }

    public Object limitOnly() {
        return dsl.select(ORDERS.ID).from(ORDERS).limit(10).fetch();
    }

    public Object selectAll() {
        return dsl.select().from(ORDERS).fetch();
    }

    public Object distinct() {
        return dsl.selectDistinct(ORDERS.STATUS).from(ORDERS).fetch();
    }

    public Object joined(String name) {
        return dsl.select(ORDERS.ID, CUSTOMERS.NAME).from(ORDERS).join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).leftJoin(ORDER_LINES)
            .on(ORDER_LINES.ORDER_ID.eq(ORDERS.ID)).and(ORDER_LINES.QUANTITY.gt(1)).where(CUSTOMERS.NAME.like(name)).fetch();
    }

    public Object optional(String status, Long buyer) {
        Condition where = noCondition();
        if (status != null) {
            where = where.and(ORDERS.STATUS.eq(status));
        }
        if (buyer != null) {
            where = where.and(ORDERS.BUYER_ID.eq(buyer));
        }
        return dsl.selectFrom(ORDERS).where(where).fetch();
    }

    public Object trueFirst(String status) {
        Condition where = DSL.trueCondition();
        if (status != null) {
            where = where.and(ORDERS.STATUS.eq(status));
        }
        return dsl.selectFrom(ORDERS).where(where).fetch();
    }

    public Object listOfConditions(String status, Long buyer) {
        List<Condition> all = new ArrayList<>();
        if (status != null) all.add(ORDERS.STATUS.eq(status));
        if (buyer != null) all.add(ORDERS.BUYER_ID.eq(buyer));
        return dsl.selectFrom(ORDERS).where(all).fetch();
    }

    public Object orInAnd() {
        return dsl.select(ORDERS.ID).from(ORDERS).where(ORDERS.ID.eq(1L).or(ORDERS.ID.eq(2L)).and(ORDERS.STATUS.ne("a"))).and(ORDERS.ID.isNotNull().or(ORDERS.ID.lt(5L))).fetch();
    }

    public Object andInAnd() {
        return dsl.select(ORDERS.ID).from(ORDERS).where(ORDERS.ID.eq(1L).and(ORDERS.ID.eq(2L).and(ORDERS.ID.eq(3L)))).or(ORDERS.ID.eq(4L)).fetch();
    }

    public Object operators(List<Long> ids) {
        return dsl.select(ORDERS.ID).from(ORDERS).where(ORDERS.ID.in(ids), ORDERS.ID.notIn(1L, 2L), ORDERS.ID.between(1L, 9L), ORDERS.ID.ge(1L), ORDERS.ID.le(9L),
            ORDERS.STATUS.isNull(), ORDERS.STATUS.contains("a"), ORDERS.STATUS.startsWith("b"), ORDERS.STATUS.likeIgnoreCase("c"), ORDERS.STATUS.containsIgnoreCase("d"),
            ORDERS.STATUS.equalIgnoreCase("e"), ORDERS.STATUS.eq("x").not()).fetch();
    }

    public Object nullValue() {
        return dsl.select(ORDERS.ID).from(ORDERS).where(ORDERS.STATUS.eq((String) null)).fetch();
    }

    public Object booleanField() {
        return dsl.select(CUSTOMERS.ID).from(CUSTOMERS).where(CUSTOMERS.ACTIVE.eq(true)).and(CUSTOMERS.ACTIVE.isTrue()).and(CUSTOMERS.ACTIVE).fetch();
    }

    public Object grouped() {
        return dsl.select(ORDERS.STATUS, count(), sum(ORDERS.TOTAL).as("total")).from(ORDERS).groupBy(ORDERS.STATUS).having(count().gt(1)).orderBy(DSL.field("total").desc()).fetch();
    }

    public Object counted() {
        return dsl.fetchCount(ORDERS, ORDERS.STATUS.eq("a"));
    }

    public Object countedQuery() {
        return dsl.fetchCount(dsl.selectFrom(ORDERS).where(ORDERS.STATUS.eq("a")));
    }

    public Object selectCount() {
        return dsl.selectCount().from(ORDERS).fetchOne(0, int.class);
    }

    public Object exists(Long id) {
        return dsl.fetchExists(ORDERS, ORDERS.ID.eq(id));
    }

    public Object existsQuery(Long id) {
        return dsl.fetchExists(dsl.selectOne().from(ORDERS).where(ORDERS.ID.eq(id)));
    }

    public Object existsInWhere() {
        return dsl.select(CUSTOMERS.ID).from(CUSTOMERS).whereExists(dsl.selectOne().from(ORDERS).where(ORDERS.BUYER_ID.eq(CUSTOMERS.ID))).fetch();
    }

    public Object inQuery() {
        return dsl.select(CUSTOMERS.ID).from(CUSTOMERS).where(CUSTOMERS.ID.in(dsl.select(ORDERS.BUYER_ID).from(ORDERS))).fetch();
    }

    public Object locked(Long id) {
        return dsl.selectFrom(ORDERS).where(ORDERS.ID.eq(id)).forUpdate().fetchOne();
    }

    public Object skipLocked() {
        return dsl.select(ORDERS.ID).from(ORDERS).limit(1).forUpdate().skipLocked().fetch();
    }

    public Object alias() {
        var o = ORDERS.as("o");
        return dsl.select(o.ID, o.STATUS.as("s")).from(o).where(o.ID.eq(1L)).fetch();
    }

    public Object dslFetch() {
        return dsl.fetch(ORDERS, ORDERS.ID.eq(1L));
    }

    public Object fetchOneOfTable() {
        return dsl.fetchOne(ORDERS, ORDERS.ID.eq(1L));
    }

    public Object names() {
        return dsl.select(DSL.field("id"), DSL.field(DSL.name("o", "status"), String.class)).from(DSL.table("orders o")).where(DSL.field("id").eq(1)).and("total > ?", 5).fetch();
    }

    public Object plain(Long id) {
        return dsl.fetch("select * from orders where id = ?", id);
    }
}

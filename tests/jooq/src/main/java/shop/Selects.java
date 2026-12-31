package shop;

import static org.jooq.impl.DSL.asterisk;
import static org.jooq.impl.DSL.count;
import static org.jooq.impl.DSL.exists;
import static org.jooq.impl.DSL.field;
import static org.jooq.impl.DSL.inline;
import static org.jooq.impl.DSL.lateral;
import static org.jooq.impl.DSL.max;
import static org.jooq.impl.DSL.name;
import static org.jooq.impl.DSL.partitionBy;
import static org.jooq.impl.DSL.rowNumber;
import static org.jooq.impl.DSL.select;
import static org.jooq.impl.DSL.selectCount;
import static org.jooq.impl.DSL.selectDistinct;
import static org.jooq.impl.DSL.selectFrom;
import static org.jooq.impl.DSL.selectOne;
import static org.jooq.impl.DSL.table;
import static org.jooq.impl.DSL.val;
import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;
import static shop.Tables.ORDER_LINES;

import java.util.List;
import org.jooq.DSLContext;
import org.jooq.Record;
import org.jooq.SelectConditionStep;
import org.jooq.SelectQuery;
import org.jooq.SortField;
import org.jooq.impl.DSL;
import org.jooq.impl.SQLDataType;
import shop.tables.Orders;

/** The clauses of a select. */
public class Selects {
    private final DSLContext dsl;

    public Selects(DSLContext dsl) {
        this.dsl = dsl;
    }

    public void joins() {
        dsl.select(ORDERS.ID).from(ORDERS).innerJoin(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).leftOuterJoin(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID), CUSTOMERS.ACTIVE.isTrue()).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).rightJoin(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).crossJoin(CUSTOMERS).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).join(CUSTOMERS).using(ORDERS.ID).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).naturalJoin(CUSTOMERS).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).or(CUSTOMERS.ID.eq(1L)).join(ORDER_LINES).on("true").fetch();
    }

    public void leftJoinKept() {
        dsl.select(CUSTOMERS.asterisk(), count(ORDERS.ID)).from(CUSTOMERS).leftJoin(ORDERS).on(ORDERS.BUYER_ID.eq(CUSTOMERS.ID)).and(ORDERS.STATUS.eq("a").or(ORDERS.STATUS.eq("b"))).groupBy(CUSTOMERS.ID, CUSTOMERS.NAME).fetch();
    }

    public void nestedJoin() {
        dsl.select(ORDERS.ID).from(ORDERS.join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID))).where(CUSTOMERS.NAME.eq("a")).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).leftJoin(CUSTOMERS.join(ORDER_LINES).on(ORDER_LINES.ID.eq(CUSTOMERS.ID))).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).fetch();
        dsl.selectFrom(ORDERS.join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID))).fetch();
    }

    public void severalTables() {
        dsl.select().from(ORDERS, CUSTOMERS).where(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).fetch();
        dsl.select().from(ORDERS).join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).fetch();
    }

    public void parts() {
        dsl.select(ORDERS).from(ORDERS).fetch();
        dsl.select(ORDERS.fields()).from(ORDERS).fetch();
        dsl.select(ORDERS.asterisk()).from(ORDERS).fetch();
        dsl.select(asterisk()).from(ORDERS).fetch();
        dsl.select(asterisk()).from(ORDERS).where(ORDERS.ID.eq(1L)).fetch();
        dsl.select(ORDERS.fields()).select(CUSTOMERS.NAME).from(ORDERS).join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).fetch();
        dsl.selectOne().fetch();
        dsl.selectOne().from(ORDERS).fetch();
        dsl.selectZero().from(ORDERS).fetch();
        dsl.selectCount().from(ORDERS).where(ORDERS.ID.gt(1L)).fetchOne(0, Integer.class);
        dsl.selectDistinct(ORDERS.STATUS, ORDERS.ID).from(ORDERS).fetch();
        dsl.select(List.of(ORDERS.ID, ORDERS.STATUS)).from(ORDERS).fetch();
    }

    public void oneOfEach() {
        dsl.select(ORDERS.STATUS).distinctOn(ORDERS.ID).from(ORDERS).fetch();
    }

    public void grouped() {
        dsl.select(ORDERS.STATUS).from(ORDERS).groupBy(ORDERS.STATUS, ORDERS.BUYER_ID).having(count().gt(1), max(ORDERS.TOTAL).lt(java.math.BigDecimal.TEN)).and(count().lt(9)).fetch();
        dsl.select(ORDERS.STATUS.as("s")).from(ORDERS).groupBy(ORDERS.STATUS.as("s")).orderBy(ORDERS.STATUS.as("s"), field(name("s")).desc(), inline(1)).fetch();
    }

    public void ordered() {
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID.asc().nullsLast(), ORDERS.STATUS.desc().nullsFirst(), ORDERS.TOTAL.sortDesc()).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.STATUS.lower().asc(), count().desc()).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(List.of(ORDERS.ID.asc())).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(1).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.STATUS.sortAsc("b", "a")).fetch();
    }

    public void orderedBy(String how) {
        SortField<?> order = how == null ? ORDERS.ID.desc() : ORDERS.STATUS.asc();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(order).fetch();
    }

    public void pages(Long from) {
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID).offset(20).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID).limit(10, 5).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID).seek(from).limit(10).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID.desc(), ORDERS.STATUS.desc()).seek(5L, "a").limit(10).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID.asc(), ORDERS.STATUS.desc()).seek(5L, "a").limit(10).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).limit(inline(1)).fetch();
    }

    public void locks() {
        dsl.select(ORDERS.ID).from(ORDERS).forUpdate().of(ORDERS).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).forUpdate().noWait().fetch();
        dsl.select(ORDERS.ID).from(ORDERS).forShare().fetch();
        dsl.select(ORDERS.ID).from(ORDERS).where(ORDERS.ID.eq(1L)).orderBy(ORDERS.ID).limit(5).forUpdate().of(ORDERS).skipLocked().fetch();
    }

    public void lockedByKey() {
        dsl.select(ORDERS.ID).from(ORDERS).forNoKeyUpdate().fetch();
    }

    public void unions() {
        dsl.select(ORDERS.ID).from(ORDERS).union(select(CUSTOMERS.ID).from(CUSTOMERS)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).unionAll(select(CUSTOMERS.ID).from(CUSTOMERS)).orderBy(field("id")).limit(5).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).unionAll(select(CUSTOMERS.ID).from(CUSTOMERS)).orderBy(ORDERS.ID.desc()).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).unionAll(select(CUSTOMERS.ID).from(CUSTOMERS)).unionAll(select(ORDER_LINES.ID).from(ORDER_LINES)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).union(select(CUSTOMERS.ID).from(CUSTOMERS)).unionAll(select(ORDER_LINES.ID).from(ORDER_LINES)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).union(select(CUSTOMERS.ID).from(CUSTOMERS).union(select(ORDER_LINES.ID).from(ORDER_LINES))).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).except(select(CUSTOMERS.ID).from(CUSTOMERS)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).intersect(select(CUSTOMERS.ID).from(CUSTOMERS)).fetch();
        dsl.select(ORDERS.ID).from(ORDERS).orderBy(ORDERS.ID).limit(3).union(select(CUSTOMERS.ID).from(CUSTOMERS).orderBy(CUSTOMERS.ID).limit(3)).fetch();
    }

    public void ofUnion() {
        var all = select(ORDERS.ID).from(ORDERS).unionAll(select(CUSTOMERS.ID).from(CUSTOMERS)).asTable("u");
        dsl.select(count()).from(all).fetch();
        dsl.fetchCount(select(ORDERS.ID).from(ORDERS).union(select(CUSTOMERS.ID).from(CUSTOMERS)));
    }

    public void derived() {
        var latest = select(ORDERS.BUYER_ID, max(ORDERS.ID).as("last")).from(ORDERS).groupBy(ORDERS.BUYER_ID).asTable("latest");
        dsl.select(CUSTOMERS.NAME, latest.field("last")).from(CUSTOMERS).join(latest).on(latest.field(ORDERS.BUYER_ID).eq(CUSTOMERS.ID)).where(latest.field("last", Long.class).gt(5L)).fetch();
        dsl.select().from(latest).fetch();
        dsl.selectFrom(latest).fetch();
        dsl.select(latest.fields()).from(latest).fetch();
    }

    public void derivedWithoutName() {
        dsl.selectFrom(select(ORDERS.ID).from(ORDERS)).fetch();
        dsl.select(count()).from(select(ORDERS.ID).from(ORDERS).asTable()).fetch();
    }

    public void renamedColumns() {
        var t = select(ORDERS.ID, ORDERS.STATUS).from(ORDERS).asTable("t", "a", "b");
        dsl.select(t.field("a"), t.field("b")).from(t).fetch();
    }

    public void ofNames() {
        var t = table(name("other")).as("x");
        dsl.select(field(name("x", "id"))).from(t).fetch();
        dsl.select(field(name("id"), Long.class)).from(table(name("app", "other"))).fetch();
        dsl.select().from(table(name("other"))).fetch();
        dsl.selectFrom(table("other")).fetch();
        dsl.select(field("x.id", Long.class)).from(table("other").as("x")).where(field("x.id", Long.class).eq(1L)).fetch();
    }

    public void lateralOne() {
        var last = lateral(select(ORDERS.ID).from(ORDERS).where(ORDERS.BUYER_ID.eq(CUSTOMERS.ID)).orderBy(ORDERS.ID.desc()).limit(1)).as("last");
        dsl.select(CUSTOMERS.ID, last.field(ORDERS.ID)).from(CUSTOMERS).crossJoin(last).fetch();
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS, last).fetch();
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS).leftJoin(last).on(DSL.trueCondition()).fetch();
    }

    public void with() {
        var big = name("big").as(select(ORDERS.ID, ORDERS.BUYER_ID).from(ORDERS).where(ORDERS.TOTAL.gt(java.math.BigDecimal.TEN)));
        dsl.with(big).select(big.field(ORDERS.ID)).from(big).fetch();
        dsl.with(big).selectFrom(big).fetch();
        dsl.with("few").as(select(ORDERS.ID).from(ORDERS).limit(3)).select().from(table(name("few"))).fetch();
        dsl.with("few", "a").as(select(ORDERS.ID).from(ORDERS)).with(big).select(field(name("few", "a"))).from(name("few")).fetch();
    }

    public void withRecursive() {
        dsl.withRecursive("tree").as(select(ORDERS.ID).from(ORDERS).where(ORDERS.ID.eq(1L)).unionAll(select(ORDERS.ID).from(ORDERS).join(table(name("tree"))).on(field(name("tree", "id"), Long.class).eq(ORDERS.BUYER_ID)))).selectFrom(name("tree")).fetch();
    }

    public void scalar() {
        dsl.select(CUSTOMERS.ID, field(selectCount().from(ORDERS).where(ORDERS.BUYER_ID.eq(CUSTOMERS.ID)))).from(CUSTOMERS).fetch();
        dsl.select(CUSTOMERS.ID, field(selectCount().from(ORDERS)).as("n")).from(CUSTOMERS).fetch();
        dsl.select(CUSTOMERS.ID, selectCount().from(ORDERS).asField("n")).from(CUSTOMERS).fetch();
        dsl.select(CUSTOMERS.ID, select(max(ORDERS.ID)).from(ORDERS).asField()).from(CUSTOMERS).fetch();
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS).where(CUSTOMERS.ID.eq(select(max(ORDERS.BUYER_ID)).from(ORDERS))).fetch();
    }

    public void subqueries() {
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS).where(exists(selectOne().from(ORDERS))).andNotExists(selectOne().from(ORDERS).where(ORDERS.ID.eq(1L))).fetch();
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS).where(CUSTOMERS.ID.notIn(selectDistinct(ORDERS.BUYER_ID).from(ORDERS))).fetch();
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS).whereNotExists(selectFrom(ORDERS)).fetch();
        dsl.select(CUSTOMERS.ID).from(CUSTOMERS).where(CUSTOMERS.ID.in(select(ORDERS.BUYER_ID).from(ORDERS).limit(3))).fetch();
    }

    public void windows() {
        dsl.select(ORDERS.ID, rowNumber().over(partitionBy(ORDERS.BUYER_ID).orderBy(ORDERS.ID.desc())).as("n")).from(ORDERS).fetch();
        dsl.select(count().over(), DSL.sum(ORDERS.TOTAL).over().partitionBy(ORDERS.BUYER_ID).orderBy(ORDERS.ID).rowsUnboundedPreceding()).from(ORDERS).fetch();
        dsl.select(DSL.rank().over(DSL.orderBy(ORDERS.ID)), DSL.denseRank().over().orderBy(ORDERS.ID), DSL.lag(ORDERS.ID).over(DSL.orderBy(ORDERS.ID)), DSL.lead(ORDERS.ID, 2).over(DSL.orderBy(ORDERS.ID)), DSL.firstValue(ORDERS.ID).over(partitionBy(ORDERS.STATUS).orderBy(ORDERS.ID))).from(ORDERS).fetch();
    }

    public void built(String status, Long buyer) {
        SelectQuery<Record> query = dsl.selectQuery();
        query.addSelect(ORDERS.ID, ORDERS.STATUS);
        query.addFrom(ORDERS);
        if (status != null) {
            query.addConditions(ORDERS.STATUS.eq(status));
        }
        if (buyer != null) {
            query.addJoin(CUSTOMERS, CUSTOMERS.ID.eq(ORDERS.BUYER_ID));
            query.addConditions(CUSTOMERS.ID.eq(buyer), CUSTOMERS.ACTIVE.eq(true));
        }
        query.addOrderBy(ORDERS.ID.desc());
        query.addLimit(10);
        query.addOffset(5);
        query.fetch();
    }

    public void changedLater(String status, Long buyer) {
        SelectConditionStep<?> query = dsl.select(ORDERS.ID).from(ORDERS).where(ORDERS.ID.gt(0L));
        if (status != null) {
            query.and(ORDERS.STATUS.eq(status));
        }
        if (buyer != null) {
            query = query.or(ORDERS.BUYER_ID.eq(buyer));
        }
        query.orderBy(ORDERS.ID).fetch();
    }

    public void twoAliases() {
        Orders a = ORDERS.as("a");
        Orders b = ORDERS.as("b");
        dsl.select(a.ID, b.ID).from(a).join(b).on(a.BUYER_ID.eq(b.BUYER_ID)).where(a.ID.lt(b.ID)).fetch();
        dsl.selectFrom(a).where(a.ID.eq(1L)).fetch();
        dsl.select(ORDERS.as("c").field(ORDERS.ID)).from(ORDERS.as("c")).fetch();
    }

    public void short_() {
        dsl.fetch(ORDERS);
        dsl.fetchCount(ORDERS);
        dsl.fetchExists(ORDERS);
        dsl.fetchExists(selectFrom(ORDERS).where(ORDERS.ID.eq(1L)));
        dsl.fetchAny(ORDERS);
        dsl.fetchAny(ORDERS, ORDERS.ID.eq(1L));
        dsl.fetchOptional(ORDERS, ORDERS.ID.eq(1L), ORDERS.STATUS.eq("a"));
        dsl.fetchValue(ORDERS.STATUS, ORDERS.ID.eq(1L));
        dsl.fetchValue(select(ORDERS.ID).from(ORDERS));
        dsl.fetchCount(selectOne().from(ORDERS));
        dsl.fetchCount(select(ORDERS.ID, CUSTOMERS.ID).from(ORDERS).crossJoin(CUSTOMERS));
        dsl.fetchValue(val(1));
        dsl.fetchExists(ORDERS.join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)), CUSTOMERS.ID.eq(1L));
    }

    public void typed() {
        dsl.select(field("total * 2", SQLDataType.NUMERIC).as("double"), field("coalesce({0}, {1})", String.class, ORDERS.STATUS, val("none"))).from(ORDERS).fetch();
    }
}

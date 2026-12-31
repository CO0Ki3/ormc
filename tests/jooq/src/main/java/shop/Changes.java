package shop;

import static org.jooq.impl.DSL.*;
import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;
import static shop.Tables.ORDER_LINES;

import java.math.BigDecimal;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.jooq.DSLContext;
import org.jooq.Field;
import org.jooq.InsertValuesStep2;
import org.jooq.UpdateQuery;
import org.jooq.UpdateSetMoreStep;
import org.jooq.impl.DSL;
import shop.tables.records.CustomersRecord;
import shop.tables.records.OrdersRecord;

/** Inserts, updates and deletes. */
public class Changes {
    private final DSLContext dsl;

    public Changes(DSLContext dsl) {
        this.dsl = dsl;
    }

    public void inserts(Long buyer) {
        dsl.insertInto(ORDERS).values(1L, buyer, "a", BigDecimal.ONE, null).execute();
        dsl.insertInto(ORDERS).defaultValues().execute();
        dsl.insertInto(ORDERS, ORDERS.BUYER_ID, ORDERS.STATUS).values(val(buyer), lower(val("A"))).execute();
        dsl.insertInto(ORDERS).set(ORDERS.BUYER_ID, buyer).set(ORDERS.TOTAL, select(max(ORDERS.TOTAL)).from(ORDERS)).execute();
        dsl.insertInto(ORDERS).set(ORDERS.BUYER_ID, buyer).setNull(ORDERS.PLACED_AT).execute();
        dsl.insertInto(ORDERS).set(ORDERS.BUYER_ID, buyer).newRecord().set(ORDERS.BUYER_ID, 2L).execute();
        dsl.insertInto(ORDERS).columns(List.of(ORDERS.BUYER_ID, ORDERS.STATUS)).values(List.of(5L, "a")).execute();
    }

    public void insertMap(Long buyer) {
        Map<Field<?>, Object> values = new LinkedHashMap<>();
        values.put(ORDERS.BUYER_ID, buyer);
        values.put(ORDERS.STATUS, "a");
        dsl.insertInto(ORDERS).set(values).execute();
        dsl.update(ORDERS).set(values).where(ORDERS.ID.eq(1L)).execute();
        dsl.insertInto(CUSTOMERS).set(Map.of(CUSTOMERS.NAME, "a")).execute();
    }

    public void insertMany(List<Long> buyers) {
        InsertValuesStep2<OrdersRecord, Long, String> insert = dsl.insertInto(ORDERS, ORDERS.BUYER_ID, ORDERS.STATUS);
        for (Long buyer : buyers) {
            insert = insert.values(buyer, "a");
        }
        insert.execute();
    }

    public void insertRows(List<Long> buyers) {
        dsl.insertInto(ORDERS, ORDERS.BUYER_ID, ORDERS.STATUS).valuesOfRows(buyers.stream().map(b -> row(b, "a")).toList()).execute();
    }

    public void insertSelects() {
        dsl.insertInto(CUSTOMERS).select(selectFrom(CUSTOMERS)).execute();
        dsl.insertInto(CUSTOMERS).columns(CUSTOMERS.NAME, CUSTOMERS.EMAIL).select(select(CUSTOMERS.NAME, val("a")).from(CUSTOMERS).where(CUSTOMERS.ID.eq(1L))).onConflictDoNothing().execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.NAME).select(select(val("a")).whereNotExists(selectOne().from(CUSTOMERS))).execute();
    }

    public void conflicts() {
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict(CUSTOMERS.ID).doNothing().execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict().doNothing().execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict(CUSTOMERS.ID, CUSTOMERS.NAME).doUpdate().set(CUSTOMERS.NAME, excluded(CUSTOMERS.NAME)).execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict(CUSTOMERS.ID).doUpdate().set(CUSTOMERS.NAME, excluded(CUSTOMERS.NAME)).set(CUSTOMERS.EMAIL, excluded(CUSTOMERS.EMAIL)).set(CUSTOMERS.ID, CUSTOMERS.ID.plus(1)).execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict(CUSTOMERS.ID).doUpdate().set(CUSTOMERS.NAME, "b").where(CUSTOMERS.ACTIVE.isTrue()).execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onDuplicateKeyUpdate().set(CUSTOMERS.NAME, coalesce(excluded(CUSTOMERS.NAME), CUSTOMERS.NAME)).execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict(CUSTOMERS.ID).doUpdate().setAllToExcluded().execute();
        dsl.insertInto(CUSTOMERS, CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").onConflict(CUSTOMERS.EMAIL).where(CUSTOMERS.ACTIVE.isTrue()).doNothing().execute();
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, 1L).onDuplicateKeyUpdate().set(CUSTOMERS.NAME, "b").set(CUSTOMERS.EMAIL, (String) null).execute();
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, 1L).onConflictOnConstraint(name("customers_key")).doNothing().execute();
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, 1L).onConflict(CUSTOMERS.ID).doUpdate().set(Map.of(CUSTOMERS.NAME, "z")).returning(CUSTOMERS.ID).fetchOne();
    }

    public void returned() {
        dsl.insertInto(ORDERS).set(ORDERS.STATUS, "a").returningResult(ORDERS.ID).fetchOne();
        dsl.insertInto(ORDERS).set(ORDERS.STATUS, "a").returningResult(ORDERS.ID, ORDERS.STATUS.as("s")).fetchOne();
        dsl.insertInto(ORDERS).set(ORDERS.STATUS, "a").returning(ORDERS.fields()).fetchOne();
        dsl.insertInto(ORDERS).set(ORDERS.STATUS, "a").returning(asterisk()).fetchOne();
        dsl.insertInto(ORDERS).set(ORDERS.STATUS, "a").returning(ORDERS.ID).execute();
    }

    public void returnedByUpdate() {
        dsl.update(ORDERS).set(ORDERS.STATUS, "a").where(ORDERS.ID.eq(1L)).returning().fetchOne();
        dsl.update(ORDERS).set(ORDERS.STATUS, "a").where(ORDERS.ID.eq(1L)).returning(ORDERS.ID, ORDERS.STATUS).fetch();
        dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(1L)).returning(ORDERS.ID).fetchOne();
        dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(1L)).returningResult(ORDERS.ID).fetch();
    }

    public void updates(String status) {
        dsl.update(ORDERS).set(ORDERS.STATUS, status).execute();
        dsl.update(ORDERS).set(ORDERS.STATUS, ORDERS.STATUS.concat("x")).set(ORDERS.STATUS, "last").where(ORDERS.ID.in(1L, 2L)).and(ORDERS.STATUS.ne("b")).execute();
        dsl.update(ORDERS).set(ORDERS.TOTAL, select(sum(ORDER_LINES.QUANTITY)).from(ORDER_LINES).where(ORDER_LINES.ORDER_ID.eq(ORDERS.ID))).where(ORDERS.ID.eq(1L)).execute();
        dsl.update(ORDERS).set(row(ORDERS.STATUS, ORDERS.TOTAL), row("a", BigDecimal.ONE)).where(ORDERS.ID.eq(1L)).execute();
        dsl.update(ORDERS).set(ORDERS.STATUS, when(ORDERS.ID.eq(1L), "a").otherwise(ORDERS.STATUS)).where(exists(selectOne().from(CUSTOMERS).where(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)))).execute();
        dsl.update(ORDERS).set(ORDERS.STATUS, "a").where(ORDERS.ID.eq(select(max(ORDERS.ID)).from(ORDERS))).execute();
        dsl.update(ORDERS).set(ORDERS.STATUS, "a").where(ORDERS.ID.in(select(ORDERS.ID).from(ORDERS).where(ORDERS.STATUS.eq("b")).limit(5).forUpdate().skipLocked())).execute();
        var o = ORDERS.as("o");
        dsl.update(o).set(o.STATUS, "a").where(o.ID.eq(1L)).execute();
    }

    public void updateJoined() {
        dsl.update(ORDERS).set(ORDERS.STATUS, CUSTOMERS.NAME).from(CUSTOMERS).where(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).execute();
    }

    public void updatePart(String status, Long buyer) {
        UpdateSetMoreStep<OrdersRecord> update = dsl.update(ORDERS).set(ORDERS.TOTAL, BigDecimal.ONE);
        if (status != null) {
            update = update.set(ORDERS.STATUS, status);
        }
        if (buyer != null) {
            update.set(ORDERS.BUYER_ID, buyer);
        }
        update.where(ORDERS.ID.eq(1L)).execute();
    }

    public void updateQuery(String status) {
        UpdateQuery<OrdersRecord> update = dsl.updateQuery(ORDERS);
        update.addValue(ORDERS.TOTAL, BigDecimal.ONE);
        if (status != null) {
            update.addValue(ORDERS.STATUS, status);
        }
        update.addConditions(ORDERS.ID.eq(1L));
        update.execute();
        var insert = dsl.insertQuery(ORDERS);
        insert.addValue(ORDERS.STATUS, "a");
        insert.newRecord();
        insert.addValue(ORDERS.STATUS, "b");
        insert.execute();
        var delete = dsl.deleteQuery(ORDERS);
        delete.addConditions(ORDERS.ID.eq(1L));
        delete.execute();
    }

    public void deletes(List<Long> ids) {
        dsl.deleteFrom(ORDERS).where(ORDERS.ID.in(ids)).execute();
        dsl.deleteFrom(ORDERS).where(ORDERS.ID.in(select(ORDERS.ID).from(ORDERS))).execute();
        dsl.deleteFrom(ORDERS).where(ORDERS.BUYER_ID.in(select(CUSTOMERS.ID).from(CUSTOMERS))).execute();
        dsl.deleteFrom(ORDERS).where(notExists(selectOne().from(ORDERS.as("x")))).execute();
        dsl.delete(ORDERS).where(ORDERS.STATUS.eq("a")).or(ORDERS.ID.isNull()).execute();
        dsl.deleteFrom(ORDERS).orderBy(ORDERS.ID).limit(5).execute();
        var o = ORDERS.as("o");
        dsl.deleteFrom(o).where(o.ID.eq(1L)).execute();
    }

    public void deleteJoined() {
        dsl.deleteFrom(ORDERS).using(CUSTOMERS).where(CUSTOMERS.ID.eq(ORDERS.BUYER_ID)).execute();
    }

    public void truncated() {
        dsl.truncate(ORDERS).execute();
        dsl.truncateTable(ORDERS).execute();
    }

    public void truncatedWithAll() {
        dsl.truncate(ORDERS).cascade().execute();
        dsl.truncate(ORDERS).restartIdentity().cascade().execute();
    }

    public void ofRecord() {
        CustomersRecord customer = new CustomersRecord();
        customer.setName("a");
        customer.setEmail(null);
        dsl.insertInto(CUSTOMERS).set(customer).execute();
        dsl.insertInto(CUSTOMERS).set(customer).onConflict(CUSTOMERS.ID).doUpdate().set(customer).execute();
        dsl.insertInto(CUSTOMERS).set(customer).onDuplicateKeyUpdate().set(customer).execute();
        dsl.update(CUSTOMERS).set(customer).where(CUSTOMERS.ID.eq(1L)).execute();
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.NAME, "a").set(CUSTOMERS.EMAIL, customer.getEmail()).execute();
    }

    public void byNames(Long id) {
        dsl.insertInto(table("log")).columns(field("a"), field("b")).values(id, "x").execute();
        dsl.insertInto(table(name("log")), field(name("a")), field(name("b"), String.class)).values(id, "x").execute();
        dsl.update(table("log")).set(field("a"), id).where(field("b").eq("x")).execute();
        dsl.update(table(name("log"))).set(field(name("a")), (Object) id).where(field(name("b")).isNull()).execute();
        dsl.deleteFrom(table("log")).where(field("a", Long.class).lt(id)).execute();
        dsl.insertInto(table("log")).set(field("a"), id).set(Map.of(field("b"), "x")).execute();
        dsl.insertInto(table("log")).columns(field("a"), field("b")).values(id, "x").onConflict(field("a")).doUpdate().set(field("b"), "y").execute();
        dsl.insertInto(table(name("log"))).set(field(name("log", "a")), id).onConflictDoNothing().execute();
    }

    public void withoutField(String status) {
        var value = status != null ? val(status) : noField(ORDERS.STATUS);
        dsl.update(ORDERS).set(ORDERS.STATUS, value).set(ORDERS.BUYER_ID, 1L).where(ORDERS.ID.eq(1L)).execute();
        dsl.update(ORDERS).set(ORDERS.STATUS, value).where(ORDERS.ID.eq(1L)).execute();
        dsl.insertInto(ORDERS).set(ORDERS.STATUS, value).set(ORDERS.BUYER_ID, 1L).execute();
        dsl.insertInto(ORDERS, ORDERS.ID, ORDERS.STATUS).values(val(1L), value).onConflict(ORDERS.ID).doUpdate().set(ORDERS.STATUS, value).set(ORDERS.BUYER_ID, 2L).execute();
    }

    public void merged() {
        dsl.mergeInto(CUSTOMERS).using(selectOne()).on(CUSTOMERS.ID.eq(1L)).whenMatchedThenUpdate().set(CUSTOMERS.NAME, "a").whenNotMatchedThenInsert(CUSTOMERS.ID, CUSTOMERS.NAME).values(1L, "a").execute();
    }
}

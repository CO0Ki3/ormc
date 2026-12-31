package shop;

import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;

import java.math.BigDecimal;
import java.util.List;
import org.jooq.DSLContext;
import org.jooq.impl.DSL;
import shop.tables.records.OrdersRecord;

public class Writes {
    private final DSLContext dsl;

    public Writes(DSLContext dsl) {
        this.dsl = dsl;
    }

    public void insertValues(Long buyer) {
        dsl.insertInto(ORDERS, ORDERS.BUYER_ID, ORDERS.STATUS).values(buyer, "new").execute();
    }

    public void insertSet(Long buyer) {
        dsl.insertInto(ORDERS).set(ORDERS.BUYER_ID, buyer).set(ORDERS.STATUS, "new").execute();
    }

    public void insertColumns(Long buyer) {
        dsl.insertInto(ORDERS).columns(ORDERS.BUYER_ID, ORDERS.STATUS).values(buyer, "a").values(buyer, "b").execute();
    }

    public Object insertReturning(Long buyer) {
        return dsl.insertInto(ORDERS).set(ORDERS.BUYER_ID, buyer).returning(ORDERS.ID).fetchOne();
    }

    public Object insertReturningAll(Long buyer) {
        return dsl.insertInto(ORDERS).set(ORDERS.BUYER_ID, buyer).returning().fetchOne();
    }

    public void ignore(Long id) {
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, id).set(CUSTOMERS.NAME, "a").onConflictDoNothing().execute();
    }

    public void ignoreOnKey(Long id) {
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, id).onDuplicateKeyIgnore().execute();
    }

    public void upsert(Long id) {
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, id).set(CUSTOMERS.NAME, "a").onConflict(CUSTOMERS.ID).doUpdate().set(CUSTOMERS.NAME, "b").execute();
    }

    public void upsertOnKey(Long id) {
        dsl.insertInto(CUSTOMERS).set(CUSTOMERS.ID, id).onDuplicateKeyUpdate().set(CUSTOMERS.NAME, "b").execute();
    }

    public void update(Long id) {
        dsl.update(ORDERS).set(ORDERS.STATUS, "paid").set(ORDERS.TOTAL, ORDERS.TOTAL.plus(BigDecimal.ONE)).where(ORDERS.ID.eq(id)).execute();
    }

    public void updateNull(Long id) {
        dsl.update(ORDERS).setNull(ORDERS.PLACED_AT).where(ORDERS.ID.eq(id)).execute();
    }

    public void delete(Long id) {
        dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute();
    }

    public void deleteAll() {
        dsl.delete(ORDERS).execute();
    }

    public void store() {
        OrdersRecord order = dsl.newRecord(ORDERS);
        order.setStatus("new");
        order.setBuyerId(1L);
        order.store();
    }

    public void executeInsert() {
        OrdersRecord order = new OrdersRecord();
        order.setStatus("new");
        dsl.executeInsert(order);
    }

    public void insertSelect() {
        dsl.insertInto(CUSTOMERS, CUSTOMERS.NAME).select(DSL.select(ORDERS.STATUS).from(ORDERS)).execute();
    }

    public void inTransaction(Long id) {
        dsl.transaction(c -> DSL.using(c).deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute());
    }

    public void batch(List<Long> ids) {
        dsl.batch(ids.stream().map(id -> dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id))).toList()).execute();
    }

    public void text(Long id) {
        dsl.execute("delete from orders where id = ?", id);
        dsl.query("update orders set status = {0} where id = {1}", DSL.val("a"), ORDERS.ID).execute();
    }
}

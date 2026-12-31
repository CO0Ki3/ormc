package shop;

import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;

import java.util.List;
import org.jooq.DSLContext;
import org.jooq.impl.DSL;
import shop.tables.records.CustomersRecord;
import shop.tables.records.OrdersRecord;

/** Records that write themselves. */
public class Records {
    private final DSLContext dsl;

    public Records(DSLContext dsl) {
        this.dsl = dsl;
    }

    public static class Customer {
        private String name;
        private String email;

        public Customer(String name, String email) {
            this.name = name;
            this.email = email;
        }

        public String getName() {
            return name;
        }

        public String getEmail() {
            return email;
        }
    }

    public void inserted() {
        CustomersRecord customer = dsl.newRecord(CUSTOMERS);
        customer.setName("a");
        customer.insert();
        customer.setEmail("b");
        customer.store();
        customer.update();
    }

    public void insertedWithId() {
        CustomersRecord customer = dsl.newRecord(CUSTOMERS);
        customer.setId(5L);
        customer.set(CUSTOMERS.NAME, "a");
        customer.store();
    }

    public void insertedWithNothing() {
        dsl.newRecord(CUSTOMERS).insert();
    }

    public void updated() {
        CustomersRecord customer = dsl.newRecord(CUSTOMERS);
        customer.setId(5L);
        customer.setName("a");
        customer.update();
        CustomersRecord other = dsl.newRecord(CUSTOMERS);
        other.setId(5L);
        other.delete();
        other.refresh();
    }

    public void merged() {
        CustomersRecord customer = dsl.newRecord(CUSTOMERS);
        customer.setId(5L);
        customer.setName("a");
        customer.merge();
    }

    public void ofObject() {
        dsl.newRecord(CUSTOMERS, new Customer("a", null)).store();
        dsl.newRecord(CUSTOMERS, new Customer(null, "b")).insert();
        CustomersRecord customer = dsl.newRecord(CUSTOMERS);
        customer.from(new Customer("a", "b"));
        customer.store();
    }

    public void executed() {
        CustomersRecord customer = new CustomersRecord();
        customer.setId(5L);
        customer.setName("a");
        dsl.executeInsert(customer);
        dsl.executeUpdate(customer);
        dsl.executeUpdate(customer, CUSTOMERS.NAME.eq("x"));
        dsl.executeDelete(customer);
        dsl.executeDelete(customer, CUSTOMERS.NAME.eq("x"));
    }

    public void batches() {
        OrdersRecord a = new OrdersRecord();
        a.setStatus("a");
        OrdersRecord b = new OrdersRecord();
        b.setStatus("b");
        dsl.batchInsert(a, b).execute();
        dsl.batchInsert(List.of(a, b)).execute();
        OrdersRecord c = new OrdersRecord();
        c.setId(1L);
        c.setStatus("a");
        dsl.batchUpdate(c).execute();
        dsl.batchStore(List.of(a)).execute();
        dsl.batchDelete(c).execute();
    }

    public void batchOfQueries() {
        dsl.batch(dsl.deleteFrom(ORDERS), dsl.deleteFrom(CUSTOMERS)).execute();
        dsl.batch(dsl.insertInto(ORDERS, ORDERS.BUYER_ID, ORDERS.STATUS).values((Long) null, null)).bind(1L, "a").bind(2L, "b").execute();
        dsl.batch("delete from a", "delete from b").execute();
        dsl.batch("delete from a where id = ?").bind(1).bind(2).execute();
        dsl.batch(dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(1L))).execute();
    }

    public void nested(Long id) {
        dsl.transaction(outer -> {
            outer.dsl().deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute();
            DSL.using(outer).transaction(inner -> DSL.using(inner).deleteFrom(CUSTOMERS).execute());
        });
        dsl.transactionResult(c -> c.dsl().selectOne().fetchOne());
    }

    public void taken(String known) {
        var order = dsl.newRecord(ORDERS);
        order.setStatus("new");
        order.setBuyerId(1L);
        order.setId(5L);
        order.reset(ORDERS.ID);
        order.insert();
        var other = dsl.newRecord(ORDERS);
        other.setStatus("new");
        other.setBuyerId(1L);
        if (known != null) {
            other.reset(ORDERS.BUYER_ID);
        }
        other.insert();
        var last = dsl.newRecord(ORDERS);
        last.setStatus("new");
        last.reset();
        last.setBuyerId(2L);
        last.insert();
        var marked = dsl.newRecord(ORDERS);
        marked.setStatus("new");
        marked.setBuyerId(1L);
        marked.changed(ORDERS.STATUS, false);
        marked.insert();
    }
}

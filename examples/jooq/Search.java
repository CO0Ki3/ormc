package shop;

import static org.jooq.impl.DSL.noCondition;
import static shop.db.Tables.CUSTOMERS;
import static shop.db.Tables.ORDERS;

import java.time.LocalDateTime;
import java.util.List;
import org.jooq.Condition;
import org.jooq.DSLContext;
import org.jooq.Record;

public class Search {
    private final DSLContext dsl;

    public Search(DSLContext dsl) {
        this.dsl = dsl;
    }

    public List<Record> find(String email, String status) {
        Condition condition = noCondition();
        if (email != null) {
            condition = condition.and(CUSTOMERS.EMAIL.eq(email));
        }
        if (status != null) {
            condition = condition.and(ORDERS.STATUS.eq(status));
        }
        return dsl.select(ORDERS.ID, ORDERS.STATUS)
                .from(ORDERS)
                .join(CUSTOMERS).on(CUSTOMERS.ID.eq(ORDERS.BUYER_ID))
                .where(condition)
                .orderBy(ORDERS.PLACED_AT.desc())
                .limit(20)
                .fetch();
    }

    public void place(long buyer) {
        var order = dsl.newRecord(ORDERS);
        order.setBuyerId(buyer);
        order.setStatus("new");
        order.setPlacedAt(LocalDateTime.now());
        order.store();
    }
}

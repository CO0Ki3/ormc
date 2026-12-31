package shop.tables.records;

import org.jooq.impl.UpdatableRecordImpl;
import shop.tables.Orders;

public class OrdersRecord extends UpdatableRecordImpl<OrdersRecord> {
    public void setId(Long value) {
        set(0, value);
    }

    public Long getId() {
        return (Long) get(0);
    }

    public void setBuyerId(Long value) {
        set(1, value);
    }

    public Long getBuyerId() {
        return (Long) get(1);
    }

    public void setStatus(String value) {
        set(2, value);
    }

    public String getStatus() {
        return (String) get(2);
    }

    public void setTotal(java.math.BigDecimal value) {
        set(3, value);
    }

    public java.math.BigDecimal getTotal() {
        return (java.math.BigDecimal) get(3);
    }

    public void setPlacedAt(java.time.LocalDateTime value) {
        set(4, value);
    }

    public java.time.LocalDateTime getPlacedAt() {
        return (java.time.LocalDateTime) get(4);
    }

    public OrdersRecord() {
        super(Orders.ORDERS);
    }
}

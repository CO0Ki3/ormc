package shop.tables.records;

import org.jooq.impl.UpdatableRecordImpl;
import shop.tables.OrderLines;

public class OrderLinesRecord extends UpdatableRecordImpl<OrderLinesRecord> {
    public void setId(Long value) {
        set(0, value);
    }

    public Long getId() {
        return (Long) get(0);
    }

    public void setOrderId(Long value) {
        set(1, value);
    }

    public Long getOrderId() {
        return (Long) get(1);
    }

    public void setSku(String value) {
        set(2, value);
    }

    public String getSku() {
        return (String) get(2);
    }

    public void setQuantity(Integer value) {
        set(3, value);
    }

    public Integer getQuantity() {
        return (Integer) get(3);
    }

    public OrderLinesRecord() {
        super(OrderLines.ORDER_LINES);
    }
}

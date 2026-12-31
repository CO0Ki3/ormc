package shop.tables.records;

import org.jooq.impl.UpdatableRecordImpl;
import shop.tables.Customers;

public class CustomersRecord extends UpdatableRecordImpl<CustomersRecord> {
    public void setId(Long value) {
        set(0, value);
    }

    public Long getId() {
        return (Long) get(0);
    }

    public void setName(String value) {
        set(1, value);
    }

    public String getName() {
        return (String) get(1);
    }

    public void setEmail(String value) {
        set(2, value);
    }

    public String getEmail() {
        return (String) get(2);
    }

    public void setActive(Boolean value) {
        set(3, value);
    }

    public Boolean getActive() {
        return (Boolean) get(3);
    }

    public CustomersRecord() {
        super(Customers.CUSTOMERS);
    }
}

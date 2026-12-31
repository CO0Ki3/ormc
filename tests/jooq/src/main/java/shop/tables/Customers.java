package shop.tables;

import org.jooq.Field;
import org.jooq.Identity;
import org.jooq.Name;
import org.jooq.Record;
import org.jooq.Table;
import org.jooq.TableField;
import org.jooq.TableOptions;
import org.jooq.UniqueKey;
import org.jooq.impl.DSL;
import org.jooq.impl.Internal;
import org.jooq.impl.SQLDataType;
import org.jooq.impl.TableImpl;
import shop.tables.records.CustomersRecord;

public class Customers extends TableImpl<CustomersRecord> {
    public static final Customers CUSTOMERS = new Customers();

    @Override
    public Class<CustomersRecord> getRecordType() {
        return CustomersRecord.class;
    }

    public final TableField<CustomersRecord, Long> ID = createField(DSL.name("id"), SQLDataType.BIGINT.nullable(false).identity(true), this, "");

    public final TableField<CustomersRecord, String> NAME = createField(DSL.name("name"), SQLDataType.VARCHAR(100).nullable(false), this, "");

    public final TableField<CustomersRecord, String> EMAIL = createField(DSL.name("email"), SQLDataType.VARCHAR(200), this, "");

    public final TableField<CustomersRecord, Boolean> ACTIVE = createField(DSL.name("active"), SQLDataType.BOOLEAN.nullable(false), this, "");

    private Customers(Name alias, Table<CustomersRecord> aliased) {
        super(alias, null, aliased, null, DSL.comment(""), TableOptions.table());
    }

    public Customers() {
        this(DSL.name("customers"), null);
    }

    @Override
    public Identity<CustomersRecord, Long> getIdentity() {
        return (Identity<CustomersRecord, Long>) super.getIdentity();
    }

    @Override
    public UniqueKey<CustomersRecord> getPrimaryKey() {
        return Internal.createUniqueKey(Customers.CUSTOMERS, DSL.name("PRIMARY"), new TableField[] { Customers.CUSTOMERS.ID }, true);
    }

    @Override
    public Customers as(String alias) {
        return new Customers(DSL.name(alias), this);
    }
}

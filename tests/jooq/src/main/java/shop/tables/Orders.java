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
import shop.tables.records.OrdersRecord;

public class Orders extends TableImpl<OrdersRecord> {
    public static final Orders ORDERS = new Orders();

    @Override
    public Class<OrdersRecord> getRecordType() {
        return OrdersRecord.class;
    }

    public final TableField<OrdersRecord, Long> ID = createField(DSL.name("id"), SQLDataType.BIGINT.nullable(false).identity(true), this, "");

    public final TableField<OrdersRecord, Long> BUYER_ID = createField(DSL.name("buyer_id"), SQLDataType.BIGINT.nullable(false), this, "");

    public final TableField<OrdersRecord, String> STATUS = createField(DSL.name("status"), SQLDataType.VARCHAR(20).nullable(false), this, "");

    public final TableField<OrdersRecord, java.math.BigDecimal> TOTAL = createField(DSL.name("total"), SQLDataType.DECIMAL(10, 2).nullable(false), this, "");

    public final TableField<OrdersRecord, java.time.LocalDateTime> PLACED_AT = createField(DSL.name("placed_at"), SQLDataType.LOCALDATETIME(6), this, "");

    private Orders(Name alias, Table<OrdersRecord> aliased) {
        super(alias, null, aliased, null, DSL.comment(""), TableOptions.table());
    }

    public Orders() {
        this(DSL.name("orders"), null);
    }

    @Override
    public Identity<OrdersRecord, Long> getIdentity() {
        return (Identity<OrdersRecord, Long>) super.getIdentity();
    }

    @Override
    public UniqueKey<OrdersRecord> getPrimaryKey() {
        return Internal.createUniqueKey(Orders.ORDERS, DSL.name("PRIMARY"), new TableField[] { Orders.ORDERS.ID }, true);
    }

    @Override
    public Orders as(String alias) {
        return new Orders(DSL.name(alias), this);
    }
}

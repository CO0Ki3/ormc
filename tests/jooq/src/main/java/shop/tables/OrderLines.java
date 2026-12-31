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
import shop.tables.records.OrderLinesRecord;

public class OrderLines extends TableImpl<OrderLinesRecord> {
    public static final OrderLines ORDER_LINES = new OrderLines();

    @Override
    public Class<OrderLinesRecord> getRecordType() {
        return OrderLinesRecord.class;
    }

    public final TableField<OrderLinesRecord, Long> ID = createField(DSL.name("id"), SQLDataType.BIGINT.nullable(false).identity(true), this, "");

    public final TableField<OrderLinesRecord, Long> ORDER_ID = createField(DSL.name("order_id"), SQLDataType.BIGINT.nullable(false), this, "");

    public final TableField<OrderLinesRecord, String> SKU = createField(DSL.name("sku"), SQLDataType.VARCHAR(40).nullable(false), this, "");

    public final TableField<OrderLinesRecord, Integer> QUANTITY = createField(DSL.name("quantity"), SQLDataType.INTEGER.nullable(false), this, "");

    private OrderLines(Name alias, Table<OrderLinesRecord> aliased) {
        super(alias, null, aliased, null, DSL.comment(""), TableOptions.table());
    }

    public OrderLines() {
        this(DSL.name("order_lines"), null);
    }

    @Override
    public Identity<OrderLinesRecord, Long> getIdentity() {
        return (Identity<OrderLinesRecord, Long>) super.getIdentity();
    }

    @Override
    public UniqueKey<OrderLinesRecord> getPrimaryKey() {
        return Internal.createUniqueKey(OrderLines.ORDER_LINES, DSL.name("PRIMARY"), new TableField[] { OrderLines.ORDER_LINES.ID }, true);
    }

    @Override
    public OrderLines as(String alias) {
        return new OrderLines(DSL.name(alias), this);
    }
}

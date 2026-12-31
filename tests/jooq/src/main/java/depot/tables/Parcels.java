package depot.tables;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.util.Arrays;
import java.util.List;
import java.util.UUID;
import org.jooq.Condition;
import org.jooq.Field;
import org.jooq.ForeignKey;
import org.jooq.JSON;
import org.jooq.JSONB;
import org.jooq.Name;
import org.jooq.Schema;
import org.jooq.Table;
import org.jooq.TableField;
import org.jooq.TableOptions;
import org.jooq.UniqueKey;
import org.jooq.impl.DSL;
import org.jooq.impl.SQLDataType;
import org.jooq.impl.TableImpl;
import depot.Depot;
import depot.Keys;
import depot.enums.ParcelStatus;
import depot.tables.Boxes.BoxesPath;
import depot.tables.records.ParcelsRecord;

public class Parcels extends TableImpl<ParcelsRecord> {
    public static final Parcels PARCELS = new Parcels();

    @Override
    public Class<ParcelsRecord> getRecordType() {
        return ParcelsRecord.class;
    }

    public final TableField<ParcelsRecord, UUID> ID = createField(DSL.name("id"), SQLDataType.UUID.nullable(false).defaultValue(DSL.field(DSL.raw("gen_random_uuid()"), SQLDataType.UUID)), this, "");

    public final TableField<ParcelsRecord, Integer> SHELF = createField(DSL.name("shelf"), SQLDataType.INTEGER, this, "");

    public final TableField<ParcelsRecord, Integer> PLACE = createField(DSL.name("place"), SQLDataType.INTEGER, this, "");

    public final TableField<ParcelsRecord, String> LABEL = createField(DSL.name("label"), SQLDataType.VARCHAR(40).nullable(false), this, "");

    public final TableField<ParcelsRecord, String> NOTE = createField(DSL.name("note"), SQLDataType.CLOB, this, "");

    public final TableField<ParcelsRecord, Double> WEIGHT = createField(DSL.name("weight"), SQLDataType.DOUBLE, this, "");

    public final TableField<ParcelsRecord, Float> HEIGHT = createField(DSL.name("height"), SQLDataType.REAL, this, "");

    public final TableField<ParcelsRecord, BigDecimal> PRICE = createField(DSL.name("price"), SQLDataType.NUMERIC(10, 2), this, "");

    public final TableField<ParcelsRecord, LocalDate> SENT_ON = createField(DSL.name("sent_on"), SQLDataType.LOCALDATE, this, "");

    public final TableField<ParcelsRecord, LocalTime> SENT_FROM = createField(DSL.name("sent_from"), SQLDataType.LOCALTIME(6), this, "");

    public final TableField<ParcelsRecord, LocalDateTime> SENT_AT = createField(DSL.name("sent_at"), SQLDataType.LOCALDATETIME(6), this, "");

    public final TableField<ParcelsRecord, OffsetDateTime> CREATED_AT = createField(DSL.name("created_at"), SQLDataType.TIMESTAMPWITHTIMEZONE(6).nullable(false), this, "");

    public final TableField<ParcelsRecord, JSONB> CONTENT = createField(DSL.name("content"), SQLDataType.JSONB, this, "");

    public final TableField<ParcelsRecord, JSON> EXTRA = createField(DSL.name("extra"), SQLDataType.JSON, this, "");

    public final TableField<ParcelsRecord, ParcelStatus> STATUS = createField(DSL.name("status"), SQLDataType.VARCHAR.asEnumDataType(ParcelStatus.class), this, "");

    public final TableField<ParcelsRecord, Boolean> FRAGILE = createField(DSL.name("fragile"), SQLDataType.BOOLEAN, this, "");

    public final TableField<ParcelsRecord, byte[]> PICTURE = createField(DSL.name("picture"), SQLDataType.BLOB, this, "");

    private Parcels(Name alias, Table<ParcelsRecord> aliased) {
        this(alias, aliased, (Field<?>[]) null, null);
    }

    private Parcels(Name alias, Table<ParcelsRecord> aliased, Field<?>[] parameters, Condition where) {
        super(alias, null, aliased, parameters, DSL.comment(""), TableOptions.table(), where);
    }

    public Parcels(String alias) {
        this(DSL.name(alias), PARCELS);
    }

    public Parcels() {
        this(DSL.name("parcels"), null);
    }

    @Override
    public Schema getSchema() {
        return aliased() ? null : Depot.DEPOT;
    }

    @Override
    public UniqueKey<ParcelsRecord> getPrimaryKey() {
        return Keys.PARCELS_PKEY;
    }

    @Override
    public List<UniqueKey<ParcelsRecord>> getUniqueKeys() {
        return Arrays.asList(Keys.PARCELS_LABEL_KEY);
    }

    @Override
    public List<ForeignKey<ParcelsRecord, ?>> getReferences() {
        return Arrays.asList(Keys.PARCELS__PARCELS_BOX_FKEY);
    }

    private transient BoxesPath _boxes;

    public BoxesPath boxes() {
        if (_boxes == null)
            _boxes = new BoxesPath(this, Keys.PARCELS__PARCELS_BOX_FKEY, null);

        return _boxes;
    }

    @Override
    public Parcels as(String alias) {
        return new Parcels(DSL.name(alias), this);
    }
}

package depot;

import static org.jooq.impl.DSL.*;
import static depot.Tables.PARCELS;

import java.util.UUID;
import org.jooq.DSLContext;
import org.jooq.DatePart;
import org.jooq.impl.SQLDataType;

/** What only PostgreSQL has. */
public class Arrays {
    private static final UUID ID = UUID.fromString("00000000-0000-0000-0000-000000000001");

    private final DSLContext dsl;

    public Arrays(DSLContext dsl) {
        this.dsl = dsl;
    }

    public void arrays() {
        dsl.select(PARCELS.ID).from(PARCELS).where(PARCELS.LABEL.eq(any("a", "b"))).fetch();
        dsl.select(PARCELS.ID).from(PARCELS).where(PARCELS.ID.eq(any(new UUID[] {ID}))).fetch();
        dsl.select(arrayAgg(PARCELS.LABEL), arrayAggDistinct(PARCELS.LABEL), arrayAgg(PARCELS.LABEL).orderBy(PARCELS.ID), array(PARCELS.LABEL, val("a")), array(select(PARCELS.LABEL).from(PARCELS)), cardinality(array(PARCELS.LABEL))).from(PARCELS).fetch();
        dsl.select(PARCELS.LABEL.cast(SQLDataType.VARCHAR.array())).from(PARCELS).fetch();
    }

    public void days() {
        dsl.select(trunc(PARCELS.SENT_AT, DatePart.DAY), trunc(PARCELS.CREATED_AT, DatePart.MONTH), trunc(PARCELS.SENT_AT, DatePart.HOUR)).from(PARCELS).fetch();
    }

    public void sequences() {
        dsl.fetch(select(sequence(name("numbers"), Long.class).nextval()));
        dsl.nextval(sequence("numbers"));
        dsl.nextval("numbers");
    }

    public void json() {
        dsl.select(jsonbGetAttribute(PARCELS.CONTENT, "a"), jsonbGetAttributeAsText(PARCELS.CONTENT, "a"), jsonGetAttributeAsText(PARCELS.EXTRA, inline("a"))).from(PARCELS).where(PARCELS.CONTENT.contains(org.jooq.JSONB.valueOf("{}"))).fetch();
    }
}

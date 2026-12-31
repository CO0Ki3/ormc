package depot;

import static org.jooq.impl.DSL.*;
import static depot.Tables.BOXES;
import static depot.Tables.PARCELS;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.ZoneOffset;
import java.util.List;
import java.util.UUID;
import org.jooq.DSLContext;
import org.jooq.JSON;
import org.jooq.JSONB;
import org.jooq.impl.SQLDataType;
import depot.enums.ParcelStatus;
import depot.tables.Parcels;
import depot.tables.records.BoxesRecord;
import depot.tables.records.ParcelsRecord;

/** Tables in a schema, with every kind of column. */
public class Kinds {
    private static final UUID ID = UUID.fromString("00000000-0000-0000-0000-000000000001");
    private static final LocalDateTime TIME = LocalDateTime.of(2026, 1, 2, 3, 4);
    private static final OffsetDateTime WHEN = TIME.atOffset(ZoneOffset.UTC);

    private final DSLContext dsl;

    public Kinds(DSLContext dsl) {
        this.dsl = dsl;
    }

    public void all() {
        dsl.selectFrom(PARCELS).where(PARCELS.ID.eq(ID)).fetchOne();
        dsl.selectFrom(BOXES).fetch();
        dsl.fetchCount(BOXES);
        dsl.select(Depot.DEPOT.BOXES.SHELF).from(Depot.DEPOT.BOXES).fetch();
    }

    public void compared() {
        dsl.select(PARCELS.ID).from(PARCELS).where(PARCELS.LABEL.eq("a"), PARCELS.WEIGHT.gt(1.5), PARCELS.HEIGHT.lt(1.5f), PARCELS.PRICE.ge(BigDecimal.ONE), PARCELS.SENT_ON.eq(LocalDate.of(2026, 1, 2)), PARCELS.SENT_FROM.gt(LocalTime.NOON), PARCELS.SENT_AT.lt(TIME), PARCELS.CREATED_AT.between(WHEN, WHEN), PARCELS.CONTENT.eq(JSONB.valueOf("{}")), PARCELS.STATUS.eq(ParcelStatus.sent), PARCELS.STATUS.in(ParcelStatus.sent, ParcelStatus.packed), PARCELS.FRAGILE.eq(true), PARCELS.NOTE.like("a%"), PARCELS.ID.in(List.of(ID, ID)), PARCELS.STATUS.ne((ParcelStatus) null), PARCELS.STATUS.eq(inline(ParcelStatus.sent))).fetch();
    }

    public void inserted() {
        dsl.insertInto(PARCELS).set(PARCELS.ID, ID).set(PARCELS.LABEL, "a").set(PARCELS.NOTE, "b").set(PARCELS.WEIGHT, 1.5).set(PARCELS.HEIGHT, 1.5f).set(PARCELS.PRICE, BigDecimal.ONE).set(PARCELS.SENT_ON, LocalDate.of(2026, 1, 2)).set(PARCELS.SENT_FROM, LocalTime.NOON).set(PARCELS.SENT_AT, TIME).set(PARCELS.CREATED_AT, WHEN).set(PARCELS.CONTENT, JSONB.valueOf("{}")).set(PARCELS.EXTRA, JSON.valueOf("{}")).set(PARCELS.STATUS, ParcelStatus.sent).set(PARCELS.FRAGILE, true).set(PARCELS.PICTURE, new byte[] {1}).execute();
        dsl.insertInto(PARCELS, PARCELS.LABEL, PARCELS.CREATED_AT).values(val("a"), currentOffsetDateTime()).onConflict(PARCELS.LABEL).doUpdate().set(PARCELS.CREATED_AT, currentOffsetDateTime()).set(PARCELS.NOTE, excluded(PARCELS.NOTE)).execute();
    }

    public void updated() {
        dsl.update(PARCELS).set(PARCELS.SENT_AT, (LocalDateTime) null).set(PARCELS.STATUS, ParcelStatus.packed).set(PARCELS.CONTENT, (JSONB) null).set(PARCELS.WEIGHT, PARCELS.WEIGHT.plus(1.5)).set(PARCELS.CREATED_AT, WHEN).where(PARCELS.ID.eq(ID)).execute();
    }

    public void deleted() {
        dsl.deleteFrom(PARCELS).where(PARCELS.CREATED_AT.lt(WHEN)).execute();
    }

    public void renamed() {
        Parcels p = PARCELS.as("p");
        dsl.selectFrom(p).where(p.LABEL.eq("a")).fetch();
        dsl.select(p.ID).from(p).join(BOXES).on(BOXES.SHELF.eq(p.SHELF)).fetch();
        Parcels q = new Parcels("q");
        dsl.select(q.ID).from(q).fetch();
    }

    public void byKey() {
        dsl.select(PARCELS.ID).from(PARCELS).join(BOXES).onKey().fetch();
        dsl.select(PARCELS.ID).from(PARCELS).join(BOXES).onKey(Keys.PARCELS__PARCELS_BOX_FKEY).fetch();
    }

    public void along() {
        dsl.select(PARCELS.ID, PARCELS.boxes().FULL).from(PARCELS).where(PARCELS.boxes().PLACE.eq(1)).fetch();
        dsl.select(PARCELS.ID).from(PARCELS).leftJoin(PARCELS.boxes()).where(PARCELS.boxes().PLACE.eq(1)).fetch();
    }

    public void stored() {
        ParcelsRecord parcel = dsl.newRecord(PARCELS);
        parcel.setLabel("a");
        parcel.setCreatedAt(WHEN);
        parcel.store();
        BoxesRecord box = dsl.newRecord(BOXES);
        box.setShelf(1);
        box.setPlace(2);
        box.store();
        box.setFull(true);
        box.store();
        box.delete();
        new BoxesRecord(1, 2, null).attach(dsl.configuration());
        BoxesRecord other = new BoxesRecord(1, 2, null);
        other.attach(dsl.configuration());
        other.insert();
    }

    public void casts() {
        dsl.select(PARCELS.STATUS.cast(String.class), PARCELS.ID.cast(String.class), PARCELS.CREATED_AT.cast(LocalDate.class), PARCELS.CONTENT.cast(String.class), PARCELS.STATUS.lower(), val(WHEN), val(JSONB.valueOf("{}")), val(ParcelStatus.sent), val("x", PARCELS.CONTENT.getDataType()), PARCELS.CONTENT.cast(JSON.class), PARCELS.LABEL.cast(UUID.class), PARCELS.LABEL.cast(OffsetDateTime.class), inline(ParcelStatus.sent), PARCELS.WEIGHT.mul(2.0), inline(1.5)).from(PARCELS).fetch();
    }

    public void inText() {
        dsl.select(inline(ID), inline(WHEN)).from(PARCELS).fetch();
    }

    public void times() {
        dsl.select(PARCELS.ID).from(PARCELS).where(PARCELS.CREATED_AT.lt(currentOffsetDateTime()), PARCELS.SENT_AT.gt(currentLocalDateTime()), PARCELS.SENT_ON.eq(currentLocalDate()), PARCELS.CREATED_AT.gt(field("now() - interval '1 day'", OffsetDateTime.class)), PARCELS.SENT_AT.gt(currentLocalDateTime().minus(1))).fetch();
    }

    public void untyped() {
        dsl.select(field("a")).from("t").where(field("a").eq(ID), field("b").gt(TIME), field("c").eq(1.5), field("d").eq("x"), field("e").eq(ParcelStatus.sent), field("f").eq(JSONB.valueOf("{}")), field(name("g")).lt(WHEN), field("h", Object.class).eq(ID)).fetch();
        dsl.fetch("select * from t where a = ? and b = ? and c = ? and d = ?", ID, TIME, 1.5, ParcelStatus.sent);
    }

    public void enumByName() {
        var column = field("status", SQLDataType.VARCHAR.asEnumDataType(ParcelStatus.class).nullable(false));
        dsl.insertInto(table("log")).set(column, ParcelStatus.packed).execute();
        dsl.selectOne().from(table("log")).where(column.eq(ParcelStatus.packed).andNot(exists(selectOne().from(BOXES)))).fetch();
    }

    public void multisets() {
        dsl.select(PARCELS.ID, multiset(select(BOXES.SHELF, BOXES.PLACE).from(BOXES).where(BOXES.SHELF.eq(PARCELS.SHELF))).as("boxes")).from(PARCELS).fetch();
        dsl.select(PARCELS.ID, row(PARCELS.SHELF, PARCELS.PLACE).as("at")).from(PARCELS).fetch();
    }
}

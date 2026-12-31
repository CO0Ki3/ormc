package shop;

import static org.jooq.impl.DSL.*;
import static shop.Tables.CUSTOMERS;
import static shop.Tables.ORDERS;
import static shop.Tables.ORDER_LINES;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.time.OffsetTime;
import java.util.List;
import java.util.UUID;
import org.jooq.DSLContext;
import org.jooq.DatePart;
import org.jooq.SelectField;
import org.jooq.impl.SQLDataType;

/** What can be selected besides columns. */
public class Fields {
    private final DSLContext dsl;

    public Fields(DSLContext dsl) {
        this.dsl = dsl;
    }

    private void show(SelectField<?>... fields) {
        dsl.select(fields).from(ORDERS).fetch();
    }

    public void counts() {
        show(count(), count(ORDERS.ID), countDistinct(ORDERS.STATUS), countDistinct(ORDERS.STATUS, ORDERS.ID), count().filterWhere(ORDERS.ID.gt(1L)), count().as("n"));
    }

    public void sums() {
        show(sum(ORDERS.TOTAL), avg(ORDERS.TOTAL), min(ORDERS.ID), max(ORDERS.ID), sumDistinct(ORDERS.TOTAL), sum(ORDERS.TOTAL).filterWhere(ORDERS.STATUS.eq("a")), ORDERS.ID.max());
    }

    public void arithmetic() {
        show(ORDERS.TOTAL.plus(1), ORDERS.TOTAL.add(ORDERS.ID), ORDERS.TOTAL.minus(1), ORDERS.TOTAL.sub(2), ORDERS.TOTAL.subtract(3), ORDERS.TOTAL.mul(2), ORDERS.TOTAL.times(2), ORDERS.TOTAL.multiply(2));
        show(ORDERS.TOTAL.div(2), ORDERS.TOTAL.divide(2), ORDERS.ID.mod(2), ORDERS.ID.neg(), ORDERS.ID.plus(1).plus(2).minus(3).plus(ORDERS.ID.plus(4)), ORDERS.ID.plus(1).mul(2), ORDERS.ID.unaryMinus());
    }

    public void chains() {
        dsl.select(ORDER_LINES.QUANTITY.plus(1).plus(2), ORDER_LINES.QUANTITY.plus(1).plus(ORDER_LINES.QUANTITY), ORDER_LINES.QUANTITY.plus(ORDER_LINES.QUANTITY).plus(ORDER_LINES.QUANTITY), ORDER_LINES.QUANTITY.mul(2).mul(3), ORDER_LINES.QUANTITY.plus(ORDER_LINES.QUANTITY.plus(1)), ORDER_LINES.QUANTITY.mul(ORDER_LINES.QUANTITY).mul(2)).from(ORDER_LINES).fetch();
        show(ORDERS.TOTAL.plus(BigDecimal.ONE).plus(BigDecimal.TEN), ORDERS.TOTAL.plus(ORDERS.TOTAL).plus(ORDERS.TOTAL), sum(ORDERS.TOTAL).plus(sum(ORDERS.ID)).plus(sum(ORDERS.ID)), sum(ORDERS.ID).plus(max(ORDERS.ID)).plus(1), count().plus(count()).plus(count()), ORDERS.TOTAL.mul(ORDERS.TOTAL).mul(ORDERS.ID), val(1).plus(2).plus(3), ORDERS.ID.plus(ORDERS.BUYER_ID).plus(ORDERS.ID));
    }

    public void numbers() {
        show(round(ORDERS.TOTAL), round(ORDERS.TOTAL, 2), floor(ORDERS.TOTAL), ceil(ORDERS.TOTAL), abs(ORDERS.TOTAL), sqrt(ORDERS.TOTAL), power(ORDERS.TOTAL, 2), greatest(ORDERS.ID, ORDERS.BUYER_ID), least(ORDERS.ID, val(3L)), sign(ORDERS.TOTAL), trunc(ORDERS.TOTAL, 1), rand());
    }

    public void texts() {
        show(lower(ORDERS.STATUS), upper(ORDERS.STATUS), trim(ORDERS.STATUS), ltrim(ORDERS.STATUS), rtrim(ORDERS.STATUS), length(ORDERS.STATUS), concat(ORDERS.STATUS, val("a")), concat(ORDERS.STATUS, inline(" "), ORDERS.STATUS), ORDERS.STATUS.concat("x", "y"), concat("a", "b"));
        show(substring(ORDERS.STATUS, 2), substring(ORDERS.STATUS, 2, 3), left(ORDERS.STATUS, 2), right(ORDERS.STATUS, 2), replace(ORDERS.STATUS, "a", "b"), position(ORDERS.STATUS, "a"), repeat(ORDERS.STATUS, 2), lpad(ORDERS.STATUS, 5, '0'), md5(ORDERS.STATUS), reverse(ORDERS.STATUS), ORDERS.STATUS.upper(), charLength(ORDERS.STATUS));
        show(concat(ORDERS.ID, ORDERS.STATUS));
    }

    public void missing() {
        show(coalesce(ORDERS.STATUS, "a"), coalesce(ORDERS.STATUS, ORDERS.STATUS, val("b")), nvl(ORDERS.STATUS, "a"), nullif(ORDERS.STATUS, "a"), ifnull(ORDERS.STATUS, "a"), nvl2(ORDERS.STATUS, "a", "b"), ORDERS.STATUS.coalesce("z"));
    }

    public void values() {
        show(val("a"), val(1), val(1L), val(true), value("a"), inline("it's"), inline(1), inline(1.5), inline(true), inline((String) null), val((String) null), val(BigDecimal.ONE), inline("a").as("x"), val(5).as("five"), zero(), one(), inline("a\\b"));
    }

    public void times() {
        show(currentTimestamp(), currentDate(), currentTime(), currentLocalDateTime(), currentLocalDate(), currentOffsetDateTime(), currentInstant(), now());
        show(val(LocalDate.of(2026, 1, 2)), val(LocalDateTime.of(2026, 1, 2, 3, 4)), val(UUID.fromString("00000000-0000-0000-0000-000000000001")), val(1.5));
        show(year(ORDERS.PLACED_AT), month(ORDERS.PLACED_AT), day(ORDERS.PLACED_AT), hour(ORDERS.PLACED_AT), minute(ORDERS.PLACED_AT), second(ORDERS.PLACED_AT), extract(ORDERS.PLACED_AT, DatePart.YEAR), dayOfWeek(ORDERS.PLACED_AT), quarter(ORDERS.PLACED_AT), epoch(ORDERS.PLACED_AT), week(ORDERS.PLACED_AT));
        show(date(ORDERS.PLACED_AT.cast(java.sql.Date.class)));
    }

    public void timesInText() {
        show(inline(LocalDate.of(2026, 1, 2)), inline(LocalDateTime.of(2026, 1, 2, 3, 4)));
    }

    public void timesLater() {
        show(localDateTimeAdd(ORDERS.PLACED_AT, 1), localDateTimeAdd(ORDERS.PLACED_AT, 1, DatePart.HOUR), localDateTimeSub(ORDERS.PLACED_AT, 1, DatePart.DAY), ORDERS.PLACED_AT.plus(1), ORDERS.PLACED_AT.minus(2), localDateTimeDiff(ORDERS.PLACED_AT, ORDERS.PLACED_AT));
    }

    public void casts() {
        show(ORDERS.ID.cast(String.class), ORDERS.ID.cast(SQLDataType.VARCHAR), ORDERS.ID.cast(SQLDataType.VARCHAR(10)), ORDERS.ID.cast(Integer.class), ORDERS.STATUS.cast(Long.class), cast(ORDERS.STATUS, SQLDataType.INTEGER), ORDERS.ID.cast(BigDecimal.class), ORDERS.ID.cast(SQLDataType.NUMERIC(10, 2)), ORDERS.STATUS.cast(LocalDate.class), ORDERS.STATUS.cast(LocalDateTime.class), ORDERS.ID.cast(Boolean.class), ORDERS.ID.cast(Double.class), castNull(String.class), castNull(Long.class), ORDERS.ID.coerce(String.class), cast(null, Integer.class), cast(5, String.class), ORDERS.ID.cast(SQLDataType.CLOB), ORDERS.ID.cast(SQLDataType.DATE), ORDERS.ID.cast(Float.class), ORDERS.ID.cast(Short.class));
    }

    public void cases() {
        show(when(ORDERS.ID.eq(1L), "a").otherwise("b"), when(ORDERS.ID.eq(1L), "a").when(ORDERS.ID.gt(5L), ORDERS.STATUS), when(ORDERS.ID.eq(1L), inline(1)).else_(inline(0)).as("one"), case_().when(ORDERS.ID.eq(1L), 1).else_(2), case_(ORDERS.STATUS).when("a", 1).when("b", 2).else_(3), choose(ORDERS.STATUS).when("a", 1).otherwise(0), choose().when(ORDERS.ID.isNull(), 1));
        show(sum(when(ORDERS.ID.eq(1L), 1).otherwise(0)).as("ones"), count(when(ORDERS.ID.eq(1L), 1)), iif(ORDERS.ID.eq(1L), 1, 2), decode(ORDERS.STATUS, "a", 1, 2));
    }

    public void conditions() {
        show(field(ORDERS.ID.eq(1L)), field(ORDERS.ID.eq(1L).and(ORDERS.ID.eq(2L))).as("both"), field(exists(selectOne().from(CUSTOMERS))), field(not(ORDERS.ID.eq(1L))), field(trueCondition()), field(ORDERS.ID.isNull()).as("empty"));
        show(ORDERS.ID.eq(1L), exists(selectOne().from(CUSTOMERS)), exists(selectOne().from(CUSTOMERS)).as("there"));
    }

    public void functions() {
        show(function("f", String.class, ORDERS.ID, val(1)), function(name("app", "g"), SQLDataType.INTEGER), function("now", LocalDateTime.class), field("f({0}, ?)", String.class, ORDERS.ID), field("f(?)", String.class, 5), field("status || ?", String.class, "x"), field(sql("a + {0}", ORDERS.ID)), aggregate("bit", Integer.class, ORDERS.ID), field("{0}", keyword("current_user")));
        show(field("a ? b '?' \"?\" -- ?\n + {0}", Long.class, val(1)), field("'{0}' || {0}", String.class, ORDERS.STATUS));
    }

    public void lists() {
        show(groupConcat(ORDERS.STATUS), groupConcatDistinct(ORDERS.STATUS), groupConcat(ORDERS.STATUS).separator("; "), groupConcat(ORDERS.STATUS).orderBy(ORDERS.ID).separator("-"), listAgg(ORDERS.STATUS, ",").withinGroupOrderBy(ORDERS.ID), field("{0}", list(ORDERS.ID, ORDERS.STATUS)));
    }

    public void bools() {
        show(boolOr(ORDERS.ID.eq(1L)), boolAnd(ORDERS.ID.eq(1L)), every(ORDERS.ID.eq(1L)));
    }

    public void bits() {
        show(bitAnd(ORDERS.ID, 1L), bitOr(ORDERS.ID, 1L), ORDERS.ID.bitAnd(3L), shl(ORDERS.ID, 2));
    }

    public void json() {
        show(jsonObject(key("a").value(ORDERS.ID), key("b").value(ORDERS.STATUS)), jsonArray(ORDERS.ID, ORDERS.STATUS), jsonArrayAgg(ORDERS.ID));
        show(jsonbObject(key("a").value(ORDERS.ID)), jsonbArrayAgg(ORDERS.ID));
    }

    public void names() {
        show(field(name("a")), field(name("a", "b")), field(quotedName("A b")), field(unquotedName("c")), field("plain"), field(name("a")).as("x"), field(name("a")).as(name("Y")), ORDERS.ID.as(ORDERS.STATUS), ORDERS.ID.as(unquotedName("low")), field(name("q\"q`q")));
    }

    public void named() {
        show(param("a", 5), param("b", String.class), val(1).as("a"), ORDERS.ID.as("id"), ORDERS.ID.plus(1).as("next").as("other"));
    }

    public void absent() {
        dsl.select(ORDERS.ID, noField(ORDERS.STATUS)).from(ORDERS).groupBy(noField(), ORDERS.ID).orderBy(noField(), ORDERS.ID).fetch();
        dsl.select(coalesce(noField(ORDERS.STATUS), ORDERS.STATUS), count().filterWhere(noCondition())).from(ORDERS).where(ORDERS.STATUS.eq(noField(ORDERS.STATUS))).limit(noField(Integer.class)).fetch();
    }

    public void castToClasses() {
        show(castNull(Instant.class), cast(ORDERS.STATUS, Instant.class), cast(ORDERS.STATUS, OffsetDateTime.class), cast(ORDERS.STATUS, UUID.class), cast(ORDERS.STATUS, OffsetTime.class));
        show(cast(ORDERS.STATUS, Double.class), cast(ORDERS.STATUS, Float.class), cast(ORDERS.STATUS, Short.class), cast(ORDERS.STATUS, Boolean.class), cast(ORDERS.STATUS, LocalTime.class), cast(ORDERS.STATUS, BigInteger.class), cast(ORDERS.STATUS, BigDecimal.class));
    }

    public void lines() {
        dsl.select(ORDER_LINES.QUANTITY.mul(ORDERS.TOTAL).as("sum"), sum(ORDER_LINES.QUANTITY.mul(ORDERS.TOTAL)), ORDER_LINES.QUANTITY.plus(1), ORDER_LINES.QUANTITY.cast(BigDecimal.class).div(ORDER_LINES.QUANTITY), min(ORDER_LINES.QUANTITY).minus(max(ORDER_LINES.QUANTITY))).from(ORDERS).join(ORDER_LINES).on(ORDER_LINES.ORDER_ID.eq(ORDERS.ID)).fetch();
    }

    public void selectedList(List<Long> ids) {
        dsl.select(ORDERS.ID, field(ORDERS.ID.in(ids)).as("chosen")).from(ORDERS).fetch();
    }
}

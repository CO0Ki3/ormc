package shop;

import static com.querydsl.core.group.GroupBy.groupBy;
import static com.querydsl.core.group.GroupBy.list;
import static shop.QAuditLog.auditLog;
import static shop.QBankPayment.bankPayment;
import static shop.QCardPayment.cardPayment;
import static shop.QColdParcel.coldParcel;
import static shop.QCustomer.customer;
import static shop.QGiftParcel.giftParcel;
import static shop.QOrder.order;
import static shop.QOrderLine.orderLine;
import static shop.QParcel.parcel;
import static shop.QPayment.payment;
import static shop.QProfile.profile;
import static shop.QReview.review;
import static shop.QTag.tag;

import com.querydsl.core.BooleanBuilder;
import com.querydsl.core.types.dsl.BooleanExpression;
import com.querydsl.core.types.Projections;
import com.querydsl.core.types.dsl.CaseBuilder;
import com.querydsl.core.types.dsl.DateTimeExpression;
import com.querydsl.core.types.dsl.Expressions;
import com.querydsl.core.types.dsl.StringPath;
import com.querydsl.core.types.dsl.Wildcard;
import com.querydsl.jpa.JPAExpressions;
import com.querydsl.jpa.impl.JPAQueryFactory;
import jakarta.persistence.LockModeType;
import java.time.LocalDateTime;

/** One query for every way to write one. */
public class Shapes {
    private final JPAQueryFactory q;
    private final QOrder other = new QOrder("other");
    private final QTag otherTag = new QTag("otherTag");
    private final StringPath note = Expressions.stringPath("note");
    private final QReview answered = new QReview("answered");

    public Shapes(JPAQueryFactory q) {
        this.q = q;
    }

    public void limitOffset() {
        q.selectFrom(order).offset(5).limit(10).fetch();
    }

    public void offsetOnly() {
        q.selectFrom(order).offset(5).fetch();
    }

    public void implicitTwice() {
        q.selectFrom(order)
            .where(order.customer.name.eq("a"), order.customer.email.eq("b"))
            .fetch();
    }

    public void implicitOrder() {
        q.selectFrom(order).orderBy(order.customer.name.asc()).fetch();
    }

    public void implicitWithExplicitJoin() {
        q.selectFrom(order)
            .join(order.customer, customer)
            .where(order.customer.name.eq("a"))
            .fetch();
    }

    public void implicitWithLeftJoin() {
        q.selectFrom(order)
            .leftJoin(order.customer, customer)
            .where(order.customer.name.eq("a"))
            .fetch();
    }

    public void implicitOrderAndWhere() {
        q.selectFrom(order)
            .where(order.customer.name.eq("a"))
            .orderBy(order.customer.email.asc())
            .fetch();
    }

    public void implicitSelectAndOrder() {
        q.select(order.customer.email).from(order).orderBy(order.customer.name.asc()).fetch();
    }

    public void implicitInOr() {
        q.selectFrom(order).where(order.customer.name.eq("a").or(order.id.eq(1L))).fetch();
    }

    public void twoImplicit() {
        q.selectFrom(order)
            .where(order.customer.name.eq("a"), order.referredBy.name.eq("b"))
            .fetch();
    }

    public void joinUnused() {
        q.selectFrom(order).join(order.customer, customer).fetch();
    }

    public void joinWithoutAlias() {
        q.selectFrom(order).join(order.customer).fetch();
    }

    public void rightJoin() {
        q.selectFrom(order).rightJoin(order.customer, customer).fetch();
    }

    public void leftJoinOn() {
        q.selectFrom(order).leftJoin(order.customer, customer).on(customer.name.eq("x")).fetch();
    }

    public void entityJoin() {
        q.select(order.id)
            .from(order)
            .leftJoin(customer).on(customer.id.eq(order.customer.id))
            .fetch();
    }

    public void entityJoinOnAssociation() {
        q.selectFrom(order).join(customer).on(order.customer.eq(customer)).fetch();
    }

    public void collectionJoin() {
        q.select(order.id)
            .from(order)
            .join(order.lines, orderLine)
            .where(orderLine.sku.eq("a"))
            .fetch();
    }

    public void joinOfJoin() {
        q.select(orderLine.id).from(orderLine).join(orderLine.order.customer, customer).fetch();
    }

    public void leftThenImplicit() {
        q.select(orderLine.id)
            .from(orderLine)
            .leftJoin(orderLine.order, order)
            .where(order.customer.name.eq("a"))
            .fetch();
    }

    public void collectionFetch() {
        q.selectFrom(order).leftJoin(order.lines, orderLine).fetchJoin().fetch();
    }

    public void fetchWithoutAlias() {
        q.selectFrom(order).join(order.customer).fetchJoin().fetch();
    }

    public void fetchAndImplicit() {
        q.selectFrom(order)
            .join(order.customer).fetchJoin()
            .where(order.customer.name.eq("a"))
            .fetch();
    }

    public void fetchChain() {
        q.selectFrom(orderLine)
            .leftJoin(orderLine.order, order).fetchJoin()
            .leftJoin(order.customer, customer).fetchJoin()
            .fetch();
    }

    public void deepPath() {
        q.select(orderLine.order.customer.name).from(orderLine).fetch();
    }

    public void deepId() {
        q.select(orderLine.order.customer.id).from(orderLine).fetch();
    }

    public void twoRoots() {
        q.select(order.id, customer.id)
            .from(order, customer)
            .where(order.customer.eq(customer))
            .fetch();
    }

    public void twoRootsAndJoin() {
        q.select(order.id, customer.id)
            .from(order, customer)
            .join(order.lines, orderLine)
            .where(orderLine.quantity.gt(1))
            .fetch();
    }

    public void sameTableTwice() {
        q.select(order.id).from(order, other).where(order.id.eq(other.id)).fetch();
    }

    public void selectAssociation() {
        q.select(order.customer).from(order).fetch();
    }

    public void selectJoined() {
        q.select(customer).from(order).join(order.customer, customer).fetch();
    }

    public void selectTwice() {
        q.select(order.id, order.id, order.id.count(), order.id.count())
            .from(order)
            .groupBy(order.id)
            .fetch();
    }

    public void selectConstants() {
        q.select(Expressions.asNumber(1), Expressions.constant("x"), order.id).from(order).fetch();
    }

    public void explicitId() {
        q.selectFrom(order)
            .join(order.customer, customer)
            .where(order.customer.id.eq(1L), customer.id.eq(1L))
            .fetch();
    }

    public void orInAnd() {
        q.selectFrom(order)
            .where(order.id.eq(1L).or(order.id.eq(2L)).and(order.status.isNull()))
            .fetch();
    }

    public void orInOr() {
        BooleanExpression later = order.id.eq(2L).or(order.id.eq(3L));
        q.selectFrom(order).where(order.id.eq(1L).or(later).or(order.id.eq(4L))).fetch();
    }

    public void andInAnd() {
        BooleanExpression later = order.id.eq(2L).and(order.id.eq(3L));
        q.selectFrom(order).where(order.id.eq(1L).and(later).and(order.id.eq(4L))).fetch();
    }

    public void orInOrOfBuilders() {
        BooleanBuilder first = new BooleanBuilder(order.id.eq(1L)).or(order.id.eq(2L));
        BooleanBuilder all = new BooleanBuilder(order.id.eq(3L)).or(first);
        q.selectFrom(order).where(new BooleanBuilder(first).or(all)).fetch();
    }

    public void anyOfAny() {
        q.selectFrom(order)
            .where(Expressions.anyOf(order.id.eq(1L), Expressions.anyOf(order.id.eq(2L), order.id.eq(3L))))
            .fetch();
    }

    public void secondArgumentIsAnd() {
        q.selectFrom(order).where(order.id.eq(1L), order.id.eq(2L).and(order.id.eq(3L))).fetch();
    }

    public void firstArgumentIsAnd() {
        q.selectFrom(order).where(order.id.eq(2L).and(order.id.eq(3L)), order.id.eq(1L)).fetch();
    }

    public void secondCallIsAnd() {
        q.selectFrom(order).where(order.id.eq(1L)).where(order.id.eq(2L).and(order.id.eq(3L))).fetch();
    }

    public void builderOfAnds() {
        BooleanBuilder all = new BooleanBuilder();
        all.and(order.id.eq(1L).and(order.id.eq(2L)));
        all.and(order.id.eq(3L).and(order.id.eq(4L)));
        q.selectFrom(order).where(order.id.gt(0L), all).fetch();
    }

    public void allOfAll() {
        q.selectFrom(order)
            .where(Expressions.allOf(order.id.eq(1L), Expressions.allOf(order.id.eq(2L), order.id.eq(3L)), order.id.eq(4L)))
            .fetch();
    }

    public void andAnyOfAny() {
        q.selectFrom(order).where(order.id.eq(1L).andAnyOf(order.id.eq(2L), order.id.eq(3L).or(order.id.eq(4L)))).fetch();
    }

    public void joinOnAnds() {
        q.selectFrom(order).join(order.customer, customer)
            .on(customer.name.eq("a"), customer.id.eq(1L).and(customer.id.eq(2L)))
            .fetch();
    }

    public void leftJoinOnId() {
        q.selectFrom(order).leftJoin(order.customer, customer).on(customer.id.gt(1L)).where(customer.id.lt(9L)).fetch();
    }

    public void joinManyOnId() {
        q.selectFrom(order).join(order.lines, orderLine).on(orderLine.id.gt(1L), orderLine.order.id.lt(9L)).fetch();
    }

    public void joinEntityOnId() {
        q.selectFrom(order).join(customer).on(customer.id.eq(order.customer.id), customer.id.gt(1L)).fetch();
    }

    public void joinOnIdOfBoth() {
        q.selectFrom(order).join(order.customer, customer).on(customer.id.ne(order.id).or(customer.id.isNull())).fetch();
    }

    public void joinOnBothWaysToTheKey() {
        q.selectFrom(order).join(order.customer, customer).on(order.customer.id.eq(customer.id)).fetch();
    }

    public void joinOnTheEntityItself() {
        q.selectFrom(order).join(order.customer, customer).on(order.customer.eq(customer), customer.isNotNull()).fetch();
    }

    public void joinOnBesideAnother() {
        q.selectFrom(orderLine).join(orderLine.order, order).join(order.customer, customer)
            .on(order.id.gt(1L), order.customer.id.gt(2L), customer.id.gt(3L))
            .fetch();
    }

    public void joinOnlyForAnotherOn() {
        q.selectFrom(orderLine).join(orderLine.order, order).join(review).on(review.id.eq(order.id)).fetch();
    }

    public void leftJoinOnlyForAnotherOn() {
        q.selectFrom(orderLine).leftJoin(orderLine.order, order).leftJoin(review).on(review.id.eq(order.id)).fetch();
    }

    public void joinOfEntityOnEntity() {
        q.selectFrom(orderLine).join(orderLine.order, order).join(profile).on(profile.customer.eq(order.customer)).fetch();
    }

    public void joinOfEntityOnJoined() {
        q.selectFrom(order).join(order.customer, customer).leftJoin(profile).on(profile.customer.eq(customer)).fetch();
    }

    public void joinOfEntityOnIdOfJoined() {
        q.selectFrom(order).join(order.customer, customer).leftJoin(profile).on(profile.customer.id.eq(customer.id)).where(customer.name.eq("a")).fetch();
    }

    public void subqueryInOn() {
        q.selectFrom(order).join(order.customer, customer)
            .on(JPAExpressions.selectOne().from(profile).where(profile.id.eq(customer.id)).exists())
            .fetch();
    }

    public void notOfAnd() {
        q.selectFrom(order).where(order.id.eq(1L).and(order.id.eq(2L)).not().and(order.id.eq(3L).or(order.id.eq(4L)).not())).fetch();
    }

    public void havingAnds() {
        q.select(order.customer.id).from(order).groupBy(order.customer.id)
            .having(order.count().gt(1L), order.count().lt(9L).and(order.count().ne(5L)))
            .fetch();
    }

    public void caseOfAnds() {
        q.select(new CaseBuilder().when(order.id.eq(1L).and(order.id.eq(2L).and(order.id.eq(3L)))).then(1).otherwise(2)).from(order).fetch();
    }

    public void andInOr() {
        q.selectFrom(order)
            .where(order.id.eq(1L).and(order.id.eq(2L)).or(order.id.eq(3L)))
            .fetch();
    }

    public void twoOrs() {
        q.selectFrom(order)
            .where(order.id.eq(1L).or(order.id.eq(2L)), order.id.eq(3L).or(order.id.eq(4L)))
            .fetch();
    }

    public void notEq() {
        q.selectFrom(order)
            .where(order.id.eq(1L).not(), order.id.lt(1L).not(), order.id.isNull().not())
            .fetch();
    }

    public void notAnd() {
        q.selectFrom(order).where(order.id.eq(1L).and(order.id.eq(2L)).not()).fetch();
    }

    public void notOr() {
        q.selectFrom(order).where(order.id.eq(1L).or(order.id.eq(2L)).not()).fetch();
    }

    public void comparisons() {
        q.selectFrom(order)
            .where(order.id.ne(1L), order.id.gt(1L), order.id.goe(1L), order.id.lt(9L), order.id.loe(9L))
            .fetch();
    }

    public void between() {
        q.selectFrom(order).where(order.id.between(1L, 3L), order.id.notBetween(5L, 6L)).fetch();
    }

    public void in() {
        q.selectFrom(order).where(order.id.in(1L, 2L), order.id.notIn(3L, 4L)).fetch();
    }

    public void inOne() {
        q.selectFrom(order).where(order.id.in(1L)).fetch();
    }

    public void inQuery() {
        q.selectFrom(order)
            .where(order.id.in(JPAExpressions.select(orderLine.order.id)
            .from(orderLine)))
            .fetch();
    }

    public void likes() {
        q.selectFrom(customer)
            .where(customer.name.like("a%"), customer.name.startsWith("a"), customer.name.endsWith("a"), customer.name.contains("a"))
            .fetch();
    }

    public void likesIgnoringCase() {
        q.selectFrom(customer)
            .where(customer.name.containsIgnoreCase("A"), customer.name.equalsIgnoreCase("A"), customer.name.startsWithIgnoreCase("A"))
            .fetch();
    }

    public void notLike() {
        q.selectFrom(customer)
            .where(customer.name.contains("a").not(), customer.name.notLike("a%"))
            .fetch();
    }

    public void emptyText() {
        q.selectFrom(customer).where(customer.name.isEmpty(), customer.email.isNotEmpty()).fetch();
    }

    public void emptyCollection() {
        q.selectFrom(order).where(order.lines.isEmpty()).fetch();
    }

    public void notEmptyCollection() {
        q.selectFrom(order).where(order.lines.isNotEmpty()).fetch();
    }

    public void collectionSize() {
        q.selectFrom(order).where(order.lines.size().gt(1)).fetch();
    }

    public void flags() {
        q.selectFrom(customer).where(customer.active.isTrue(), customer.active.eq(false)).fetch();
    }

    public void embedded() {
        q.select(customer.home.city).from(customer).where(customer.home.zipCode.eq("1")).fetch();
    }

    public void count() {
        q.select(order.count()).from(order).fetch();
    }

    public void countDistinct() {
        q.select(order.customer.countDistinct()).from(order).fetch();
    }

    public void countAll() {
        q.select(Wildcard.count).from(order).fetch();
    }

    public void fetchCount() {
        q.selectFrom(order).orderBy(order.id.asc()).fetchCount();
    }

    public void fetchCountDistinct() {
        q.select(order.id).from(order).join(order.lines, orderLine).distinct().fetchCount();
    }

    public void fetchFirst() {
        q.selectFrom(order).fetchFirst();
    }

    public void selectOne() {
        q.selectOne().from(order).where(order.id.eq(1L)).fetchFirst();
    }

    public void distinct() {
        q.selectDistinct(order.status).from(order).fetch();
    }

    public void distinctEntity() {
        q.selectFrom(order).distinct().join(order.lines, orderLine).fetch();
    }

    public void groupByForeignKey() {
        q.select(order.customer.id, order.count())
            .from(order)
            .groupBy(order.customer.id).having(order.count().gt(1L))
            .fetch();
    }

    public void groupByEntity() {
        q.select(customer, order.count())
            .from(order)
            .join(order.customer, customer)
            .groupBy(customer)
            .fetch();
    }

    public void groupByImplicit() {
        q.select(order.customer.name, order.count())
            .from(order)
            .groupBy(order.customer.name)
            .orderBy(order.count().desc())
            .fetch();
    }

    public void transform() {
        q.from(order)
            .join(order.lines, orderLine)
            .transform(groupBy(order.id).as(list(orderLine.sku)));
    }

    public void nullsDefault() {
        q.selectFrom(order)
            .orderBy(order.placedAt.desc().nullsLast(), order.id.asc().nullsFirst())
            .fetch();
    }

    public void nullsOther() {
        q.selectFrom(order)
            .orderBy(order.placedAt.desc().nullsFirst(), order.id.asc().nullsLast())
            .fetch();
    }

    public void countInSelect() {
        q.select(order.id, JPAExpressions.select(orderLine.count())
            .from(orderLine)
            .where(orderLine.order.eq(order)))
            .from(order)
            .fetch();
    }

    public void maxOfSameTable() {
        q.selectFrom(order)
            .where(order.id.eq(JPAExpressions.select(other.id.max())
            .from(other)
            .where(other.customer.eq(order.customer))))
            .fetch();
    }

    public void implicitOfOuter() {
        q.selectFrom(order)
            .where(JPAExpressions.selectOne()
            .from(orderLine)
            .where(orderLine.sku.eq(order.customer.name)).exists())
            .fetch();
    }

    public void notExists() {
        q.selectFrom(order)
            .where(JPAExpressions.selectOne()
            .from(orderLine)
            .where(orderLine.order.eq(order)).notExists())
            .fetch();
    }

    public void coalesce() {
        q.select(orderLine.quantity.sum().coalesce(0)).from(orderLine).fetch();
    }

    public void arithmetic() {
        q.select(orderLine.unitPrice.multiply(orderLine.quantity).sum(), orderLine.unitPrice.add(1).multiply(2), orderLine.unitPrice.subtract(1).negate())
            .from(orderLine)
            .fetch();
    }

    public void aggregates() {
        q.select(orderLine.quantity.sum(), orderLine.quantity.avg(), orderLine.quantity.max(), orderLine.quantity.min())
            .from(orderLine)
            .fetch();
    }

    public void textFunctions() {
        q.select(customer.name.lower(), customer.name.upper(), customer.name.trim(), customer.name.length(), customer.name.concat("x"), customer.name.prepend("x"))
            .from(customer)
            .fetch();
    }

    public void dateFunctions() {
        q.select(order.placedAt.year(), order.placedAt.month(), order.placedAt.dayOfMonth(), order.placedAt.hour())
            .from(order)
            .fetch();
    }

    public void template() {
        q.select(Expressions.stringTemplate("function('date_format', {0}, {1})", order.placedAt, "%Y"))
            .from(order)
            .fetch();
    }

    public void templateWithConstant() {
        q.select(Expressions.stringTemplate("function('date_format', {0}, '%Y')", order.placedAt))
            .from(order)
            .fetch();
    }

    public void nullAssociation() {
        q.selectFrom(order)
            .where(order.customer.isNull(), order.referredBy.id.isNotNull())
            .fetch();
    }

    public void lock() {
        q.selectFrom(order).setLockMode(LockModeType.PESSIMISTIC_WRITE).fetch();
    }

    public void lockForReading() {
        q.selectFrom(order).setLockMode(LockModeType.PESSIMISTIC_READ).fetch();
    }

    public void update() {
        q.update(order).set(order.status, OrderStatus.PAID).where(order.id.eq(1L)).execute();
    }

    public void updateFromItself() {
        q.update(orderLine).set(orderLine.quantity, orderLine.quantity.add(1))
            .where(orderLine.order.id.eq(1L))
            .execute();
    }

    public void updateNull() {
        q.update(order).setNull(order.placedAt).execute();
    }

    public void updateForeignKey() {
        q.update(order).set(order.customer.id, 1L).execute();
    }

    public void updateInQuery() {
        q.update(order).setNull(order.placedAt)
            .where(order.id.in(JPAExpressions.select(orderLine.order.id)
            .from(orderLine)))
            .execute();
    }

    public void delete() {
        q.delete(orderLine).where(orderLine.order.id.in(1L, 2L)).execute();
    }

    public void deleteAll() {
        q.delete(orderLine).execute();
    }

    public void updateWithJoin() {
        q.update(order).setNull(order.placedAt).where(order.customer.name.eq("a")).execute();
    }

    public void deleteWithJoin() {
        q.delete(orderLine).where(orderLine.order.status.eq(OrderStatus.PAID)).execute();
    }

    public void restricted() {
        q.selectFrom(review).where(review.stars.gt(3)).fetch();
    }

    public void restrictedOnly() {
        q.selectFrom(review).fetch();
    }

    public void restrictedOr() {
        q.select(review.id).from(review).where(review.stars.gt(3).or(review.stars.eq(1))).fetch();
    }

    public void restrictedCollection() {
        q.select(order.id).from(order).leftJoin(order.reviews, review).fetch();
    }

    public void restrictedEntityJoin() {
        q.select(order.id).from(order).leftJoin(review).on(review.order.eq(order)).fetch();
    }

    public void restrictedAssociation() {
        q.select(review.id)
            .from(review)
            .join(review.answerTo, answered)
            .where(answered.stars.gt(3))
            .fetch();
    }

    public void restrictedImplicit() {
        q.select(review.id).from(review).where(review.answerTo.stars.gt(3)).fetch();
    }

    public void restrictedInside() {
        q.select(order.id)
            .from(order)
            .where(JPAExpressions.selectOne()
            .from(review)
            .where(review.order.eq(order)).exists())
            .fetch();
    }

    public void restrictedEmpty() {
        q.select(order.id).from(order).where(order.reviews.isEmpty()).fetch();
    }

    public void restrictedUpdate() {
        q.update(review).set(review.stars, 1).where(review.id.eq(1L)).execute();
    }

    public void restrictedDelete() {
        q.delete(review).where(review.id.eq(1L)).execute();
    }

    public void overridden() {
        q.select(customer.work.city).from(customer).where(customer.work.zipCode.eq("1")).fetch();
    }

    public void sharedId() {
        q.selectFrom(profile).where(profile.customer.id.eq(1L), profile.id.eq(2L)).fetch();
    }

    public void sharedIdJoin() {
        q.select(profile.motto).from(profile).where(profile.customer.name.eq("a")).fetch();
    }

    public void caseText() {
        q.select(new CaseBuilder().when(order.id.gt(1L)).then("a").otherwise("b"))
            .from(order)
            .fetch();
    }

    public void caseNumbers() {
        q.select(order.id)
            .from(order)
            .orderBy(new CaseBuilder().when(order.id.gt(5L)).then(1).when(order.id.gt(1L)).then(2).otherwise(3).asc())
            .fetch();
    }

    public void caseSum() {
        q.select(new CaseBuilder().when(orderLine.sku.eq("a")).then(orderLine.quantity).otherwise(0).sum())
            .from(orderLine)
            .fetch();
    }

    public void caseOfPath() {
        q.select(order.status.when(OrderStatus.PAID).then(1).when(OrderStatus.PLACED).then(2).otherwise(0))
            .from(order)
            .fetch();
    }

    public void caseNull() {
        q.select(new CaseBuilder().when(order.id.gt(1L)).then(order.id).otherwise((Long) null))
            .from(order)
            .fetch();
    }

    public void caseTwoConditions() {
        q.select(new CaseBuilder().when(order.id.gt(1L).and(order.status.isNull())).then(1).otherwise(0))
            .from(order)
            .fetch();
    }

    public void casts() {
        q.select(orderLine.quantity.stringValue(), orderLine.quantity.longValue(), orderLine.quantity.intValue(), orderLine.quantity.doubleValue(), orderLine.quantity.castToNum(Long.class))
            .from(orderLine)
            .fetch();
    }

    public void templatePlus() {
        q.select(Expressions.numberTemplate(Integer.class, "{0} + {1}", orderLine.quantity, 1))
            .from(orderLine)
            .fetch();
    }

    public void templateDirect() {
        q.select(Expressions.stringTemplate("date_format({0}, {1})", order.placedAt, "%Y"))
            .from(order)
            .fetch();
    }

    public void templateCondition() {
        q.select(order.id)
            .from(order)
            .where(Expressions.booleanTemplate("function('json_contains', {0}, {1}) > 0", order.status, "x"))
            .fetch();
    }

    public void templateNoArguments() {
        q.select(order.id)
            .from(order)
            .orderBy(Expressions.numberTemplate(Double.class, "function('rand')").asc())
            .fetch();
    }

    public void templateGroupConcat() {
        q.select(Expressions.stringTemplate("group_concat({0})", orderLine.sku))
            .from(orderLine)
            .groupBy(orderLine.order.id)
            .fetch();
    }

    public void mathFunctions() {
        q.select(orderLine.quantity.mod(2), orderLine.quantity.abs(), orderLine.unitPrice.floor(), orderLine.unitPrice.ceil(), orderLine.unitPrice.round(), orderLine.quantity.sqrt())
            .from(orderLine)
            .fetch();
    }

    public void moreText() {
        q.select(customer.name.substring(1), customer.name.substring(1, 3), customer.name.indexOf("a"), customer.name.nullif("x"), customer.name.coalesce("x"), customer.name.coalesce(customer.email))
            .from(customer)
            .fetch();
    }

    public void moreDates() {
        q.select(order.placedAt.yearMonth(), order.placedAt.dayOfWeek(), order.placedAt.minute(), order.placedAt.second())
            .from(order)
            .fetch();
    }

    public void now() {
        q.select(order.id)
            .from(order)
            .where(order.placedAt.before(DateTimeExpression.currentTimestamp(LocalDateTime.class)))
            .fetch();
    }

    public void anyElement() {
        q.selectFrom(order).where(order.lines.any().sku.eq("a")).fetch();
    }

    public void containsElement() {
        q.select(order.id).from(order, orderLine).where(order.lines.contains(orderLine)).fetch();
    }

    public void startsWithPath() {
        q.selectFrom(customer)
            .where(customer.email.startsWith(customer.name), customer.email.contains(customer.name))
            .fetch();
    }

    public void minus() {
        q.select(orderLine.quantity.divide(2), orderLine.quantity.subtract(orderLine.unitPrice))
            .from(orderLine)
            .fetch();
    }

    public void countOfProjection() {
        q.select(Projections.tuple(order.id, order.status)).from(order).fetchCount();
    }

    public void countOfTwo() {
        q.select(order.status, order.id).from(order).fetchCount();
    }

    public void countOfOne() {
        q.select(order.status).from(order).fetchCount();
    }

    public void countOfGroups() {
        q.select(order.status).from(order).groupBy(order.status).fetchCount();
    }

    public void manyToManyJoin() {
        q.select(order.id).from(order).join(order.tags, tag).where(tag.label.eq("a")).fetch();
    }

    public void manyToManyLeftJoin() {
        q.select(order.id).from(order).leftJoin(order.tags, tag).fetch();
    }

    public void manyToManyOn() {
        q.select(order.id).from(order).leftJoin(order.tags, tag).on(tag.label.eq("a")).fetch();
    }

    public void manyToManyInverse() {
        q.select(tag.id).from(tag).join(tag.orders, order).where(order.status.isNull()).fetch();
    }

    public void manyToManyOwnTable() {
        q.select(order.id)
            .from(order)
            .join(order.watchers, customer)
            .where(customer.name.eq("a"))
            .fetch();
    }

    public void manyToManyId() {
        q.select(order.id).from(order).join(order.tags, tag).where(tag.id.eq(1L)).fetch();
    }

    public void manyToManyFetch() {
        q.selectFrom(order).leftJoin(order.tags, tag).fetchJoin().fetch();
    }

    public void manyToManyAny() {
        q.select(order.id).from(order).where(order.tags.any().label.eq("a")).fetch();
    }

    public void manyToManyContains() {
        q.select(order.id).from(order, tag).where(order.tags.contains(tag)).fetch();
    }

    public void manyToManyEmpty() {
        q.select(order.id).from(order).where(order.tags.isEmpty()).fetch();
    }

    public void manyToManySize() {
        q.select(order.id).from(order).where(order.tags.size().gt(1)).fetch();
    }

    public void oneToManyColumn() {
        q.select(order.id)
            .from(order)
            .join(order.payments, payment)
            .where(payment.amount.gt(1L))
            .fetch();
    }

    public void oneToManyTable() {
        q.select(order.id)
            .from(order)
            .leftJoin(order.parcels, parcel)
            .where(parcel.weight.gt(1))
            .fetch();
    }

    public void elements() {
        q.select(order.id, note).from(order).join(order.notes, note).where(note.eq("a")).fetch();
    }

    public void elementsContain() {
        q.select(order.id).from(order).where(order.codes.contains("a")).fetch();
    }

    public void elementsAny() {
        q.select(order.id).from(order).where(order.codes.any().eq("a")).fetch();
    }

    public void elementsEmpty() {
        q.select(order.id).from(order).where(order.codes.isNotEmpty()).fetch();
    }

    public void singleTable() {
        q.selectFrom(payment).where(payment.amount.gt(1L)).fetch();
    }

    public void singleTableChild() {
        q.selectFrom(cardPayment).where(cardPayment.cardNumber.eq("a")).fetch();
    }

    public void singleTableChildColumn() {
        q.select(cardPayment.amount).from(cardPayment).fetch();
    }

    public void singleTableOther() {
        q.select(bankPayment.id).from(bankPayment).where(bankPayment.payer.name.eq("a")).fetch();
    }

    public void singleTableEntityJoin() {
        q.select(order.id)
            .from(order)
            .leftJoin(cardPayment).on(cardPayment.id.eq(order.id))
            .fetch();
    }

    public void singleTableType() {
        q.select(payment.id).from(payment).where(payment.instanceOf(CardPayment.class)).fetch();
    }

    public void singleTableAs() {
        q.select(payment.id)
            .from(payment)
            .where(payment.as(QCardPayment.class).cardNumber.eq("a"))
            .fetch();
    }

    public void singleTableUpdate() {
        q.update(cardPayment).set(cardPayment.amount, 1L).where(cardPayment.id.eq(1L)).execute();
    }

    public void singleTableDelete() {
        q.delete(cardPayment).where(cardPayment.amount.eq(1L)).execute();
    }

    public void joined() {
        q.selectFrom(parcel).where(parcel.weight.gt(1)).fetch();
    }

    public void joinedColumn() {
        q.select(parcel.weight).from(parcel).fetch();
    }

    public void joinedChild() {
        q.selectFrom(coldParcel)
            .where(coldParcel.temperature.lt(1), coldParcel.weight.gt(1))
            .fetch();
    }

    public void joinedChildColumn() {
        q.select(coldParcel.temperature).from(coldParcel).fetch();
    }

    public void joinedChildParent() {
        q.select(coldParcel.weight, coldParcel.id)
            .from(coldParcel)
            .orderBy(coldParcel.createdAt.desc())
            .fetch();
    }

    public void joinedChildCount() {
        q.select(coldParcel.count()).from(coldParcel).fetch();
    }

    public void joinedChildJoin() {
        q.select(order.id)
            .from(order)
            .leftJoin(giftParcel).on(giftParcel.id.eq(order.id))
            .where(giftParcel.ribbon.eq("a"))
            .fetch();
    }

    public void joinedAssociation() {
        q.select(order.id).from(order).join(order.parcels, parcel).where(parcel.id.eq(1L)).fetch();
    }

    public void templateNow() {
        q.update(order).set(order.placedAt, Expressions.dateTimeTemplate(LocalDateTime.class, "CURRENT_TIMESTAMP"))
            .execute();
    }

    public void idOfIn() {
        q.select(order.id)
            .from(order)
            .where(order.customer.in(JPAExpressions.selectFrom(customer)
            .where(customer.active.isTrue())))
            .fetch();
    }

    public void childOfOneTable() {
        q.select(profile.motto)
            .from(profile)
            .leftJoin(profile.lastCard, cardPayment)
            .where(cardPayment.amount.gt(1L))
            .fetch();
    }

    public void childOfOneTableImplicit() {
        q.select(profile.motto).from(profile).where(profile.lastCard.cardNumber.eq("a")).fetch();
    }

    public void childOfOneTableFetch() {
        q.selectFrom(profile).join(profile.lastCard, cardPayment).fetchJoin().fetch();
    }

    public void childOfTables() {
        q.select(profile.motto)
            .from(profile)
            .leftJoin(profile.lastGift, giftParcel)
            .where(giftParcel.weight.gt(1))
            .fetch();
    }

    public void childOfTablesInner() {
        q.select(profile.motto)
            .from(profile)
            .join(profile.lastGift, giftParcel)
            .where(giftParcel.weight.gt(1), giftParcel.ribbon.eq("a"))
            .fetch();
    }

    public void childOfTablesOn() {
        q.select(profile.motto)
            .from(profile)
            .leftJoin(profile.lastGift, giftParcel).on(giftParcel.weight.gt(1))
            .fetch();
    }

    public void childOfTablesImplicit() {
        q.select(profile.motto).from(profile).where(profile.lastGift.weight.gt(1)).fetch();
    }

    public void childOfTablesEntityJoin() {
        q.select(profile.motto)
            .from(profile)
            .leftJoin(giftParcel).on(giftParcel.id.eq(profile.lastGift.id))
            .where(giftParcel.weight.gt(1))
            .fetch();
    }

    public void childOfTablesUnused() {
        q.select(profile.motto).from(profile).leftJoin(profile.lastGift, giftParcel).fetch();
    }

    public void childOfTablesFetch() {
        q.selectFrom(profile).leftJoin(profile.lastGift, giftParcel).fetchJoin().fetch();
    }

    public void parentOfTables() {
        q.select(profile.motto)
            .from(profile)
            .leftJoin(profile.lastParcel, parcel)
            .where(parcel.weight.gt(1))
            .fetch();
    }

    public void linkInner() {
        q.select(order.id).from(order).join(order.tags, tag).on(tag.label.eq("a")).fetch();
    }

    public void linkInSubquery() {
        q.select(tag.id)
            .from(tag)
            .where(JPAExpressions.selectOne()
            .from(order)
            .join(order.tags, otherTag)
            .where(otherTag.eq(tag)).exists())
            .fetch();
    }

    public void linkThenJoin() {
        q.select(tag.id)
            .from(tag)
            .join(tag.orders, order)
            .join(order.customer, customer)
            .where(customer.name.eq("a"))
            .fetch();
    }

    public void leftJoinUnused() {
        q.selectFrom(order).leftJoin(order.customer, customer).fetch();
    }

    public void leftJoinUnusedCount() {
        q.select(order.count()).from(order).leftJoin(order.customer, customer).fetch();
    }

    public void leftJoinOnlyId() {
        q.select(customer.id).from(order).leftJoin(order.customer, customer).fetch();
    }

    public void leftJoinOnlyOn() {
        q.select(order.id).from(order).leftJoin(order.customer, customer).on(customer.active.isTrue()).fetch();
    }

    public void leftJoinUnusedThenJoin() {
        q.select(orderLine.id).from(orderLine).leftJoin(orderLine.order, order).leftJoin(order.customer, customer).where(customer.name.eq("a")).fetch();
    }

    public void leftJoinUnusedEntity() {
        q.select(order.id).from(order).leftJoin(customer).on(customer.id.eq(order.customer.id)).fetch();
    }

    public void leftJoinUnusedCollection() {
        q.select(order.id).from(order).leftJoin(order.lines, orderLine).fetch();
    }

    public void leftJoinTwoUnused() {
        q.select(orderLine.id).from(orderLine).leftJoin(orderLine.order, order).leftJoin(order.customer, customer).fetch();
    }

    public void existsEntity() {
        q.select(order.id).from(order).where(JPAExpressions.selectFrom(customer).where(customer.eq(order.customer)).exists()).fetch();
    }

    public void eqEntityQuery() {
        q.select(order.id).from(order).where(order.customer.eq(JPAExpressions.selectFrom(customer).where(customer.id.eq(1L)))).fetch();
    }

    public void restrictedChild() {
        q.select(order.id).from(order).join(order.payments, payment).join(profile).on(profile.lastCard.id.eq(payment.id)).fetch();
    }

    public void constantNames() {
        q.selectFrom(auditLog).where(auditLog.order.id.eq(1L)).fetch();
    }

    public void schemaJoin() {
        q.select(order.id).from(order).join(auditLog).on(auditLog.order.eq(order)).fetch();
    }

    public void schemaDelete() {
        q.delete(auditLog).where(auditLog.id.eq(1L)).execute();
    }

    public void schemaUpdate() {
        q.update(auditLog).set(auditLog.text, "a").execute();
    }

    public void deleteWithCollections() {
        q.delete(order).where(order.status.eq(OrderStatus.PAID)).execute();
    }

    public void deleteAllWithCollections() {
        q.delete(order).execute();
    }

    public void deleteInverseLink() {
        q.delete(tag).where(tag.id.eq(1L)).execute();
    }
}

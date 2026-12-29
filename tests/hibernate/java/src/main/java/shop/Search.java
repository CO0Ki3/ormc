package shop;

import static shop.Conditions.hasStatus;
import static shop.QCustomer.customer;
import static shop.QOrder.order;
import static shop.QOrderLine.orderLine;

import com.querydsl.core.BooleanBuilder;
import com.querydsl.core.types.OrderSpecifier;
import com.querydsl.core.types.Predicate;
import com.querydsl.core.types.dsl.BooleanExpression;
import com.querydsl.jpa.JPAExpressions;
import com.querydsl.jpa.impl.JPAQuery;
import com.querydsl.jpa.impl.JPAQueryFactory;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** Queries that depend on their arguments. */
public class Search {
    private final JPAQueryFactory queryFactory;

    public Search(JPAQueryFactory queryFactory) {
        this.queryFactory = queryFactory;
    }

    public List<Order> helpers(String name, OrderStatus status) {
        return queryFactory.selectFrom(order)
            .join(order.customer, customer).fetchJoin()
            .where(nameContains(name), hasStatus(status))
            .orderBy(order.id.desc())
            .fetch();
    }

    private BooleanExpression nameContains(String name) {
        if (name == null || name.isBlank()) {
            return null;
        }
        return customer.name.contains(name);
    }

    public List<Order> builder(String email, OrderStatus status) {
        BooleanBuilder where = new BooleanBuilder();
        if (email != null) {
            where.and(order.customer.email.eq(email));
        }
        if (status != null) {
            where.and(order.status.eq(status));
        }
        return queryFactory.selectFrom(order).where(where).fetch();
    }

    public List<Order> alternatives(String email, OrderStatus status) {
        BooleanBuilder any = new BooleanBuilder(order.id.gt(0L));
        any.andAnyOf(
            email == null ? null : order.customer.email.eq(email),
            status == null ? null : order.status.eq(status));
        return queryFactory.selectFrom(order).where(any, order.placedAt.isNotNull()).fetch();
    }

    public List<Order> steps(boolean newestFirst, boolean withLines, List<OrderStatus> statuses) {
        JPAQuery<Order> query = queryFactory.selectFrom(order).where(order.status.in(statuses));
        if (withLines) {
            query.leftJoin(order.lines, orderLine).fetchJoin();
        }
        if (newestFirst) {
            query.orderBy(order.placedAt.desc());
        } else {
            query.orderBy(order.placedAt.asc());
        }
        return query.fetch();
    }

    public List<Order> byStatus(OrderStatus status) {
        return queryFactory.selectFrom(order).where(open(status)).orderBy(sort(status)).fetch();
    }

    private Predicate open(OrderStatus status) {
        if (status == null) {
            return null;
        }
        switch (status) {
            case PLACED:
            case PAID:
                return order.placedAt.isNotNull();
            case SHIPPED:
                return order.placedAt.isNull();
            default:
                return order.id.lt(0L);
        }
    }

    private OrderSpecifier<?> sort(OrderStatus status) {
        return status == OrderStatus.PAID ? order.placedAt.desc() : order.id.asc();
    }

    public List<Order> chained(String email, Long after) {
        BooleanExpression condition = order.status.isNotNull();
        if (email != null) {
            condition = condition.and(order.customer.email.eq(email));
        }
        if (after != null) {
            condition = condition.and(order.id.gt(after));
        }
        return queryFactory.selectFrom(order).where(condition).limit(20).fetch();
    }

    public List<Order> array(String email, Long after) {
        List<Predicate> all = new ArrayList<>();
        if (email != null) {
            all.add(order.customer.email.eq(email));
        }
        if (Objects.nonNull(after)) {
            all.add(order.id.gt(after));
        }
        return queryFactory.selectFrom(order).where(all.toArray(new Predicate[0])).fetch();
    }

    public List<Order> early(Long id) {
        if (id == null) {
            return List.of();
        }
        return queryFactory.selectFrom(order).where(order.id.eq(id)).fetch();
    }

    public List<Order> subquery(String sku, Integer least) {
        return queryFactory.selectFrom(order)
            .where(JPAExpressions.selectOne().from(orderLine)
                .where(orderLine.order.eq(order), sku == null ? null : orderLine.sku.eq(sku), atLeast(least))
                .exists())
            .fetch();
    }

    private static BooleanExpression atLeast(Integer least) {
        return least != null ? orderLine.quantity.goe(least) : null;
    }

    public long page(String email) {
        BooleanExpression mine = email == null ? null : order.customer.email.eq(email);
        List<Order> content = queryFactory.selectFrom(order).where(mine).offset(0).limit(10).fetch();
        Long total = queryFactory.select(order.count()).from(order).where(mine).fetchOne();
        return content.size() + total;
    }
}

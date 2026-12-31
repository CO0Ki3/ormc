package shop;

import static shop.QOrder.order;

import com.querydsl.core.BooleanBuilder;
import com.querydsl.core.types.ExpressionUtils;
import com.querydsl.core.types.Predicate;
import com.querydsl.core.types.dsl.BooleanExpression;
import com.querydsl.jpa.impl.JPAQuery;
import com.querydsl.jpa.impl.JPAQueryFactory;
import jakarta.persistence.EntityManager;
import jakarta.persistence.criteria.CriteriaBuilder;
import java.util.ArrayList;
import java.util.List;

/** Loops that add a condition in every round. */
public class Loops {
    private final JPAQueryFactory query;
    private final EntityManager manager;

    public Loops(JPAQueryFactory query, EntityManager manager) {
        this.query = query;
        this.manager = manager;
    }

    public List<Order> either(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder();
        for (Long id : ids) {
            any.or(order.id.eq(id));
        }
        return query.selectFrom(order).where(any).fetch();
    }

    public List<Order> eitherBesides(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder();
        for (Long id : ids) {
            any.or(order.id.eq(id));
        }
        return query.selectFrom(order).where(order.status.eq(OrderStatus.PAID), any).fetch();
    }

    public List<Order> eitherAfterOne(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder(order.status.eq(OrderStatus.PAID));
        for (Long id : ids) {
            any.or(order.id.eq(id));
        }
        return query.selectFrom(order).where(any, order.id.gt(5L)).fetch();
    }

    public List<Order> eitherInAnd(List<Long> ids) {
        BooleanBuilder all = new BooleanBuilder(order.status.eq(OrderStatus.PAID));
        BooleanBuilder any = new BooleanBuilder();
        ids.forEach(id -> any.or(order.id.eq(id)));
        all.and(any);
        return query.selectFrom(order).where(all).fetch();
    }

    public List<Order> all(List<Long> ids) {
        BooleanBuilder all = new BooleanBuilder();
        for (Long id : ids) {
            all.and(order.id.ne(id));
        }
        return query.selectFrom(order).where(all, order.status.eq(OrderStatus.PAID)).fetch();
    }

    public List<Order> bothInEither(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder();
        for (Long id : ids) {
            any.or(order.id.eq(id).and(order.status.eq(OrderStatus.PAID)));
        }
        return query.selectFrom(order).where(any).fetch();
    }

    public List<Order> eitherInAll(List<Long> ids) {
        BooleanBuilder all = new BooleanBuilder();
        for (Long id : ids) {
            all.and(order.id.eq(id).or(order.status.eq(OrderStatus.PAID)));
        }
        return query.selectFrom(order).where(all).fetch();
    }

    public List<Order> twoInEachRound(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder();
        for (Long id : ids) {
            any.or(order.id.eq(id));
            any.or(order.customer.id.eq(id));
        }
        return query.selectFrom(order).where(any).fetch();
    }

    public List<Order> chainInEachRound(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder();
        for (Long id : ids) {
            any.or(order.id.eq(id)).or(order.customer.id.eq(id));
        }
        return query.selectFrom(order).where(any, order.status.eq(OrderStatus.PAID)).fetch();
    }

    public List<Order> flatInEachRound(List<Long> ids) {
        BooleanBuilder any = new BooleanBuilder(order.status.eq(OrderStatus.PAID));
        for (Long id : ids) {
            any.or(order.id.eq(id).or(order.customer.id.eq(id)));
        }
        return query.selectFrom(order).where(any).fetch();
    }

    public List<Order> onTheQuery(List<Long> ids) {
        JPAQuery<Order> found = query.selectFrom(order);
        for (Long id : ids) {
            found.where(order.id.ne(id));
        }
        return found.where(order.status.eq(OrderStatus.PAID)).fetch();
    }

    public List<Order> listOfConditions(List<Long> ids) {
        List<BooleanExpression> all = new ArrayList<>();
        for (Long id : ids) {
            all.add(order.id.ne(id));
        }
        return query.selectFrom(order).where(all.toArray(new Predicate[0])).fetch();
    }

    public List<Order> anyOfList(List<Long> ids) {
        List<Predicate> any = new ArrayList<>();
        for (Long id : ids) {
            any.add(order.id.eq(id));
        }
        return query.selectFrom(order).where(ExpressionUtils.anyOf(any), order.status.eq(OrderStatus.PAID)).fetch();
    }

    public List<Order> listOfValues(List<Long> ids) {
        List<Long> next = new ArrayList<>();
        for (Long id : ids) {
            next.add(id + 1);
        }
        return query.selectFrom(order).where(order.id.in(next)).fetch();
    }

    public List<Order> criteriaEither(List<Long> ids) {
        CriteriaBuilder builder = manager.getCriteriaBuilder();
        var found = builder.createQuery(Order.class);
        var root = found.from(Order.class);
        List<jakarta.persistence.criteria.Predicate> any = new ArrayList<>();
        for (Long id : ids) {
            any.add(builder.equal(root.get("id"), id));
        }
        found.select(root).where(
            builder.equal(root.get("status"), OrderStatus.PAID),
            builder.or(any.toArray(new jakarta.persistence.criteria.Predicate[0])));
        return manager.createQuery(found).getResultList();
    }

    public List<Order> criteriaAll(List<Long> ids) {
        CriteriaBuilder builder = manager.getCriteriaBuilder();
        var found = builder.createQuery(Order.class);
        var root = found.from(Order.class);
        List<jakarta.persistence.criteria.Predicate> all = new ArrayList<>();
        for (Long id : ids) {
            all.add(builder.notEqual(root.get("id"), id));
        }
        found.select(root).where(all.toArray(new jakarta.persistence.criteria.Predicate[0]));
        return manager.createQuery(found).getResultList();
    }

    public List<Order> criteriaValues(List<Long> ids) {
        CriteriaBuilder builder = manager.getCriteriaBuilder();
        var found = builder.createQuery(Order.class);
        var root = found.from(Order.class);
        CriteriaBuilder.In<Long> in = builder.in(root.get("id"));
        for (Long id : ids) {
            in.value(id);
        }
        found.select(root).where(in);
        return manager.createQuery(found).getResultList();
    }
}

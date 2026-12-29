package shop;

import static shop.QOrder.order;

import com.querydsl.core.BooleanBuilder;
import com.querydsl.jpa.impl.JPAQueryFactory;
import java.util.List;

class Search {
    private final JPAQueryFactory query;

    List<Order> find(String email, OrderStatus status) {
        BooleanBuilder where = new BooleanBuilder();
        if (email != null) {
            where.and(order.customer.email.eq(email));
        }
        if (status != null) {
            where.and(order.status.eq(status));
        }
        return query.selectFrom(order).where(where).orderBy(order.placedAt.desc()).fetch();
    }
}

package shop;

import static shop.QOrder.order;

import com.querydsl.core.types.dsl.BooleanExpression;

final class Conditions {
    private Conditions() {}

    static BooleanExpression hasStatus(OrderStatus status) {
        return status == null ? null : order.status.eq(status);
    }
}

package shop;

import org.springframework.data.jpa.domain.Specification;

/** Conditions that callers put together. */
final class OrderSpecs {
    private OrderSpecs() {}

    static Specification<Order> hasStatus(OrderStatus status) {
        return (order, query, cb) -> status == null ? null : cb.equal(order.get("status"), status);
    }

    static Specification<Order> boughtBy(String name) {
        return (order, query, cb) -> cb.equal(order.join("customer").get("name"), name);
    }

    static Specification<Order> placed() {
        return (order, query, cb) -> cb.isNotNull(order.get("placedAt"));
    }
}

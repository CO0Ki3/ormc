package shop;

import static shop.OrderSpecs.boughtBy;
import static shop.OrderSpecs.hasStatus;
import static shop.OrderSpecs.placed;

import java.util.List;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.domain.Specification;

/** Uses a repository with specifications. */
public class SpecifiedOrders {
    private final OrderFinder orders;

    public SpecifiedOrders(OrderFinder orders) {
        this.orders = orders;
    }

    public List<Order> one(OrderStatus status) {
        return orders.findAll(hasStatus(status));
    }

    public List<Order> both(OrderStatus status) {
        return orders.findAll(Specification.where(hasStatus(status)).and(placed()));
    }

    public List<Order> either(OrderStatus status) {
        return orders.findAll(hasStatus(status).or(placed()));
    }

    public List<Order> negated() {
        return orders.findAll(Specification.not(placed()));
    }

    public List<Order> steps(String name, OrderStatus status) {
        Specification<Order> all = Specification.where(null);
        if (name != null) {
            all = all.and(boughtBy(name));
        }
        if (status != null) {
            all = all.and(hasStatus(status));
        }
        return orders.findAll(all);
    }

    public long count() {
        return orders.count(placed());
    }

    public boolean exists() {
        return orders.exists(placed());
    }

    public Object single() {
        return orders.findOne(placed());
    }

    public Object page(OrderStatus status) {
        return orders.findAll(hasStatus(status), PageRequest.of(1, 10));
    }

    public Object pageFromOutside(OrderStatus status, Pageable page) {
        return orders.findAll(hasStatus(status), page);
    }
}

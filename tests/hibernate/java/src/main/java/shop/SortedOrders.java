package shop;

import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Pageable;
import org.springframework.data.domain.Sort;
import org.springframework.data.domain.Sort.Direction;

/** Asks for orders. The part of a name before the _ is the method of the repository. */
public class SortedOrders {
    private static final Sort NEWEST = Sort.by(Direction.DESC, "placedAt");

    private final SortedOrderRepository orders;

    public SortedOrders(SortedOrderRepository orders) {
        this.orders = orders;
    }

    public Object findByStatus_one(OrderStatus status) {
        return orders.findByStatus(status, Sort.by("placedAt"));
    }

    public Object findByStatus_none(OrderStatus status) {
        return orders.findByStatus(status, Sort.unsorted());
    }

    public Object findByStatus_several(OrderStatus status) {
        return orders.findByStatus(status, Sort.by(Sort.Order.desc("placedAt"), Sort.Order.asc("id")));
    }

    public Object findByStatus_direction(OrderStatus status) {
        return orders.findByStatus(status, Sort.by(Direction.DESC, "status", "id"));
    }

    public Object findByStatus_and(OrderStatus status) {
        return orders.findByStatus(status, Sort.by("status").descending().and(Sort.by("id")));
    }

    public Object readByStatus_path(OrderStatus status) {
        return orders.readByStatus(status, Sort.by("customer.name"));
    }

    public Object readByStatus_key(OrderStatus status) {
        return orders.readByStatus(status, Sort.by("customer.id"));
    }

    public Object readByStatus_association(OrderStatus status) {
        return orders.readByStatus(status, Sort.by("customer"));
    }

    public Object readByStatus_ignoreCase(OrderStatus status) {
        return orders.readByStatus(status, Sort.by(Sort.Order.asc("customer.name").ignoreCase()));
    }

    public Object findByIdGreaterThan_none(boolean first) {
        return orders.findByIdGreaterThan(1L, PageRequest.of(first ? 0 : 1, 10));
    }

    public Object findByIdGreaterThan_constant(boolean first) {
        return orders.findByIdGreaterThan(1L, PageRequest.of(first ? 0 : 1, 10, NEWEST));
    }

    public Object findByIdGreaterThan_direction(boolean first) {
        return orders.findByIdGreaterThan(1L, PageRequest.of(first ? 0 : 1, 10, Direction.ASC, "status"));
    }

    public Object findByIdGreaterThan_choice(boolean first, boolean newest) {
        Sort sort = newest ? NEWEST : Sort.by("id");
        return orders.findByIdGreaterThan(1L, PageRequest.of(first ? 0 : 1, 10, sort));
    }

    public Object findByIdGreaterThan_rebuilt(boolean first) {
        Pageable from = PageRequest.of(first ? 0 : 1, 10);
        return orders.findByIdGreaterThan(1L, PageRequest.of(from.getPageNumber(), from.getPageSize(), Sort.by("status")));
    }

    public Object findByCustomerNameOrderByIdDesc_path(String name) {
        return orders.findByCustomerNameOrderByIdDesc(name, Sort.by("customer.email"));
    }

    public Object findByCustomerNameOrderByIdDesc_one(String name) {
        return orders.findByCustomerNameOrderByIdDesc(name, Sort.by("placedAt"));
    }

    public Object findByCustomerNameOrderByIdDesc_same(String name) {
        return orders.findByCustomerNameOrderByIdDesc(name, Sort.by("id"));
    }

    public Object joined_same() {
        return orders.joined(1L, PageRequest.of(1, 10, Sort.by("id")));
    }

    public Object written_one() {
        return orders.written(1L, NEWEST);
    }

    public Object written_path() {
        return orders.written(1L, Sort.by("customer.name"));
    }

    public Object written_ignoreCase() {
        return orders.written(1L, Sort.by(Sort.Order.desc("status").ignoreCase()));
    }

    public Object joined_alias() {
        return orders.joined(1L, PageRequest.of(1, 10, Sort.by("c.name")));
    }

    public Object joined_property() {
        return orders.joined(1L, PageRequest.of(1, 10, Sort.by("placedAt")));
    }

    public Object joined_path() {
        return orders.joined(1L, PageRequest.of(1, 10, Sort.by("customer.name")));
    }

    public Object findByIdLessThan_first() {
        return orders.findByIdLessThan(1L, Pageable.ofSize(10));
    }

    public Object nativePage_none(boolean first) {
        return orders.nativePage("PAID", PageRequest.of(first ? 0 : 1, 10));
    }

    public Object nativePage_sorted() {
        return orders.nativePage("PAID", PageRequest.of(1, 10, Sort.by("placed_at").descending().and(Sort.by("id"))));
    }

    public Object nativeCounted_none(boolean first) {
        return orders.nativeCounted("PAID", PageRequest.of(first ? 0 : 1, 10));
    }

    public Object nativeCounted_sorted() {
        return orders.nativeCounted("PAID", PageRequest.of(1, 10, Sort.by("status")));
    }

    public Object nativeLocked_none(boolean first) {
        return orders.nativeLocked("PAID", PageRequest.of(first ? 0 : 1, 10));
    }

    public Object nativeGroups_none(boolean first) {
        return orders.nativeGroups(PageRequest.of(first ? 0 : 1, 10));
    }
}

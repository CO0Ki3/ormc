package shop;

import jakarta.persistence.EntityManager;
import jakarta.persistence.LockModeType;
import jakarta.persistence.Tuple;
import jakarta.persistence.TypedQuery;
import jakarta.persistence.criteria.CriteriaBuilder;
import jakarta.persistence.criteria.CriteriaDelete;
import jakarta.persistence.criteria.CriteriaQuery;
import jakarta.persistence.criteria.CriteriaUpdate;
import jakarta.persistence.criteria.Join;
import jakarta.persistence.criteria.JoinType;
import jakarta.persistence.criteria.Predicate;
import jakarta.persistence.criteria.Root;
import jakarta.persistence.criteria.Subquery;
import java.util.ArrayList;
import java.util.List;

/** Queries that an entity manager gets as text, or from the criteria API. */
public class Entities {
    private static final String BY_STATUS = "select o from Order o where o.status = :status";
    private final EntityManager em;

    public Entities(EntityManager em) {
        this.em = em;
    }

    public List<Order> text(OrderStatus status) {
        return em.createQuery(BY_STATUS, Order.class).setParameter("status", status).getResultList();
    }

    public List<Order> page() {
        return em.createQuery("select o from Order o order by o.id desc", Order.class)
            .setFirstResult(20).setMaxResults(10).getResultList();
    }

    public List<Order> firstOnly() {
        return em.createQuery("select o from Order o", Order.class).setMaxResults(1).getResultList();
    }

    public List<Order> locked() {
        return em.createQuery("select o from Order o", Order.class)
            .setLockMode(LockModeType.PESSIMISTIC_WRITE).getResultList();
    }

    public int change(OrderStatus status) {
        return em.createQuery("update Order o set o.status = :status where o.placedAt is null")
            .setParameter("status", status).executeUpdate();
    }

    public List<?> sql(String name) {
        return em.createNativeQuery("select id from customers where full_name = :name")
            .setParameter("name", name).getResultList();
    }

    public List<Order> textInSteps(String name, OrderStatus status) {
        String text = "select o from Order o join o.customer c where 1 = 1";
        if (name != null) {
            text += " and c.name = :name";
        }
        if (status != null) {
            text += " and o.status = :status";
        }
        TypedQuery<Order> query = em.createQuery(text, Order.class);
        if (name != null) {
            query.setParameter("name", name);
        }
        if (status != null) {
            query.setParameter("status", status);
        }
        return query.getResultList();
    }

    public List<Order> textBuilder(String name, boolean newest) {
        StringBuilder text = new StringBuilder("select o from Order o");
        if (name != null) {
            text.append(" where o.customer.name = :name");
        }
        text.append(" order by o.id").append(newest ? " desc" : " asc");
        TypedQuery<Order> query = em.createQuery(text.toString(), Order.class);
        if (name != null) {
            query.setParameter("name", name);
        }
        return query.getResultList();
    }

    public List<Order> criteria() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        query.select(order).where(cb.equal(order.get("status"), OrderStatus.PAID)).orderBy(cb.desc(order.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaPredicates(String name, OrderStatus status, Long least) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        List<Predicate> all = new ArrayList<>();
        if (name != null && !name.isBlank()) {
            all.add(cb.like(cb.lower(order.get("customer").get("name")), "%" + name.toLowerCase() + "%"));
        }
        if (status != null) {
            all.add(cb.equal(order.get("status"), status));
        }
        if (least != null) {
            all.add(cb.greaterThanOrEqualTo(order.get("id"), least));
        }
        query.where(cb.and(all.toArray(new Predicate[0])));
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Order> criteriaArray(OrderStatus status) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        List<Predicate> all = new ArrayList<>();
        all.add(cb.isNotNull(order.get("placedAt")));
        if (status != null) {
            all.add(cb.notEqual(order.get("status"), status));
        }
        query.where(all.toArray(new Predicate[0]));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaConjunction(OrderStatus status) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        Predicate where = cb.conjunction();
        if (status != null) {
            where = cb.and(where, cb.equal(order.get("status"), status));
        }
        query.where(where);
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaJoins() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        Join<Order, Customer> customer = order.join("customer");
        Join<Order, OrderLine> line = order.join("lines", JoinType.LEFT);
        query.select(order).distinct(true)
            .where(cb.or(cb.equal(customer.get("name"), "a"), cb.gt(line.get("quantity"), 1)), cb.isTrue(customer.get("active")));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaFetch() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        order.fetch("customer", JoinType.LEFT);
        query.select(order);
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaComparisons() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        query.where(
            cb.between(order.get("id"), 1L, 9L), cb.lessThan(order.get("id"), 8L), cb.not(cb.equal(order.get("id"), 5L)),
            order.get("status").in(OrderStatus.PAID, OrderStatus.PLACED), cb.isNull(order.get("placedAt")),
            order.get("customer").isNotNull(), cb.equal(order.get("customer").get("id"), 1L), cb.isEmpty(order.get("lines")));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaIn(List<OrderStatus> statuses) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        query.where(order.get("status").in(statuses));
        return em.createQuery(query).getResultList();
    }

    public long criteriaCount() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Long> query = cb.createQuery(Long.class);
        Root<Order> order = query.from(Order.class);
        query.select(cb.count(order)).where(cb.equal(order.get("status"), OrderStatus.PAID));
        return em.createQuery(query).getSingleResult();
    }

    public List<Tuple> criteriaGroups() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Tuple> query = cb.createTupleQuery();
        Root<OrderLine> line = query.from(OrderLine.class);
        query.multiselect(line.get("sku"), cb.sum(line.get("quantity")), cb.countDistinct(line.get("order")))
            .groupBy(line.get("sku")).having(cb.gt(cb.sum(line.get("quantity")), 5));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaSubquery(String sku) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        Subquery<Long> lines = query.subquery(Long.class);
        Root<OrderLine> line = lines.from(OrderLine.class);
        lines.select(line.get("id")).where(cb.equal(line.get("order"), order), cb.equal(line.get("sku"), sku));
        query.where(cb.exists(lines));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaDisjunction(OrderStatus status) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        List<Predicate> any = new ArrayList<>();
        if (status != null) {
            any.add(cb.equal(order.get("status"), status));
        }
        query.where(cb.or(any.toArray(new Predicate[0])), cb.disjunction());
        return em.createQuery(query).getResultList();
    }

    public List<Tuple> criteriaGroupsInOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Tuple> query = cb.createTupleQuery();
        Root<Order> order = query.from(Order.class);
        query.groupBy(order.get("status"), order.get("customer").get("name"))
            .multiselect(cb.count(order), order.get("customer").get("name"))
            .orderBy(cb.asc(order.get("customer").get("name")), cb.desc(cb.count(order)));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaWhereTwice() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        query.where(cb.isNull(order.get("status")));
        query.where(cb.isNull(order.get("placedAt")));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaFunctions() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        query.where(
            cb.equal(cb.function("date_format", String.class, order.get("placedAt"), cb.literal("%Y")), "2026"),
            cb.like(cb.concat(cb.trim(order.get("customer").get("name")), "x"), "a%", '!'),
            cb.equal(cb.coalesce(order.get("customer").get("email"), "none"), "b"),
            cb.gt(cb.length(order.get("customer").get("email")), 3),
            cb.isMember("a", order.get("codes")), cb.isFalse(order.get("customer").get("active")),
            cb.greaterThan(cb.sum(order.get("id"), 1L), 2L));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaInValues() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        CriteriaBuilder.In<OrderStatus> in = cb.in(order.get("status"));
        in.value(OrderStatus.PAID).value(OrderStatus.PLACED);
        query.where(in, cb.not(order.get("id").in(1L, 2L)));
        return em.createQuery(query).getResultList();
    }

    public List<Order> criteriaInQuery() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Order> query = cb.createQuery(Order.class);
        Root<Order> order = query.from(Order.class);
        Subquery<Long> ids = query.subquery(Long.class);
        Root<OrderLine> line = ids.from(OrderLine.class);
        ids.select(line.get("order").get("id"));
        query.where(order.get("id").in(ids));
        return em.createQuery(query).getResultList();
    }

    public int criteriaUpdate() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaUpdate<Order> update = cb.createCriteriaUpdate(Order.class);
        Root<Order> order = update.from(Order.class);
        update.set("status", OrderStatus.PAID).where(cb.equal(order.get("id"), 1L));
        return em.createQuery(update).executeUpdate();
    }

    public int criteriaDelete() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaDelete<OrderLine> delete = cb.createCriteriaDelete(OrderLine.class);
        Root<OrderLine> line = delete.from(OrderLine.class);
        delete.where(cb.equal(line.get("sku"), "a"));
        return em.createQuery(delete).executeUpdate();
    }

    public List<?> nativeFirst() {
        return em.createNativeQuery("select id from orders").setMaxResults(5).getResultList();
    }

    public List<?> nativeMiddle() {
        return em.createNativeQuery("select id from orders;").setFirstResult(3).setMaxResults(5).getResultList();
    }

    public List<?> nativeRest() {
        return em.createNativeQuery("select id from orders").setFirstResult(3).getResultList();
    }

    public List<?> nativeLimited(boolean few) {
        var query = em.createNativeQuery("select id from orders where status = 'PAID' for update");
        if (few) {
            query.setMaxResults(5);
        }
        return query.getResultList();
    }

    public List<Order> orInOrAsText() {
        return em.createQuery("select o from Order o where o.id = 1 or (o.id = 2 or o.id = 3)", Order.class).getResultList();
    }

    public List<Order> andInAndAsText() {
        return em.createQuery("select o from Order o where o.id = 1 and (o.id = 2 and o.id = 3)", Order.class).getResultList();
    }

    public List<Order> bracketsForNothing() {
        return em.createQuery("select o from Order o where (o.id = 1) or ((o.id = 2 and o.id = 3))", Order.class).getResultList();
    }

    public List<Order> criteriaAndInAnd() {
        var builder = em.getCriteriaBuilder();
        var found = builder.createQuery(Order.class);
        var root = found.from(Order.class);
        var later = builder.and(builder.equal(root.get("id"), 2L), builder.equal(root.get("id"), 3L));
        found.where(builder.equal(root.get("id"), 1L), builder.and(builder.equal(root.get("id"), 4L), later));
        return em.createQuery(found).getResultList();
    }

    public List<Order> criteriaOrInOr() {
        var builder = em.getCriteriaBuilder();
        var found = builder.createQuery(Order.class);
        var root = found.from(Order.class);
        var later = builder.or(builder.equal(root.get("id"), 2L), builder.equal(root.get("id"), 3L));
        found.where(builder.or(builder.equal(root.get("id"), 1L), later, builder.equal(root.get("id"), 4L)));
        return em.createQuery(found).getResultList();
    }

    public List<Order> bracketsAroundAll() {
        return em.createQuery("select o from Order o where (o.id = 1 and (o.id = 2)) and not (o.id = 3)", Order.class).getResultList();
    }

    public List<Order> joinOnIdAsText() {
        return em.createQuery("select o from Order o join o.customer c on c.id > 1 and c.name = 'a' where c.id < 9", Order.class).getResultList();
    }

    public List<Order> criteriaJoinOnId() {
        var builder = em.getCriteriaBuilder();
        var found = builder.createQuery(Order.class);
        var root = found.from(Order.class);
        var customer = root.<Order, Customer>join("customer");
        customer.on(builder.gt(customer.<Long>get("id"), 1L), builder.equal(customer.get("name"), "a"));
        found.where(builder.lt(customer.<Long>get("id"), 9L));
        return em.createQuery(found).getResultList();
    }

    public List<Order> joinOnBothWaysAsText() {
        return em.createQuery("select o from Order o join o.customer c on c.id = o.customer.id", Order.class).getResultList();
    }

    public List<Boolean> bracketsInSelect() {
        return em.createQuery("select (count(o) > 0) from Order o where (o.id = 1)", Boolean.class).getResultList();
    }

    public List<Boolean> conditionInSelect() {
        return em.createQuery("select count(o) > 0 from Order o", Boolean.class).getResultList();
    }

    public List<Integer> bracketsInCase() {
        return em.createQuery("select case when (o.id = 1) then 1 when ((o.id = 2) or o.id = 3) then 2 else 3 end from Order o", Integer.class).getResultList();
    }

    public List<Order> bracketsInOrder() {
        return em.createQuery("select o from Order o order by case when (o.id = 1) then 0 else 1 end, (o.id)", Order.class).getResultList();
    }
}

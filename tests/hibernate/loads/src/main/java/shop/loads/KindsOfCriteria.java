package shop.loads;

import jakarta.persistence.EntityManager;
import jakarta.persistence.criteria.CriteriaBuilder;
import jakarta.persistence.criteria.CriteriaQuery;
import jakarta.persistence.criteria.Join;
import jakarta.persistence.criteria.JoinType;
import jakarta.persistence.criteria.Root;
import java.util.List;

/** The same for the criteria API. */
public class KindsOfCriteria {
    private final EntityManager em;

    public KindsOfCriteria(EntityManager em) {
        this.em = em;
    }

    public List<Purchase> plainWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        query.select(root).where(cb.equal(root.get("giftFor").get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        query.select(root).where(cb.equal(root.get("giftFor").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        query.select(root).where(cb.isNull(root.get("giftFor")));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        query.select(root).orderBy(cb.asc(root.get("giftFor").get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        Join<Object, Object> joined = root.join("giftFor", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("giftFor")), cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        Join<Object, Object> joined = root.join("giftFor", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("giftFor").get("name"), "x")).orderBy(cb.asc(joined.get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        Join<Object, Object> joined = root.join("giftFor");
        query.select(root).where(cb.equal(root.get("giftFor").get("name"), "x")).orderBy(cb.asc(joined.get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        Join<Object, Object> joined = root.join("giftFor");
        query.select(root).where(cb.isNotNull(root.get("giftFor")), cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        root.fetch("giftFor", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("giftFor").get("name"), "x"), cb.isNotNull(root.get("giftFor")));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        root.fetch("giftFor", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Purchase> plainJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        Join<Object, Object> joined = root.join("giftFor", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Purchase> plainJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        Join<Object, Object> joined = root.join("giftFor", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).where(cb.equal(root.get("purchase").get("total"), 1));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).where(cb.equal(root.get("purchase").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).where(cb.isNull(root.get("purchase")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).orderBy(cb.asc(root.get("purchase").get("total")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("purchase", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("purchase")), cb.equal(joined.get("total"), 1));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("purchase", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("purchase").get("total"), 1)).orderBy(cb.asc(joined.get("total")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("purchase");
        query.select(root).where(cb.equal(root.get("purchase").get("total"), 1)).orderBy(cb.asc(joined.get("total")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("purchase");
        query.select(root).where(cb.isNotNull(root.get("purchase")), cb.equal(joined.get("total"), 1));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        root.fetch("purchase", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("purchase").get("total"), 1), cb.isNotNull(root.get("purchase")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        root.fetch("purchase", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Refund> requiredJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("purchase", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("total"), 1));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("purchase", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).where(cb.equal(root.get("region").get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).where(cb.equal(root.get("region").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).where(cb.isNull(root.get("region")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        query.select(root).orderBy(cb.asc(root.get("region").get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("region", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("region")), cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("region", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("region").get("name"), "x")).orderBy(cb.asc(joined.get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("region");
        query.select(root).where(cb.equal(root.get("region").get("name"), "x")).orderBy(cb.asc(joined.get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("region");
        query.select(root).where(cb.isNotNull(root.get("region")), cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        root.fetch("region", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("region").get("name"), "x"), cb.isNotNull(root.get("region")));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        root.fetch("region", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Refund> requiredKeyJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("region", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Refund> requiredKeyJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        Join<Object, Object> joined = root.join("region", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        query.select(root).where(cb.equal(root.get("coded").get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        query.select(root).where(cb.equal(root.get("coded").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        query.select(root).where(cb.isNull(root.get("coded")));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        query.select(root).orderBy(cb.asc(root.get("coded").get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        Join<Object, Object> joined = root.join("coded", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("coded")), cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        Join<Object, Object> joined = root.join("coded", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("coded").get("name"), "x")).orderBy(cb.asc(joined.get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        Join<Object, Object> joined = root.join("coded");
        query.select(root).where(cb.equal(root.get("coded").get("name"), "x")).orderBy(cb.asc(joined.get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        Join<Object, Object> joined = root.join("coded");
        query.select(root).where(cb.isNotNull(root.get("coded")), cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        root.fetch("coded", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("coded").get("name"), "x"), cb.isNotNull(root.get("coded")));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        root.fetch("coded", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Scan> otherColumnJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        Join<Object, Object> joined = root.join("coded", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Scan> otherColumnJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Scan> query = cb.createQuery(Scan.class);
        Root<Scan> root = query.from(Scan.class);
        Join<Object, Object> joined = root.join("coded", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Branch> embeddedWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Branch> query = cb.createQuery(Branch.class);
        Root<Branch> root = query.from(Branch.class);
        query.select(root).where(cb.equal(root.get("contact").get("via").get("name"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Branch> embeddedWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Branch> query = cb.createQuery(Branch.class);
        Root<Branch> root = query.from(Branch.class);
        query.select(root).where(cb.equal(root.get("contact").get("via").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Branch> embeddedIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Branch> query = cb.createQuery(Branch.class);
        Root<Branch> root = query.from(Branch.class);
        query.select(root).where(cb.isNull(root.get("contact").get("via")));
        return em.createQuery(query).getResultList();
    }

    public List<Branch> embeddedOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Branch> query = cb.createQuery(Branch.class);
        Root<Branch> root = query.from(Branch.class);
        query.select(root).orderBy(cb.asc(root.get("contact").get("via").get("name")));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        query.select(root).where(cb.equal(root.get("card").get("number"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        query.select(root).where(cb.equal(root.get("card").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        query.select(root).where(cb.isNull(root.get("card")));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        query.select(root).orderBy(cb.asc(root.get("card").get("number")));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        Join<Object, Object> joined = root.join("card", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("card")), cb.equal(joined.get("number"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        Join<Object, Object> joined = root.join("card", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("card").get("number"), "x")).orderBy(cb.asc(joined.get("number")));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        Join<Object, Object> joined = root.join("card");
        query.select(root).where(cb.equal(root.get("card").get("number"), "x")).orderBy(cb.asc(joined.get("number")));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        Join<Object, Object> joined = root.join("card");
        query.select(root).where(cb.isNotNull(root.get("card")), cb.equal(joined.get("number"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        root.fetch("card", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("card").get("number"), "x"), cb.isNotNull(root.get("card")));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        root.fetch("card", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Member> otherSideJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        Join<Object, Object> joined = root.join("card", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("number"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Member> otherSideJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Member> query = cb.createQuery(Member.class);
        Root<Member> root = query.from(Member.class);
        Join<Object, Object> joined = root.join("card", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        query.select(root).where(cb.equal(root.get("safeKey").get("shape"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        query.select(root).where(cb.equal(root.get("safeKey").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        query.select(root).where(cb.isNull(root.get("safeKey")));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        query.select(root).orderBy(cb.asc(root.get("safeKey").get("shape")));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        Join<Object, Object> joined = root.join("safeKey", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("safeKey")), cb.equal(joined.get("shape"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        Join<Object, Object> joined = root.join("safeKey", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("safeKey").get("shape"), "x")).orderBy(cb.asc(joined.get("shape")));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        Join<Object, Object> joined = root.join("safeKey");
        query.select(root).where(cb.equal(root.get("safeKey").get("shape"), "x")).orderBy(cb.asc(joined.get("shape")));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        Join<Object, Object> joined = root.join("safeKey");
        query.select(root).where(cb.isNotNull(root.get("safeKey")), cb.equal(joined.get("shape"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        root.fetch("safeKey", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("safeKey").get("shape"), "x"), cb.isNotNull(root.get("safeKey")));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        root.fetch("safeKey", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Safe> requiredOtherSideJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        Join<Object, Object> joined = root.join("safeKey", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("shape"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Safe> requiredOtherSideJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Safe> query = cb.createQuery(Safe.class);
        Root<Safe> root = query.from(Safe.class);
        Join<Object, Object> joined = root.join("safeKey", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        query.select(root).where(cb.equal(root.get("letter").get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        query.select(root).where(cb.equal(root.get("letter").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        query.select(root).where(cb.isNull(root.get("letter")));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        query.select(root).orderBy(cb.asc(root.get("letter").get("text")));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        Join<Object, Object> joined = root.join("letter", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("letter")), cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        Join<Object, Object> joined = root.join("letter", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("letter").get("text"), "x")).orderBy(cb.asc(joined.get("text")));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        Join<Object, Object> joined = root.join("letter");
        query.select(root).where(cb.equal(root.get("letter").get("text"), "x")).orderBy(cb.asc(joined.get("text")));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        Join<Object, Object> joined = root.join("letter");
        query.select(root).where(cb.isNotNull(root.get("letter")), cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        root.fetch("letter", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("letter").get("text"), "x"), cb.isNotNull(root.get("letter")));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        root.fetch("letter", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Invoice> sameKeyJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        Join<Object, Object> joined = root.join("letter", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Invoice> sameKeyJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Invoice> query = cb.createQuery(Invoice.class);
        Root<Invoice> root = query.from(Invoice.class);
        Join<Object, Object> joined = root.join("letter", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedWhere() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        query.select(root).where(cb.equal(root.get("offer").get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedWhereId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        query.select(root).where(cb.equal(root.get("offer").get("id"), 1L));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedIsNull() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        query.select(root).where(cb.isNull(root.get("offer")));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedOrder() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        query.select(root).orderBy(cb.asc(root.get("offer").get("text")));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedJoinedAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        Join<Object, Object> joined = root.join("offer", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(root.get("offer")), cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedJoinedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        Join<Object, Object> joined = root.join("offer", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("offer").get("text"), "x")).orderBy(cb.asc(joined.get("text")));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedInnerAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        Join<Object, Object> joined = root.join("offer");
        query.select(root).where(cb.equal(root.get("offer").get("text"), "x")).orderBy(cb.asc(joined.get("text")));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedInnerAndIt() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        Join<Object, Object> joined = root.join("offer");
        query.select(root).where(cb.isNotNull(root.get("offer")), cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedFetchedAndPath() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        root.fetch("offer", JoinType.LEFT);
        query.select(root).where(cb.equal(root.get("offer").get("text"), "x"), cb.isNotNull(root.get("offer")));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        root.fetch("offer", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Ad> restrictedJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        Join<Object, Object> joined = root.join("offer", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Ad> restrictedJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Ad> query = cb.createQuery(Ad.class);
        Root<Ad> root = query.from(Ad.class);
        Join<Object, Object> joined = root.join("offer", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Catalog> listFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Catalog> query = cb.createQuery(Catalog.class);
        Root<Catalog> root = query.from(Catalog.class);
        root.fetch("pages", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Catalog> listJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Catalog> query = cb.createQuery(Catalog.class);
        Root<Catalog> root = query.from(Catalog.class);
        Join<Object, Object> joined = root.join("pages", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("title"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Catalog> listJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Catalog> query = cb.createQuery(Catalog.class);
        Root<Catalog> root = query.from(Catalog.class);
        Join<Object, Object> joined = root.join("pages", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Board> restrictedListFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Board> query = cb.createQuery(Board.class);
        Root<Board> root = query.from(Board.class);
        root.fetch("notices", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Board> restrictedListJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Board> query = cb.createQuery(Board.class);
        Root<Board> root = query.from(Board.class);
        Join<Object, Object> joined = root.join("notices", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Board> restrictedListJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Board> query = cb.createQuery(Board.class);
        Root<Board> root = query.from(Board.class);
        Join<Object, Object> joined = root.join("notices", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Display> linkFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Display> query = cb.createQuery(Display.class);
        Root<Display> root = query.from(Display.class);
        root.fetch("labels", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Display> linkJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Display> query = cb.createQuery(Display.class);
        Root<Display> root = query.from(Display.class);
        Join<Object, Object> joined = root.join("labels", JoinType.LEFT);
        query.select(root).where(cb.equal(joined.get("text"), "x"));
        return em.createQuery(query).getResultList();
    }

    public List<Display> linkJoinedId() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Display> query = cb.createQuery(Display.class);
        Root<Display> root = query.from(Display.class);
        Join<Object, Object> joined = root.join("labels", JoinType.LEFT);
        query.select(root).where(cb.isNotNull(joined.get("id"))).orderBy(cb.asc(joined.get("id")));
        return em.createQuery(query).getResultList();
    }

    public List<Display> valuesFetchPage() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Display> query = cb.createQuery(Display.class);
        Root<Display> root = query.from(Display.class);
        root.fetch("notes", JoinType.LEFT);
        query.select(root);
        return em.createQuery(query).setMaxResults(10).getResultList();
    }

    public List<Display> valuesJoined() {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Display> query = cb.createQuery(Display.class);
        Root<Display> root = query.from(Display.class);
        Join<Object, Object> joined = root.join("notes", JoinType.LEFT);
        query.select(root).where(cb.equal(joined, "x"));
        return em.createQuery(query).getResultList();
    }
}

package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** An association that is always there. */
public interface RequiredKind extends JpaRepository<Refund, Long> {
    @Query("select r.purchase from Refund r")
    List<Object> select();

    @Query("select r.purchase.id from Refund r")
    List<Object> selectId();

    @Query("select r.purchase.total from Refund r")
    List<Object> selectProperty();

    @Query("select r, r.purchase from Refund r")
    List<Object> selectBoth();

    @Query("select r from Refund r where r.purchase.total = 1")
    List<Refund> where();

    @Query("select r from Refund r where r.purchase.id = 1")
    List<Refund> whereId();

    @Query("select r from Refund r where r.purchase = ?1")
    List<Refund> whereSame(Purchase other);

    @Query("select r from Refund r where r.purchase in ?1")
    List<Refund> whereAmong(List<Purchase> others);

    @Query("select r from Refund r where r.purchase is null")
    List<Refund> isNull();

    @Query("select r from Refund r where r.purchase is not null")
    List<Refund> isNotNull();

    @Query("select r from Refund r order by r.purchase.total")
    List<Refund> orderByProperty();

    @Query("select r from Refund r order by r.purchase.id")
    List<Refund> orderById();

    @Query("select r from Refund r order by r.purchase")
    List<Refund> orderByIt();

    @Query("select count(r.purchase) from Refund r")
    List<Object> countOfIt();

    @Query("select count(distinct r.purchase) from Refund r")
    List<Object> countDistinct();

    @Query("select r.purchase.total, count(r) from Refund r group by r.purchase.total")
    List<Object> groupByProperty();

    @Query("select r.purchase.id, count(r) from Refund r group by r.purchase.id")
    List<Object> groupById();

    @Query("select r.purchase, count(r) from Refund r group by r.purchase")
    List<Object> groupByIt();

    @Query("select r.purchase, count(r) from Refund r where r.purchase.total = 1 group by r.purchase order by count(r) desc, r.purchase.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(r) from Refund r group by r.purchase order by r.purchase.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(r) from Refund r join r.purchase a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select r.purchase from Refund r where r.purchase.id > 1 order by r.purchase.id")
    List<Object> selectAndOrderById();

    @Query("select r from Refund r left join r.purchase a where r.purchase is null")
    List<Refund> joinedIsNull();

    @Query("select r from Refund r left join r.purchase a where r.purchase.total = 1 order by a.total")
    List<Refund> joinedAndPath();

    @Query("select r from Refund r left join r.purchase a where r.purchase is not null and a.total = 1")
    List<Refund> joinedAndIt();

    @Query("select r from Refund r left join fetch r.purchase where r.purchase.total = 1 and r.purchase is not null")
    List<Refund> fetchedAndPath();

    @Query("select r from Refund r join fetch r.purchase where r.purchase.id = 1 order by r.purchase.total")
    List<Refund> fetchedAndPathId();

    @Query("select t from Purchase t where t.id in (select r.purchase.id from Refund r where r.purchase.total = 1)")
    List<Purchase> subquery();

    @Query("select r from Refund r join fetch r.purchase")
    List<Refund> fetch();

    @Query("select r from Refund r left join fetch r.purchase")
    List<Refund> fetchLeft();

    @Query("select distinct r from Refund r join fetch r.purchase")
    List<Refund> fetchDistinct();

    @Query("select a from Refund r join r.purchase a")
    List<Object> selectJoined();

    @Query("select a, r from Refund r left join r.purchase a")
    List<Object> selectJoinedBoth();

    @Query("select count(r) from Refund r join r.purchase a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Refund r left join r.purchase a")
    List<Object> countJoined();

    @Query("select r from Refund r join r.purchase a order by a.total")
    List<Refund> joinedOrder();

    @Query("select r from Refund r join fetch r.purchase order by r.id limit 5")
    List<Refund> fetchLimit();

    @Query("select r from Refund r join r.purchase a where a.total = 1")
    List<Refund> joined();

    @Query("select r from Refund r left join r.purchase a where a.id is null")
    List<Refund> joinedId();

    @Query("select r from Refund r left join r.purchase a where a is null")
    List<Refund> joinedIt();

    @Query("select r from Refund r left join r.purchase a order by a.id")
    List<Refund> joinedIdOrder();

    @Query("select r from Refund r left join r.purchase a on a.total = 1 where a.id is not null")
    List<Refund> joinedOn();

    @Query("select r from Refund r left join r.purchase a where a.id = 1 and a.total = 1 order by a.id")
    List<Refund> joinedBoth();

    @Query("select r from Refund r join fetch r.purchase a where a.total = 1")
    List<Refund> fetchWhere();

    @Query("select r from Refund r join fetch r.purchase a where a.id = 1")
    List<Refund> fetchWhereId();

    @Query("select r from Refund r left join fetch r.purchase a order by a.total, a.id")
    List<Refund> fetchOrder();

    @Query("select a.id from Refund r join r.purchase a")
    List<Object> selectJoinedId();

    @Query("select r from Refund r join fetch r.purchase")
    List<Refund> fetchPage(Pageable page);

    @Query(value = "select r from Refund r left join fetch r.purchase", countQuery = "select count(r) from Refund r")
    org.springframework.data.domain.Page<Refund> fetchPageAndTotal(Pageable page);

    @Query("select r from Refund r join r.purchase a")
    org.springframework.data.domain.Page<Refund> joinedPage(Pageable page);

    List<Refund> findByPurchaseTotal(int value);

    List<Refund> findByPurchaseId(long id);

    List<Refund> findByPurchase(Purchase other);

    List<Refund> findByPurchaseIn(List<Purchase> others);

    List<Refund> findByPurchaseIsNull();

    List<Refund> findByPurchaseIsNotNull();

    List<Refund> findByPurchaseIsNotNullAndPurchaseTotal(int value);

    List<Refund> findByPurchaseIdAndPurchaseTotal(long id, int value);

    List<Refund> findByPurchaseTotalAndPurchaseIsNotNull(int value);

    List<Refund> findByPurchaseIsNotNullOrderByPurchaseTotalAsc();

    List<Refund> findByPurchaseOrderByPurchaseTotalAsc(Purchase other);

    List<Refund> findByPurchaseTotalIsNull();

    List<Refund> findByPurchaseTotalOrId(int value, long id);

    List<Refund> findByOrderByPurchaseTotalAsc();

    List<Refund> findByOrderByPurchaseIdAsc();

    List<Refund> findByPurchaseTotalOrderByPurchaseTotalAsc(int value);

    boolean existsByPurchaseTotal(int value);

    long countByPurchaseTotal(int value);

    long countByPurchaseId(long id);

    org.springframework.data.domain.Page<Refund> findPageByPurchaseTotal(int value, Pageable page);

    void deleteByPurchaseTotal(int value);

    @EntityGraph(attributePaths = "purchase")
    List<Refund> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "purchase")
    List<Refund> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "purchase")
    List<Refund> findTop3ByIdGreaterThan(long id);
}

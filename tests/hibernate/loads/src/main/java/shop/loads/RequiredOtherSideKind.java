package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** The key is in the table of the other entity, which is always there. */
public interface RequiredOtherSideKind extends JpaRepository<Safe, Long> {
    @Query("select s.safeKey from Safe s")
    List<Object> select();

    @Query("select s.safeKey.id from Safe s")
    List<Object> selectId();

    @Query("select s.safeKey.shape from Safe s")
    List<Object> selectProperty();

    @Query("select s, s.safeKey from Safe s")
    List<Object> selectBoth();

    @Query("select s from Safe s where s.safeKey.shape = 'x'")
    List<Safe> where();

    @Query("select s from Safe s where s.safeKey.id = 1")
    List<Safe> whereId();

    @Query("select s from Safe s where s.safeKey = ?1")
    List<Safe> whereSame(SafeKey other);

    @Query("select s from Safe s where s.safeKey in ?1")
    List<Safe> whereAmong(List<SafeKey> others);

    @Query("select s from Safe s where s.safeKey is null")
    List<Safe> isNull();

    @Query("select s from Safe s where s.safeKey is not null")
    List<Safe> isNotNull();

    @Query("select s from Safe s order by s.safeKey.shape")
    List<Safe> orderByProperty();

    @Query("select s from Safe s order by s.safeKey.id")
    List<Safe> orderById();

    @Query("select s from Safe s order by s.safeKey")
    List<Safe> orderByIt();

    @Query("select count(s.safeKey) from Safe s")
    List<Object> countOfIt();

    @Query("select count(distinct s.safeKey) from Safe s")
    List<Object> countDistinct();

    @Query("select s.safeKey.shape, count(s) from Safe s group by s.safeKey.shape")
    List<Object> groupByProperty();

    @Query("select s.safeKey.id, count(s) from Safe s group by s.safeKey.id")
    List<Object> groupById();

    @Query("select s.safeKey, count(s) from Safe s group by s.safeKey")
    List<Object> groupByIt();

    @Query("select s.safeKey, count(s) from Safe s where s.safeKey.shape = 'x' group by s.safeKey order by count(s) desc, s.safeKey.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(s) from Safe s group by s.safeKey order by s.safeKey.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(s) from Safe s join s.safeKey a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select s.safeKey from Safe s where s.safeKey.id > 1 order by s.safeKey.id")
    List<Object> selectAndOrderById();

    @Query("select s from Safe s left join s.safeKey a where s.safeKey is null")
    List<Safe> joinedIsNull();

    @Query("select s from Safe s left join s.safeKey a where s.safeKey.shape = 'x' order by a.shape")
    List<Safe> joinedAndPath();

    @Query("select s from Safe s left join s.safeKey a where s.safeKey is not null and a.shape = 'x'")
    List<Safe> joinedAndIt();

    @Query("select s from Safe s left join fetch s.safeKey where s.safeKey.shape = 'x' and s.safeKey is not null")
    List<Safe> fetchedAndPath();

    @Query("select s from Safe s join fetch s.safeKey where s.safeKey.id = 1 order by s.safeKey.shape")
    List<Safe> fetchedAndPathId();

    @Query("select t from SafeKey t where t.id in (select s.safeKey.id from Safe s where s.safeKey.shape = 'x')")
    List<SafeKey> subquery();

    @Query("select s from Safe s join fetch s.safeKey")
    List<Safe> fetch();

    @Query("select s from Safe s left join fetch s.safeKey")
    List<Safe> fetchLeft();

    @Query("select distinct s from Safe s join fetch s.safeKey")
    List<Safe> fetchDistinct();

    @Query("select a from Safe s join s.safeKey a")
    List<Object> selectJoined();

    @Query("select a, s from Safe s left join s.safeKey a")
    List<Object> selectJoinedBoth();

    @Query("select count(s) from Safe s join s.safeKey a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Safe s left join s.safeKey a")
    List<Object> countJoined();

    @Query("select s from Safe s join s.safeKey a order by a.shape")
    List<Safe> joinedOrder();

    @Query("select s from Safe s join fetch s.safeKey order by s.id limit 5")
    List<Safe> fetchLimit();

    @Query("select s from Safe s join s.safeKey a where a.shape = 'x'")
    List<Safe> joined();

    @Query("select s from Safe s left join s.safeKey a where a.id is null")
    List<Safe> joinedId();

    @Query("select s from Safe s left join s.safeKey a where a is null")
    List<Safe> joinedIt();

    @Query("select s from Safe s left join s.safeKey a order by a.id")
    List<Safe> joinedIdOrder();

    @Query("select s from Safe s left join s.safeKey a on a.shape = 'x' where a.id is not null")
    List<Safe> joinedOn();

    @Query("select s from Safe s left join s.safeKey a where a.id = 1 and a.shape = 'x' order by a.id")
    List<Safe> joinedBoth();

    @Query("select s from Safe s join fetch s.safeKey a where a.shape = 'x'")
    List<Safe> fetchWhere();

    @Query("select s from Safe s join fetch s.safeKey a where a.id = 1")
    List<Safe> fetchWhereId();

    @Query("select s from Safe s left join fetch s.safeKey a order by a.shape, a.id")
    List<Safe> fetchOrder();

    @Query("select a.id from Safe s join s.safeKey a")
    List<Object> selectJoinedId();

    @Query("select s from Safe s join fetch s.safeKey")
    List<Safe> fetchPage(Pageable page);

    @Query(value = "select s from Safe s left join fetch s.safeKey", countQuery = "select count(s) from Safe s")
    org.springframework.data.domain.Page<Safe> fetchPageAndTotal(Pageable page);

    @Query("select s from Safe s join s.safeKey a")
    org.springframework.data.domain.Page<Safe> joinedPage(Pageable page);

    List<Safe> findBySafeKeyShape(String value);

    List<Safe> findBySafeKeyId(long id);

    List<Safe> findBySafeKey(SafeKey other);

    List<Safe> findBySafeKeyIn(List<SafeKey> others);

    List<Safe> findBySafeKeyIsNull();

    List<Safe> findBySafeKeyIsNotNull();

    List<Safe> findBySafeKeyIsNotNullAndSafeKeyShape(String value);

    List<Safe> findBySafeKeyIdAndSafeKeyShape(long id, String value);

    List<Safe> findBySafeKeyShapeAndSafeKeyIsNotNull(String value);

    List<Safe> findBySafeKeyIsNotNullOrderBySafeKeyShapeAsc();

    List<Safe> findBySafeKeyOrderBySafeKeyShapeAsc(SafeKey other);

    List<Safe> findBySafeKeyShapeIsNull();

    List<Safe> findBySafeKeyShapeOrId(String value, long id);

    List<Safe> findByOrderBySafeKeyShapeAsc();

    List<Safe> findByOrderBySafeKeyIdAsc();

    List<Safe> findBySafeKeyShapeOrderBySafeKeyShapeAsc(String value);

    boolean existsBySafeKeyShape(String value);

    long countBySafeKeyShape(String value);

    long countBySafeKeyId(long id);

    org.springframework.data.domain.Page<Safe> findPageBySafeKeyShape(String value, Pageable page);

    void deleteBySafeKeyShape(String value);

    @EntityGraph(attributePaths = "safeKey")
    List<Safe> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "safeKey")
    List<Safe> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "safeKey")
    List<Safe> findTop3ByIdGreaterThan(long id);
}

package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** An association whose key is never null. */
public interface RequiredKeyKind extends JpaRepository<Refund, Long> {
    @Query("select r.region from Refund r")
    List<Object> select();

    @Query("select r.region.id from Refund r")
    List<Object> selectId();

    @Query("select r.region.name from Refund r")
    List<Object> selectProperty();

    @Query("select r, r.region from Refund r")
    List<Object> selectBoth();

    @Query("select r from Refund r where r.region.name = 'x'")
    List<Refund> where();

    @Query("select r from Refund r where r.region.id = 1")
    List<Refund> whereId();

    @Query("select r from Refund r where r.region = ?1")
    List<Refund> whereSame(Region other);

    @Query("select r from Refund r where r.region in ?1")
    List<Refund> whereAmong(List<Region> others);

    @Query("select r from Refund r where r.region is null")
    List<Refund> isNull();

    @Query("select r from Refund r where r.region is not null")
    List<Refund> isNotNull();

    @Query("select r from Refund r order by r.region.name")
    List<Refund> orderByProperty();

    @Query("select r from Refund r order by r.region.id")
    List<Refund> orderById();

    @Query("select r from Refund r order by r.region")
    List<Refund> orderByIt();

    @Query("select count(r.region) from Refund r")
    List<Object> countOfIt();

    @Query("select count(distinct r.region) from Refund r")
    List<Object> countDistinct();

    @Query("select r.region.name, count(r) from Refund r group by r.region.name")
    List<Object> groupByProperty();

    @Query("select r.region.id, count(r) from Refund r group by r.region.id")
    List<Object> groupById();

    @Query("select r.region, count(r) from Refund r group by r.region")
    List<Object> groupByIt();

    @Query("select r.region, count(r) from Refund r where r.region.name = 'x' group by r.region order by count(r) desc, r.region.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(r) from Refund r group by r.region order by r.region.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(r) from Refund r join r.region a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select r.region from Refund r where r.region.id > 1 order by r.region.id")
    List<Object> selectAndOrderById();

    @Query("select r from Refund r left join r.region a where r.region is null")
    List<Refund> joinedIsNull();

    @Query("select r from Refund r left join r.region a where r.region.name = 'x' order by a.name")
    List<Refund> joinedAndPath();

    @Query("select r from Refund r left join r.region a where r.region is not null and a.name = 'x'")
    List<Refund> joinedAndIt();

    @Query("select r from Refund r left join fetch r.region where r.region.name = 'x' and r.region is not null")
    List<Refund> fetchedAndPath();

    @Query("select r from Refund r join fetch r.region where r.region.id = 1 order by r.region.name")
    List<Refund> fetchedAndPathId();

    @Query("select t from Region t where t.id in (select r.region.id from Refund r where r.region.name = 'x')")
    List<Region> subquery();

    @Query("select r from Refund r join fetch r.region")
    List<Refund> fetch();

    @Query("select r from Refund r left join fetch r.region")
    List<Refund> fetchLeft();

    @Query("select distinct r from Refund r join fetch r.region")
    List<Refund> fetchDistinct();

    @Query("select a from Refund r join r.region a")
    List<Object> selectJoined();

    @Query("select a, r from Refund r left join r.region a")
    List<Object> selectJoinedBoth();

    @Query("select count(r) from Refund r join r.region a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Refund r left join r.region a")
    List<Object> countJoined();

    @Query("select r from Refund r join r.region a order by a.name")
    List<Refund> joinedOrder();

    @Query("select r from Refund r join fetch r.region order by r.id limit 5")
    List<Refund> fetchLimit();

    @Query("select r from Refund r join r.region a where a.name = 'x'")
    List<Refund> joined();

    @Query("select r from Refund r left join r.region a where a.id is null")
    List<Refund> joinedId();

    @Query("select r from Refund r left join r.region a where a is null")
    List<Refund> joinedIt();

    @Query("select r from Refund r left join r.region a order by a.id")
    List<Refund> joinedIdOrder();

    @Query("select r from Refund r left join r.region a on a.name = 'x' where a.id is not null")
    List<Refund> joinedOn();

    @Query("select r from Refund r left join r.region a where a.id = 1 and a.name = 'x' order by a.id")
    List<Refund> joinedBoth();

    @Query("select r from Refund r join fetch r.region a where a.name = 'x'")
    List<Refund> fetchWhere();

    @Query("select r from Refund r join fetch r.region a where a.id = 1")
    List<Refund> fetchWhereId();

    @Query("select r from Refund r left join fetch r.region a order by a.name, a.id")
    List<Refund> fetchOrder();

    @Query("select a.id from Refund r join r.region a")
    List<Object> selectJoinedId();

    @Query("select r from Refund r join fetch r.region")
    List<Refund> fetchPage(Pageable page);

    @Query(value = "select r from Refund r left join fetch r.region", countQuery = "select count(r) from Refund r")
    org.springframework.data.domain.Page<Refund> fetchPageAndTotal(Pageable page);

    @Query("select r from Refund r join r.region a")
    org.springframework.data.domain.Page<Refund> joinedPage(Pageable page);

    List<Refund> findByRegionName(String value);

    List<Refund> findByRegionId(long id);

    List<Refund> findByRegion(Region other);

    List<Refund> findByRegionIn(List<Region> others);

    List<Refund> findByRegionIsNull();

    List<Refund> findByRegionIsNotNull();

    List<Refund> findByRegionIsNotNullAndRegionName(String value);

    List<Refund> findByRegionIdAndRegionName(long id, String value);

    List<Refund> findByRegionNameAndRegionIsNotNull(String value);

    List<Refund> findByRegionIsNotNullOrderByRegionNameAsc();

    List<Refund> findByRegionOrderByRegionNameAsc(Region other);

    List<Refund> findByRegionNameIsNull();

    List<Refund> findByRegionNameOrId(String value, long id);

    List<Refund> findByOrderByRegionNameAsc();

    List<Refund> findByOrderByRegionIdAsc();

    List<Refund> findByRegionNameOrderByRegionNameAsc(String value);

    boolean existsByRegionName(String value);

    long countByRegionName(String value);

    long countByRegionId(long id);

    org.springframework.data.domain.Page<Refund> findPageByRegionName(String value, Pageable page);

    void deleteByRegionName(String value);

    @EntityGraph(attributePaths = "region")
    List<Refund> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "region")
    List<Refund> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "region")
    List<Refund> findTop3ByIdGreaterThan(long id);
}

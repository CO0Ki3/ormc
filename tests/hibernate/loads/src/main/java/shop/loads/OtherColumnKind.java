package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** A key that refers to another column than the id. */
public interface OtherColumnKind extends JpaRepository<Scan, Long> {
    @Query("select s.coded from Scan s")
    List<Object> select();

    @Query("select s.coded.id from Scan s")
    List<Object> selectId();

    @Query("select s.coded.name from Scan s")
    List<Object> selectProperty();

    @Query("select s, s.coded from Scan s")
    List<Object> selectBoth();

    @Query("select s from Scan s where s.coded.name = 'x'")
    List<Scan> where();

    @Query("select s from Scan s where s.coded.id = 1")
    List<Scan> whereId();

    @Query("select s from Scan s where s.coded = ?1")
    List<Scan> whereSame(Coded other);

    @Query("select s from Scan s where s.coded in ?1")
    List<Scan> whereAmong(List<Coded> others);

    @Query("select s from Scan s where s.coded is null")
    List<Scan> isNull();

    @Query("select s from Scan s where s.coded is not null")
    List<Scan> isNotNull();

    @Query("select s from Scan s order by s.coded.name")
    List<Scan> orderByProperty();

    @Query("select s from Scan s order by s.coded.id")
    List<Scan> orderById();

    @Query("select s from Scan s order by s.coded")
    List<Scan> orderByIt();

    @Query("select count(s.coded) from Scan s")
    List<Object> countOfIt();

    @Query("select count(distinct s.coded) from Scan s")
    List<Object> countDistinct();

    @Query("select s.coded.name, count(s) from Scan s group by s.coded.name")
    List<Object> groupByProperty();

    @Query("select s.coded.id, count(s) from Scan s group by s.coded.id")
    List<Object> groupById();

    @Query("select s.coded, count(s) from Scan s group by s.coded")
    List<Object> groupByIt();

    @Query("select s.coded, count(s) from Scan s where s.coded.name = 'x' group by s.coded order by count(s) desc, s.coded.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(s) from Scan s group by s.coded order by s.coded.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(s) from Scan s join s.coded a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select s.coded from Scan s where s.coded.id > 1 order by s.coded.id")
    List<Object> selectAndOrderById();

    @Query("select s from Scan s left join s.coded a where s.coded is null")
    List<Scan> joinedIsNull();

    @Query("select s from Scan s left join s.coded a where s.coded.name = 'x' order by a.name")
    List<Scan> joinedAndPath();

    @Query("select s from Scan s left join s.coded a where s.coded is not null and a.name = 'x'")
    List<Scan> joinedAndIt();

    @Query("select s from Scan s left join fetch s.coded where s.coded.name = 'x' and s.coded is not null")
    List<Scan> fetchedAndPath();

    @Query("select s from Scan s join fetch s.coded where s.coded.id = 1 order by s.coded.name")
    List<Scan> fetchedAndPathId();

    @Query("select t from Coded t where t.id in (select s.coded.id from Scan s where s.coded.name = 'x')")
    List<Coded> subquery();

    @Query("select s from Scan s join fetch s.coded")
    List<Scan> fetch();

    @Query("select s from Scan s left join fetch s.coded")
    List<Scan> fetchLeft();

    @Query("select distinct s from Scan s join fetch s.coded")
    List<Scan> fetchDistinct();

    @Query("select a from Scan s join s.coded a")
    List<Object> selectJoined();

    @Query("select a, s from Scan s left join s.coded a")
    List<Object> selectJoinedBoth();

    @Query("select count(s) from Scan s join s.coded a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Scan s left join s.coded a")
    List<Object> countJoined();

    @Query("select s from Scan s join s.coded a order by a.name")
    List<Scan> joinedOrder();

    @Query("select s from Scan s join fetch s.coded order by s.id limit 5")
    List<Scan> fetchLimit();

    @Query("select s from Scan s join s.coded a where a.name = 'x'")
    List<Scan> joined();

    @Query("select s from Scan s left join s.coded a where a.id is null")
    List<Scan> joinedId();

    @Query("select s from Scan s left join s.coded a where a is null")
    List<Scan> joinedIt();

    @Query("select s from Scan s left join s.coded a order by a.id")
    List<Scan> joinedIdOrder();

    @Query("select s from Scan s left join s.coded a on a.name = 'x' where a.id is not null")
    List<Scan> joinedOn();

    @Query("select s from Scan s left join s.coded a where a.id = 1 and a.name = 'x' order by a.id")
    List<Scan> joinedBoth();

    @Query("select s from Scan s join fetch s.coded a where a.name = 'x'")
    List<Scan> fetchWhere();

    @Query("select s from Scan s join fetch s.coded a where a.id = 1")
    List<Scan> fetchWhereId();

    @Query("select s from Scan s left join fetch s.coded a order by a.name, a.id")
    List<Scan> fetchOrder();

    @Query("select a.id from Scan s join s.coded a")
    List<Object> selectJoinedId();

    @Query("select s from Scan s where s.coded.code = 'x'")
    List<Scan> whereKey();

    @Query("select s from Scan s order by s.coded.code")
    List<Scan> orderByKey();

    @Query("select s.coded.code from Scan s")
    List<Object> selectKey();

    @Query("select s from Scan s join fetch s.coded a where a.code = 'x'")
    List<Scan> fetchWhereKey();

    @Query("select s from Scan s join fetch s.coded")
    List<Scan> fetchPage(Pageable page);

    @Query(value = "select s from Scan s left join fetch s.coded", countQuery = "select count(s) from Scan s")
    org.springframework.data.domain.Page<Scan> fetchPageAndTotal(Pageable page);

    @Query("select s from Scan s join s.coded a")
    org.springframework.data.domain.Page<Scan> joinedPage(Pageable page);

    List<Scan> findByCodedCode(String value);

    List<Scan> findByCodedName(String value);

    List<Scan> findByCodedId(long id);

    List<Scan> findByCoded(Coded other);

    List<Scan> findByCodedIn(List<Coded> others);

    List<Scan> findByCodedIsNull();

    List<Scan> findByCodedIsNotNull();

    List<Scan> findByCodedIsNotNullAndCodedName(String value);

    List<Scan> findByCodedIdAndCodedName(long id, String value);

    List<Scan> findByCodedNameAndCodedIsNotNull(String value);

    List<Scan> findByCodedIsNotNullOrderByCodedNameAsc();

    List<Scan> findByCodedOrderByCodedNameAsc(Coded other);

    List<Scan> findByCodedNameIsNull();

    List<Scan> findByCodedNameOrId(String value, long id);

    List<Scan> findByOrderByCodedNameAsc();

    List<Scan> findByOrderByCodedIdAsc();

    List<Scan> findByCodedNameOrderByCodedNameAsc(String value);

    boolean existsByCodedName(String value);

    long countByCodedName(String value);

    long countByCodedId(long id);

    org.springframework.data.domain.Page<Scan> findPageByCodedName(String value, Pageable page);

    void deleteByCodedName(String value);

    @EntityGraph(attributePaths = "coded")
    List<Scan> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "coded")
    List<Scan> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "coded")
    List<Scan> findTop3ByIdGreaterThan(long id);
}

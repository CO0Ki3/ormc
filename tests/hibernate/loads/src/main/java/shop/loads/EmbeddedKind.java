package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** An association in an embedded value. */
public interface EmbeddedKind extends JpaRepository<Branch, Long> {
    @Query("select b.contact.via from Branch b")
    List<Object> select();

    @Query("select b.contact.via.id from Branch b")
    List<Object> selectId();

    @Query("select b.contact.via.name from Branch b")
    List<Object> selectProperty();

    @Query("select b, b.contact.via from Branch b")
    List<Object> selectBoth();

    @Query("select b from Branch b where b.contact.via.name = 'x'")
    List<Branch> where();

    @Query("select b from Branch b where b.contact.via.id = 1")
    List<Branch> whereId();

    @Query("select b from Branch b where b.contact.via = ?1")
    List<Branch> whereSame(Maker other);

    @Query("select b from Branch b where b.contact.via in ?1")
    List<Branch> whereAmong(List<Maker> others);

    @Query("select b from Branch b where b.contact.via is null")
    List<Branch> isNull();

    @Query("select b from Branch b where b.contact.via is not null")
    List<Branch> isNotNull();

    @Query("select b from Branch b order by b.contact.via.name")
    List<Branch> orderByProperty();

    @Query("select b from Branch b order by b.contact.via.id")
    List<Branch> orderById();

    @Query("select b from Branch b order by b.contact.via")
    List<Branch> orderByIt();

    @Query("select count(b.contact.via) from Branch b")
    List<Object> countOfIt();

    @Query("select count(distinct b.contact.via) from Branch b")
    List<Object> countDistinct();

    @Query("select b.contact.via.name, count(b) from Branch b group by b.contact.via.name")
    List<Object> groupByProperty();

    @Query("select b.contact.via.id, count(b) from Branch b group by b.contact.via.id")
    List<Object> groupById();

    @Query("select b.contact.via, count(b) from Branch b group by b.contact.via")
    List<Object> groupByIt();

    @Query("select b.contact.via, count(b) from Branch b where b.contact.via.name = 'x' group by b.contact.via order by count(b) desc, b.contact.via.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(b) from Branch b group by b.contact.via order by b.contact.via.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(b) from Branch b join b.contact.via a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select b.contact.via from Branch b where b.contact.via.id > 1 order by b.contact.via.id")
    List<Object> selectAndOrderById();

    @Query("select b from Branch b left join b.contact.via a where b.contact.via is null")
    List<Branch> joinedIsNull();

    @Query("select b from Branch b left join b.contact.via a where b.contact.via.name = 'x' order by a.name")
    List<Branch> joinedAndPath();

    @Query("select b from Branch b left join b.contact.via a where b.contact.via is not null and a.name = 'x'")
    List<Branch> joinedAndIt();

    @Query("select b from Branch b left join fetch b.contact.via where b.contact.via.name = 'x' and b.contact.via is not null")
    List<Branch> fetchedAndPath();

    @Query("select b from Branch b join fetch b.contact.via where b.contact.via.id = 1 order by b.contact.via.name")
    List<Branch> fetchedAndPathId();

    @Query("select t from Maker t where t.id in (select b.contact.via.id from Branch b where b.contact.via.name = 'x')")
    List<Maker> subquery();

    @Query("select b from Branch b join fetch b.contact.via")
    List<Branch> fetch();

    @Query("select b from Branch b left join fetch b.contact.via")
    List<Branch> fetchLeft();

    @Query("select distinct b from Branch b join fetch b.contact.via")
    List<Branch> fetchDistinct();

    @Query("select a from Branch b join b.contact.via a")
    List<Object> selectJoined();

    @Query("select a, b from Branch b left join b.contact.via a")
    List<Object> selectJoinedBoth();

    @Query("select count(b) from Branch b join b.contact.via a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Branch b left join b.contact.via a")
    List<Object> countJoined();

    @Query("select b from Branch b join b.contact.via a order by a.name")
    List<Branch> joinedOrder();

    @Query("select b from Branch b join fetch b.contact.via order by b.id limit 5")
    List<Branch> fetchLimit();

    @Query("select b from Branch b join b.contact.via a where a.name = 'x'")
    List<Branch> joined();

    @Query("select b from Branch b left join b.contact.via a where a.id is null")
    List<Branch> joinedId();

    @Query("select b from Branch b left join b.contact.via a where a is null")
    List<Branch> joinedIt();

    @Query("select b from Branch b left join b.contact.via a order by a.id")
    List<Branch> joinedIdOrder();

    @Query("select b from Branch b left join b.contact.via a on a.name = 'x' where a.id is not null")
    List<Branch> joinedOn();

    @Query("select b from Branch b left join b.contact.via a where a.id = 1 and a.name = 'x' order by a.id")
    List<Branch> joinedBoth();

    @Query("select b from Branch b join fetch b.contact.via a where a.name = 'x'")
    List<Branch> fetchWhere();

    @Query("select b from Branch b join fetch b.contact.via a where a.id = 1")
    List<Branch> fetchWhereId();

    @Query("select b from Branch b left join fetch b.contact.via a order by a.name, a.id")
    List<Branch> fetchOrder();

    @Query("select a.id from Branch b join b.contact.via a")
    List<Object> selectJoinedId();

    @Query("select b from Branch b join fetch b.contact.via")
    List<Branch> fetchPage(Pageable page);

    @Query(value = "select b from Branch b left join fetch b.contact.via", countQuery = "select count(b) from Branch b")
    org.springframework.data.domain.Page<Branch> fetchPageAndTotal(Pageable page);

    @Query("select b from Branch b join b.contact.via a")
    org.springframework.data.domain.Page<Branch> joinedPage(Pageable page);

    List<Branch> findByContactViaName(String value);

    List<Branch> findByContactViaId(long id);

    List<Branch> findByContactVia(Maker other);

    List<Branch> findByContactViaIn(List<Maker> others);

    List<Branch> findByContactViaIsNull();

    List<Branch> findByContactViaIsNotNull();

    List<Branch> findByContactViaIsNotNullAndContactViaName(String value);

    List<Branch> findByContactViaIdAndContactViaName(long id, String value);

    List<Branch> findByContactViaNameAndContactViaIsNotNull(String value);

    List<Branch> findByContactViaIsNotNullOrderByContactViaNameAsc();

    List<Branch> findByContactViaOrderByContactViaNameAsc(Maker other);

    List<Branch> findByContactViaNameIsNull();

    List<Branch> findByContactViaNameOrId(String value, long id);

    List<Branch> findByOrderByContactViaNameAsc();

    List<Branch> findByOrderByContactViaIdAsc();

    List<Branch> findByContactViaNameOrderByContactViaNameAsc(String value);

    boolean existsByContactViaName(String value);

    long countByContactViaName(String value);

    long countByContactViaId(long id);

    org.springframework.data.domain.Page<Branch> findPageByContactViaName(String value, Pageable page);

    void deleteByContactViaName(String value);
}

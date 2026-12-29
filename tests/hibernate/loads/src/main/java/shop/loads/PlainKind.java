package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** An association without anything special, to compare the others with. */
public interface PlainKind extends JpaRepository<Purchase, Long> {
    @Query("select p.giftFor from Purchase p")
    List<Object> select();

    @Query("select p.giftFor.id from Purchase p")
    List<Object> selectId();

    @Query("select p.giftFor.name from Purchase p")
    List<Object> selectProperty();

    @Query("select p, p.giftFor from Purchase p")
    List<Object> selectBoth();

    @Query("select p from Purchase p where p.giftFor.name = 'x'")
    List<Purchase> where();

    @Query("select p from Purchase p where p.giftFor.id = 1")
    List<Purchase> whereId();

    @Query("select p from Purchase p where p.giftFor = ?1")
    List<Purchase> whereSame(Buyer other);

    @Query("select p from Purchase p where p.giftFor in ?1")
    List<Purchase> whereAmong(List<Buyer> others);

    @Query("select p from Purchase p where p.giftFor is null")
    List<Purchase> isNull();

    @Query("select p from Purchase p where p.giftFor is not null")
    List<Purchase> isNotNull();

    @Query("select p from Purchase p order by p.giftFor.name")
    List<Purchase> orderByProperty();

    @Query("select p from Purchase p order by p.giftFor.id")
    List<Purchase> orderById();

    @Query("select p from Purchase p order by p.giftFor")
    List<Purchase> orderByIt();

    @Query("select count(p.giftFor) from Purchase p")
    List<Object> countOfIt();

    @Query("select count(distinct p.giftFor) from Purchase p")
    List<Object> countDistinct();

    @Query("select p.giftFor.name, count(p) from Purchase p group by p.giftFor.name")
    List<Object> groupByProperty();

    @Query("select p.giftFor.id, count(p) from Purchase p group by p.giftFor.id")
    List<Object> groupById();

    @Query("select p.giftFor, count(p) from Purchase p group by p.giftFor")
    List<Object> groupByIt();

    @Query("select p.giftFor, count(p) from Purchase p where p.giftFor.name = 'x' group by p.giftFor order by count(p) desc, p.giftFor.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(p) from Purchase p group by p.giftFor order by p.giftFor.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(p) from Purchase p join p.giftFor a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select p.giftFor from Purchase p where p.giftFor.id > 1 order by p.giftFor.id")
    List<Object> selectAndOrderById();

    @Query("select p from Purchase p left join p.giftFor a where p.giftFor is null")
    List<Purchase> joinedIsNull();

    @Query("select p from Purchase p left join p.giftFor a where p.giftFor.name = 'x' order by a.name")
    List<Purchase> joinedAndPath();

    @Query("select p from Purchase p left join p.giftFor a where p.giftFor is not null and a.name = 'x'")
    List<Purchase> joinedAndIt();

    @Query("select p from Purchase p left join fetch p.giftFor where p.giftFor.name = 'x' and p.giftFor is not null")
    List<Purchase> fetchedAndPath();

    @Query("select p from Purchase p join fetch p.giftFor where p.giftFor.id = 1 order by p.giftFor.name")
    List<Purchase> fetchedAndPathId();

    @Query("select t from Buyer t where t.id in (select p.giftFor.id from Purchase p where p.giftFor.name = 'x')")
    List<Buyer> subquery();

    @Query("select p from Purchase p join fetch p.giftFor")
    List<Purchase> fetch();

    @Query("select p from Purchase p left join fetch p.giftFor")
    List<Purchase> fetchLeft();

    @Query("select distinct p from Purchase p join fetch p.giftFor")
    List<Purchase> fetchDistinct();

    @Query("select a from Purchase p join p.giftFor a")
    List<Object> selectJoined();

    @Query("select a, p from Purchase p left join p.giftFor a")
    List<Object> selectJoinedBoth();

    @Query("select count(p) from Purchase p join p.giftFor a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Purchase p left join p.giftFor a")
    List<Object> countJoined();

    @Query("select p from Purchase p join p.giftFor a order by a.name")
    List<Purchase> joinedOrder();

    @Query("select p from Purchase p join fetch p.giftFor order by p.id limit 5")
    List<Purchase> fetchLimit();

    @Query("select p from Purchase p join p.giftFor a where a.name = 'x'")
    List<Purchase> joined();

    @Query("select p from Purchase p left join p.giftFor a where a.id is null")
    List<Purchase> joinedId();

    @Query("select p from Purchase p left join p.giftFor a where a is null")
    List<Purchase> joinedIt();

    @Query("select p from Purchase p left join p.giftFor a order by a.id")
    List<Purchase> joinedIdOrder();

    @Query("select p from Purchase p left join p.giftFor a on a.name = 'x' where a.id is not null")
    List<Purchase> joinedOn();

    @Query("select p from Purchase p left join p.giftFor a where a.id = 1 and a.name = 'x' order by a.id")
    List<Purchase> joinedBoth();

    @Query("select p from Purchase p join fetch p.giftFor a where a.name = 'x'")
    List<Purchase> fetchWhere();

    @Query("select p from Purchase p join fetch p.giftFor a where a.id = 1")
    List<Purchase> fetchWhereId();

    @Query("select p from Purchase p left join fetch p.giftFor a order by a.name, a.id")
    List<Purchase> fetchOrder();

    @Query("select a.id from Purchase p join p.giftFor a")
    List<Object> selectJoinedId();

    @Query("select p from Purchase p join fetch p.giftFor")
    List<Purchase> fetchPage(Pageable page);

    @Query(value = "select p from Purchase p left join fetch p.giftFor", countQuery = "select count(p) from Purchase p")
    org.springframework.data.domain.Page<Purchase> fetchPageAndTotal(Pageable page);

    @Query("select p from Purchase p join p.giftFor a")
    org.springframework.data.domain.Page<Purchase> joinedPage(Pageable page);

    List<Purchase> findByGiftForName(String value);

    List<Purchase> findByGiftForId(long id);

    List<Purchase> findByGiftFor(Buyer other);

    List<Purchase> findByGiftForIn(List<Buyer> others);

    List<Purchase> findByGiftForIsNull();

    List<Purchase> findByGiftForIsNotNull();

    List<Purchase> findByGiftForIsNotNullAndGiftForName(String value);

    List<Purchase> findByGiftForIdAndGiftForName(long id, String value);

    List<Purchase> findByGiftForNameAndGiftForIsNotNull(String value);

    List<Purchase> findByGiftForIsNotNullOrderByGiftForNameAsc();

    List<Purchase> findByGiftForOrderByGiftForNameAsc(Buyer other);

    List<Purchase> findByGiftForNameIsNull();

    List<Purchase> findByGiftForNameOrId(String value, long id);

    List<Purchase> findByOrderByGiftForNameAsc();

    List<Purchase> findByOrderByGiftForIdAsc();

    List<Purchase> findByGiftForNameOrderByGiftForNameAsc(String value);

    boolean existsByGiftForName(String value);

    long countByGiftForName(String value);

    long countByGiftForId(long id);

    org.springframework.data.domain.Page<Purchase> findPageByGiftForName(String value, Pageable page);

    void deleteByGiftForName(String value);

    @EntityGraph(attributePaths = "giftFor")
    List<Purchase> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "giftFor")
    List<Purchase> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "giftFor")
    List<Purchase> findTop3ByIdGreaterThan(long id);
}

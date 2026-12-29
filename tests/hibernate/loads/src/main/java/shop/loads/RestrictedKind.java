package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** The other entity has a condition of its own, and is always there. */
public interface RestrictedKind extends JpaRepository<Ad, Long> {
    @Query("select a.offer from Ad a")
    List<Object> select();

    @Query("select a.offer.id from Ad a")
    List<Object> selectId();

    @Query("select a.offer.text from Ad a")
    List<Object> selectProperty();

    @Query("select a, a.offer from Ad a")
    List<Object> selectBoth();

    @Query("select a from Ad a where a.offer.text = 'x'")
    List<Ad> where();

    @Query("select a from Ad a where a.offer.id = 1")
    List<Ad> whereId();

    @Query("select a from Ad a where a.offer = ?1")
    List<Ad> whereSame(Offer other);

    @Query("select a from Ad a where a.offer in ?1")
    List<Ad> whereAmong(List<Offer> others);

    @Query("select a from Ad a where a.offer is null")
    List<Ad> isNull();

    @Query("select a from Ad a where a.offer is not null")
    List<Ad> isNotNull();

    @Query("select a from Ad a order by a.offer.text")
    List<Ad> orderByProperty();

    @Query("select a from Ad a order by a.offer.id")
    List<Ad> orderById();

    @Query("select a from Ad a order by a.offer")
    List<Ad> orderByIt();

    @Query("select count(a.offer) from Ad a")
    List<Object> countOfIt();

    @Query("select count(distinct a.offer) from Ad a")
    List<Object> countDistinct();

    @Query("select a.offer.text, count(a) from Ad a group by a.offer.text")
    List<Object> groupByProperty();

    @Query("select a.offer.id, count(a) from Ad a group by a.offer.id")
    List<Object> groupById();

    @Query("select a.offer, count(a) from Ad a group by a.offer")
    List<Object> groupByIt();

    @Query("select a.offer, count(a) from Ad a where a.offer.text = 'x' group by a.offer order by count(a) desc, a.offer.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(a) from Ad a group by a.offer order by a.offer.id")
    List<Object> groupByIdOnly();

    @Query("select z, count(a) from Ad a join a.offer z group by z order by z.id")
    List<Object> groupByJoined();

    @Query("select a.offer from Ad a where a.offer.id > 1 order by a.offer.id")
    List<Object> selectAndOrderById();

    @Query("select a from Ad a left join a.offer z where a.offer is null")
    List<Ad> joinedIsNull();

    @Query("select a from Ad a left join a.offer z where a.offer.text = 'x' order by z.text")
    List<Ad> joinedAndPath();

    @Query("select a from Ad a left join a.offer z where a.offer is not null and z.text = 'x'")
    List<Ad> joinedAndIt();

    @Query("select a from Ad a left join fetch a.offer where a.offer.text = 'x' and a.offer is not null")
    List<Ad> fetchedAndPath();

    @Query("select a from Ad a join fetch a.offer where a.offer.id = 1 order by a.offer.text")
    List<Ad> fetchedAndPathId();

    @Query("select t from Offer t where t.id in (select a.offer.id from Ad a where a.offer.text = 'x')")
    List<Offer> subquery();

    @Query("select a from Ad a join fetch a.offer")
    List<Ad> fetch();

    @Query("select a from Ad a left join fetch a.offer")
    List<Ad> fetchLeft();

    @Query("select distinct a from Ad a join fetch a.offer")
    List<Ad> fetchDistinct();

    @Query("select z from Ad a join a.offer z")
    List<Object> selectJoined();

    @Query("select z, a from Ad a left join a.offer z")
    List<Object> selectJoinedBoth();

    @Query("select count(a) from Ad a join a.offer z")
    List<Object> countOfJoin();

    @Query("select count(distinct z) from Ad a left join a.offer z")
    List<Object> countJoined();

    @Query("select a from Ad a join a.offer z order by z.text")
    List<Ad> joinedOrder();

    @Query("select a from Ad a join fetch a.offer order by a.id limit 5")
    List<Ad> fetchLimit();

    @Query("select a from Ad a join a.offer z where z.text = 'x'")
    List<Ad> joined();

    @Query("select a from Ad a left join a.offer z where z.id is null")
    List<Ad> joinedId();

    @Query("select a from Ad a left join a.offer z where z is null")
    List<Ad> joinedIt();

    @Query("select a from Ad a left join a.offer z order by z.id")
    List<Ad> joinedIdOrder();

    @Query("select a from Ad a left join a.offer z on z.text = 'x' where z.id is not null")
    List<Ad> joinedOn();

    @Query("select a from Ad a left join a.offer z where z.id = 1 and z.text = 'x' order by z.id")
    List<Ad> joinedBoth();

    @Query("select a from Ad a join fetch a.offer z where z.text = 'x'")
    List<Ad> fetchWhere();

    @Query("select a from Ad a join fetch a.offer z where z.id = 1")
    List<Ad> fetchWhereId();

    @Query("select a from Ad a left join fetch a.offer z order by z.text, z.id")
    List<Ad> fetchOrder();

    @Query("select z.id from Ad a join a.offer z")
    List<Object> selectJoinedId();

    @Query("select a from Ad a join fetch a.offer")
    List<Ad> fetchPage(Pageable page);

    @Query(value = "select a from Ad a left join fetch a.offer", countQuery = "select count(a) from Ad a")
    org.springframework.data.domain.Page<Ad> fetchPageAndTotal(Pageable page);

    @Query("select a from Ad a join a.offer z")
    org.springframework.data.domain.Page<Ad> joinedPage(Pageable page);

    List<Ad> findByOfferText(String value);

    List<Ad> findByOfferId(long id);

    List<Ad> findByOffer(Offer other);

    List<Ad> findByOfferIn(List<Offer> others);

    List<Ad> findByOfferIsNull();

    List<Ad> findByOfferIsNotNull();

    List<Ad> findByOfferIsNotNullAndOfferText(String value);

    List<Ad> findByOfferIdAndOfferText(long id, String value);

    List<Ad> findByOfferTextAndOfferIsNotNull(String value);

    List<Ad> findByOfferIsNotNullOrderByOfferTextAsc();

    List<Ad> findByOfferOrderByOfferTextAsc(Offer other);

    List<Ad> findByOfferTextIsNull();

    List<Ad> findByOfferTextOrId(String value, long id);

    List<Ad> findByOrderByOfferTextAsc();

    List<Ad> findByOrderByOfferIdAsc();

    List<Ad> findByOfferTextOrderByOfferTextAsc(String value);

    boolean existsByOfferText(String value);

    long countByOfferText(String value);

    long countByOfferId(long id);

    org.springframework.data.domain.Page<Ad> findPageByOfferText(String value, Pageable page);

    void deleteByOfferText(String value);

    @EntityGraph(attributePaths = "offer")
    List<Ad> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "offer")
    List<Ad> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "offer")
    List<Ad> findTop3ByIdGreaterThan(long id);
}

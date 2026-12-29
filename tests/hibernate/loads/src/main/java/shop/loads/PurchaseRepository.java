package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.EntityGraph.EntityGraphType;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

public interface PurchaseRepository extends JpaRepository<Purchase, Long> {
    List<Purchase> findByIdLessThanEqual(long most);

    org.springframework.data.domain.Page<Purchase> findPageByIdLessThanEqual(long most, Pageable page);

    @EntityGraph(attributePaths = "sentTo")
    List<Purchase> findGraphByIdLessThanEqual(long most);

    @EntityGraph(attributePaths = "buyer")
    List<Purchase> findGraphOfOneByIdLessThanEqual(long most);

    @EntityGraph(attributePaths = "buyer", type = EntityGraphType.LOAD)
    List<Purchase> findLoadGraphByIdLessThanEqual(long most);

    @EntityGraph(attributePaths = {"total", "giftFor.city.country", "buyer.city"})
    List<Purchase> findDeepGraphByIdLessThanEqual(long most);

    @EntityGraph(attributePaths = "buyer.city")
    @Query("select p from Purchase p join fetch p.buyer where p.id <= ?1")
    List<Purchase> graphBeyondFetch(long most);

    @EntityGraph(attributePaths = "buyer")
    long countGraphByIdLessThanEqual(long most);

    @EntityGraph(attributePaths = "buyer")
    @Query("select p from Purchase p where p.id <= ?1")
    List<Purchase> graphOfQuery(long most);

    @EntityGraph(attributePaths = {"giftFor", "buyer"})
    @Query("select p from Purchase p where p.id <= ?1 order by p.total")
    List<Purchase> graphOfTwo(long most);

    @EntityGraph(attributePaths = "buyer", type = EntityGraphType.LOAD)
    @Query("select p from Purchase p where p.id <= ?1")
    List<Purchase> loadGraphOfQuery(long most);

    @EntityGraph(attributePaths = "buyer")
    @Query("select p from Purchase p join p.buyer b where b.name is null and p.id <= ?1 order by b.id")
    List<Purchase> graphAndJoin(long most);

    @EntityGraph(attributePaths = {"buyer", "giftFor"})
    @Query("select p from Purchase p join fetch p.buyer b where b.name is null and p.id <= ?1")
    List<Purchase> graphAndFetch(long most);

    @EntityGraph(attributePaths = "buyer")
    @Query("select p from Purchase p where p.buyer.name is null and p.id <= ?1")
    List<Purchase> graphAndPath(long most);

    @EntityGraph(attributePaths = "buyer")
    @Query("select p from Purchase p left join p.giftFor g where g.name is null and p.id <= ?1")
    org.springframework.data.domain.Page<Purchase> graphOfPage(long most, Pageable page);

    @EntityGraph(attributePaths = "buyer")
    @Query("select p.id, p.total from Purchase p where p.id <= ?1")
    List<Object[]> graphOfValues(long most);

    @EntityGraph(attributePaths = "buyer")
    @Query("select p, p.total from Purchase p where p.id <= ?1")
    List<Object[]> graphOfEntityAndValue(long most);

    @EntityGraph(attributePaths = "giftFor")
    @Query("select p.buyer from Purchase p where p.id <= ?1")
    List<Buyer> graphOfPath(long most);

    @Query("select new shop.loads.Line(p, p.total) from Purchase p where p.id <= ?1")
    List<Line> lines(long most);

    @Query("select new shop.loads.Total(p.id, p.total) from Purchase p where p.id <= ?1")
    List<Total> totals(long most);

    @Query(value = "select * from purchase where id <= ?1", nativeQuery = true)
    List<Purchase> sql(long most);

    boolean existsByIdLessThanEqual(long most);

    long countByIdLessThanEqual(long most);

    void deleteByIdLessThanEqual(long most);
}

record Line(Purchase purchase, int total) {}

record Total(Long id, int total) {}

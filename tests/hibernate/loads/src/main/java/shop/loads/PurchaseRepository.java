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

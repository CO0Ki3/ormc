package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** Plain values with an order. */
public interface OrderedValuesKind extends JpaRepository<Display, Long> {
    @Query("select d from Display d join fetch d.hints")
    List<Display> fetch();

    @Query("select d from Display d left join fetch d.hints")
    List<Display> fetchLeft();

    @Query("select distinct d from Display d join fetch d.hints")
    List<Display> fetchDistinct();

    @Query("select a from Display d join d.hints a")
    List<Object> selectJoined();

    @Query("select a, d from Display d left join d.hints a")
    List<Object> selectJoinedBoth();

    @Query("select count(d) from Display d join d.hints a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Display d left join d.hints a")
    List<Object> countJoined();

    @Query("select d from Display d join d.hints a order by a")
    List<Display> joinedOrder();

    @Query("select d from Display d join fetch d.hints order by d.id limit 5")
    List<Display> fetchLimit();

    @Query("select d from Display d join d.hints a where a = 'x'")
    List<Display> joined();

    @Query("select d from Display d join fetch d.hints a where a = 'x'")
    List<Display> fetchWhere();

    @Query("select d from Display d left join fetch d.hints a order by a desc")
    List<Display> fetchOrder();

    @Query("select d from Display d where d.hints is empty")
    List<Display> isEmpty();

    @Query("select d from Display d where d.hints is not empty")
    List<Display> isNotEmpty();

    @Query("select d from Display d where size(d.hints) > 1")
    List<Display> size();

    @Query("select d from Display d where ?1 member of d.hints")
    List<Display> memberOf(String other);

    @Query("select d from Display d join fetch d.hints")
    List<Display> fetchPage(Pageable page);

    @Query(value = "select d from Display d left join fetch d.hints", countQuery = "select count(d) from Display d")
    org.springframework.data.domain.Page<Display> fetchPageAndTotal(Pageable page);

    @Query("select d from Display d join d.hints a")
    org.springframework.data.domain.Page<Display> joinedPage(Pageable page);

    List<Display> findByHintsIsEmpty();

    List<Display> findByHintsContains(String other);

    List<Display> findByHints(String value);

    long countByHints(String value);

    @EntityGraph(attributePaths = "hints")
    List<Display> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "hints")
    List<Display> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "hints")
    List<Display> findTop3ByIdGreaterThan(long id);
}

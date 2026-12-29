package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** A list behind a join table. */
public interface LinkKind extends JpaRepository<Display, Long> {
    @Query("select d from Display d join fetch d.labels")
    List<Display> fetch();

    @Query("select d from Display d left join fetch d.labels")
    List<Display> fetchLeft();

    @Query("select distinct d from Display d join fetch d.labels")
    List<Display> fetchDistinct();

    @Query("select a from Display d join d.labels a")
    List<Object> selectJoined();

    @Query("select a, d from Display d left join d.labels a")
    List<Object> selectJoinedBoth();

    @Query("select count(d) from Display d join d.labels a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Display d left join d.labels a")
    List<Object> countJoined();

    @Query("select d from Display d join d.labels a order by a.text")
    List<Display> joinedOrder();

    @Query("select d from Display d join fetch d.labels order by d.id limit 5")
    List<Display> fetchLimit();

    @Query("select d from Display d join d.labels a where a.text = 'x'")
    List<Display> joined();

    @Query("select d from Display d left join d.labels a where a.id is null")
    List<Display> joinedId();

    @Query("select d from Display d left join d.labels a where a is null")
    List<Display> joinedIt();

    @Query("select d from Display d left join d.labels a order by a.id")
    List<Display> joinedIdOrder();

    @Query("select d from Display d left join d.labels a on a.text = 'x' where a.id is not null")
    List<Display> joinedOn();

    @Query("select d from Display d left join d.labels a where a.id = 1 and a.text = 'x' order by a.id")
    List<Display> joinedBoth();

    @Query("select d from Display d join fetch d.labels a where a.text = 'x'")
    List<Display> fetchWhere();

    @Query("select d from Display d join fetch d.labels a where a.id = 1")
    List<Display> fetchWhereId();

    @Query("select d from Display d left join fetch d.labels a order by a.text, a.id")
    List<Display> fetchOrder();

    @Query("select a.id from Display d join d.labels a")
    List<Object> selectJoinedId();

    @Query("select d from Display d where d.labels is empty")
    List<Display> isEmpty();

    @Query("select d from Display d where d.labels is not empty")
    List<Display> isNotEmpty();

    @Query("select d from Display d where size(d.labels) > 1")
    List<Display> size();

    @Query("select d from Display d where ?1 member of d.labels")
    List<Display> memberOf(Label other);

    @Query("select d from Display d join fetch d.labels")
    List<Display> fetchPage(Pageable page);

    @Query(value = "select d from Display d left join fetch d.labels", countQuery = "select count(d) from Display d")
    org.springframework.data.domain.Page<Display> fetchPageAndTotal(Pageable page);

    @Query("select d from Display d join d.labels a")
    org.springframework.data.domain.Page<Display> joinedPage(Pageable page);

    List<Display> findByLabelsText(String value);

    List<Display> findByLabelsId(long id);

    List<Display> findByLabelsIdAndLabelsText(long id, String value);

    List<Display> findByLabelsIsEmpty();

    List<Display> findByLabelsIsNotEmpty();

    List<Display> findByLabelsContains(Label other);

    long countByLabelsText(String value);

    boolean existsByLabelsId(long id);

    @EntityGraph(attributePaths = "labels")
    List<Display> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "labels")
    List<Display> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "labels")
    List<Display> findTop3ByIdGreaterThan(long id);
}

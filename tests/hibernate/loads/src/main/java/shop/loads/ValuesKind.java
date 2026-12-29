package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** A list of plain values. */
public interface ValuesKind extends JpaRepository<Display, Long> {
    @Query("select d from Display d join fetch d.notes")
    List<Display> fetch();

    @Query("select d from Display d left join fetch d.notes")
    List<Display> fetchLeft();

    @Query("select distinct d from Display d join fetch d.notes")
    List<Display> fetchDistinct();

    @Query("select a from Display d join d.notes a")
    List<Object> selectJoined();

    @Query("select a, d from Display d left join d.notes a")
    List<Object> selectJoinedBoth();

    @Query("select count(d) from Display d join d.notes a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Display d left join d.notes a")
    List<Object> countJoined();

    @Query("select d from Display d join d.notes a order by a")
    List<Display> joinedOrder();

    @Query("select d from Display d join fetch d.notes order by d.id limit 5")
    List<Display> fetchLimit();

    @Query("select d from Display d join d.notes a where a = 'x'")
    List<Display> joined();

    @Query("select d from Display d join fetch d.notes a where a = 'x'")
    List<Display> fetchWhere();

    @Query("select d from Display d left join fetch d.notes a order by a desc")
    List<Display> fetchOrder();

    @Query("select d from Display d where d.notes is empty")
    List<Display> isEmpty();

    @Query("select d from Display d where d.notes is not empty")
    List<Display> isNotEmpty();

    @Query("select d from Display d where size(d.notes) > 1")
    List<Display> size();

    @Query("select d from Display d where ?1 member of d.notes")
    List<Display> memberOf(String other);

    @Query("select d from Display d join fetch d.notes")
    List<Display> fetchPage(Pageable page);

    @Query(value = "select d from Display d left join fetch d.notes", countQuery = "select count(d) from Display d")
    org.springframework.data.domain.Page<Display> fetchPageAndTotal(Pageable page);

    @Query("select d from Display d join d.notes a")
    org.springframework.data.domain.Page<Display> joinedPage(Pageable page);

    List<Display> findByNotesIsEmpty();

    List<Display> findByNotesContains(String other);

    List<Display> findByNotes(String value);

    long countByNotes(String value);

    @EntityGraph(attributePaths = "notes")
    List<Display> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "notes")
    List<Display> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "notes")
    List<Display> findTop3ByIdGreaterThan(long id);
}

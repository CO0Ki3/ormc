package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** A list with a condition of its own. */
public interface RestrictedListKind extends JpaRepository<Board, Long> {
    @Query("select b from Board b join fetch b.notices")
    List<Board> fetch();

    @Query("select b from Board b left join fetch b.notices")
    List<Board> fetchLeft();

    @Query("select distinct b from Board b join fetch b.notices")
    List<Board> fetchDistinct();

    @Query("select a from Board b join b.notices a")
    List<Object> selectJoined();

    @Query("select a, b from Board b left join b.notices a")
    List<Object> selectJoinedBoth();

    @Query("select count(b) from Board b join b.notices a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Board b left join b.notices a")
    List<Object> countJoined();

    @Query("select b from Board b join b.notices a order by a.text")
    List<Board> joinedOrder();

    @Query("select b from Board b join fetch b.notices order by b.id limit 5")
    List<Board> fetchLimit();

    @Query("select b from Board b join b.notices a where a.text = 'x'")
    List<Board> joined();

    @Query("select b from Board b left join b.notices a where a.id is null")
    List<Board> joinedId();

    @Query("select b from Board b left join b.notices a where a is null")
    List<Board> joinedIt();

    @Query("select b from Board b left join b.notices a order by a.id")
    List<Board> joinedIdOrder();

    @Query("select b from Board b left join b.notices a on a.text = 'x' where a.id is not null")
    List<Board> joinedOn();

    @Query("select b from Board b left join b.notices a where a.id = 1 and a.text = 'x' order by a.id")
    List<Board> joinedBoth();

    @Query("select b from Board b join fetch b.notices a where a.text = 'x'")
    List<Board> fetchWhere();

    @Query("select b from Board b join fetch b.notices a where a.id = 1")
    List<Board> fetchWhereId();

    @Query("select b from Board b left join fetch b.notices a order by a.text, a.id")
    List<Board> fetchOrder();

    @Query("select a.id from Board b join b.notices a")
    List<Object> selectJoinedId();

    @Query("select b from Board b where b.notices is empty")
    List<Board> isEmpty();

    @Query("select b from Board b where b.notices is not empty")
    List<Board> isNotEmpty();

    @Query("select b from Board b where size(b.notices) > 1")
    List<Board> size();

    @Query("select b from Board b where ?1 member of b.notices")
    List<Board> memberOf(Notice other);

    @Query("select b from Board b join fetch b.notices")
    List<Board> fetchPage(Pageable page);

    @Query(value = "select b from Board b left join fetch b.notices", countQuery = "select count(b) from Board b")
    org.springframework.data.domain.Page<Board> fetchPageAndTotal(Pageable page);

    @Query("select b from Board b join b.notices a")
    org.springframework.data.domain.Page<Board> joinedPage(Pageable page);

    List<Board> findByNoticesText(String value);

    List<Board> findByNoticesId(long id);

    List<Board> findByNoticesIdAndNoticesText(long id, String value);

    List<Board> findByNoticesIsEmpty();

    List<Board> findByNoticesIsNotEmpty();

    List<Board> findByNoticesContains(Notice other);

    long countByNoticesText(String value);

    boolean existsByNoticesId(long id);

    @EntityGraph(attributePaths = "notices")
    List<Board> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "notices")
    List<Board> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "notices")
    List<Board> findTop3ByIdGreaterThan(long id);
}

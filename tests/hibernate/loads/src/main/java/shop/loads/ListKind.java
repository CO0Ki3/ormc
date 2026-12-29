package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** A list with an order, whose keys are in the table of the other entity. */
public interface ListKind extends JpaRepository<Catalog, Long> {
    @Query("select c from Catalog c join fetch c.pages")
    List<Catalog> fetch();

    @Query("select c from Catalog c left join fetch c.pages")
    List<Catalog> fetchLeft();

    @Query("select distinct c from Catalog c join fetch c.pages")
    List<Catalog> fetchDistinct();

    @Query("select a from Catalog c join c.pages a")
    List<Object> selectJoined();

    @Query("select a, c from Catalog c left join c.pages a")
    List<Object> selectJoinedBoth();

    @Query("select count(c) from Catalog c join c.pages a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Catalog c left join c.pages a")
    List<Object> countJoined();

    @Query("select c from Catalog c join c.pages a order by a.title")
    List<Catalog> joinedOrder();

    @Query("select c from Catalog c join fetch c.pages order by c.id limit 5")
    List<Catalog> fetchLimit();

    @Query("select c from Catalog c join c.pages a where a.title = 'x'")
    List<Catalog> joined();

    @Query("select c from Catalog c left join c.pages a where a.id is null")
    List<Catalog> joinedId();

    @Query("select c from Catalog c left join c.pages a where a is null")
    List<Catalog> joinedIt();

    @Query("select c from Catalog c left join c.pages a order by a.id")
    List<Catalog> joinedIdOrder();

    @Query("select c from Catalog c left join c.pages a on a.title = 'x' where a.id is not null")
    List<Catalog> joinedOn();

    @Query("select c from Catalog c left join c.pages a where a.id = 1 and a.title = 'x' order by a.id")
    List<Catalog> joinedBoth();

    @Query("select c from Catalog c join fetch c.pages a where a.title = 'x'")
    List<Catalog> fetchWhere();

    @Query("select c from Catalog c join fetch c.pages a where a.id = 1")
    List<Catalog> fetchWhereId();

    @Query("select c from Catalog c left join fetch c.pages a order by a.title, a.id")
    List<Catalog> fetchOrder();

    @Query("select a.id from Catalog c join c.pages a")
    List<Object> selectJoinedId();

    @Query("select c from Catalog c where c.pages is empty")
    List<Catalog> isEmpty();

    @Query("select c from Catalog c where c.pages is not empty")
    List<Catalog> isNotEmpty();

    @Query("select c from Catalog c where size(c.pages) > 1")
    List<Catalog> size();

    @Query("select c from Catalog c where ?1 member of c.pages")
    List<Catalog> memberOf(Page other);

    @Query("select c from Catalog c join fetch c.pages")
    List<Catalog> fetchPage(Pageable page);

    @Query(value = "select c from Catalog c left join fetch c.pages", countQuery = "select count(c) from Catalog c")
    org.springframework.data.domain.Page<Catalog> fetchPageAndTotal(Pageable page);

    @Query("select c from Catalog c join c.pages a")
    org.springframework.data.domain.Page<Catalog> joinedPage(Pageable page);

    List<Catalog> findByPagesTitle(String value);

    List<Catalog> findByPagesId(long id);

    List<Catalog> findByPagesIdAndPagesTitle(long id, String value);

    List<Catalog> findByPagesIsEmpty();

    List<Catalog> findByPagesIsNotEmpty();

    List<Catalog> findByPagesContains(Page other);

    long countByPagesTitle(String value);

    boolean existsByPagesId(long id);

    @EntityGraph(attributePaths = "pages")
    List<Catalog> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "pages")
    List<Catalog> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "pages")
    List<Catalog> findTop3ByIdGreaterThan(long id);
}

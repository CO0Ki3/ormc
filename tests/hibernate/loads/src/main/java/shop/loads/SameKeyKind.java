package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** Both have the same id, and no column for the association. */
public interface SameKeyKind extends JpaRepository<Invoice, Long> {
    @Query("select i.letter from Invoice i")
    List<Object> select();

    @Query("select i.letter.id from Invoice i")
    List<Object> selectId();

    @Query("select i.letter.text from Invoice i")
    List<Object> selectProperty();

    @Query("select i, i.letter from Invoice i")
    List<Object> selectBoth();

    @Query("select i from Invoice i where i.letter.text = 'x'")
    List<Invoice> where();

    @Query("select i from Invoice i where i.letter.id = 1")
    List<Invoice> whereId();

    @Query("select i from Invoice i where i.letter = ?1")
    List<Invoice> whereSame(Letter other);

    @Query("select i from Invoice i where i.letter in ?1")
    List<Invoice> whereAmong(List<Letter> others);

    @Query("select i from Invoice i where i.letter is null")
    List<Invoice> isNull();

    @Query("select i from Invoice i where i.letter is not null")
    List<Invoice> isNotNull();

    @Query("select i from Invoice i order by i.letter.text")
    List<Invoice> orderByProperty();

    @Query("select i from Invoice i order by i.letter.id")
    List<Invoice> orderById();

    @Query("select i from Invoice i order by i.letter")
    List<Invoice> orderByIt();

    @Query("select count(i.letter) from Invoice i")
    List<Object> countOfIt();

    @Query("select count(distinct i.letter) from Invoice i")
    List<Object> countDistinct();

    @Query("select i.letter.text, count(i) from Invoice i group by i.letter.text")
    List<Object> groupByProperty();

    @Query("select i.letter.id, count(i) from Invoice i group by i.letter.id")
    List<Object> groupById();

    @Query("select i.letter, count(i) from Invoice i group by i.letter")
    List<Object> groupByIt();

    @Query("select i.letter, count(i) from Invoice i where i.letter.text = 'x' group by i.letter order by count(i) desc, i.letter.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(i) from Invoice i group by i.letter order by i.letter.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(i) from Invoice i join i.letter a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select i.letter from Invoice i where i.letter.id > 1 order by i.letter.id")
    List<Object> selectAndOrderById();

    @Query("select i from Invoice i left join i.letter a where i.letter is null")
    List<Invoice> joinedIsNull();

    @Query("select i from Invoice i left join i.letter a where i.letter.text = 'x' order by a.text")
    List<Invoice> joinedAndPath();

    @Query("select i from Invoice i left join i.letter a where i.letter is not null and a.text = 'x'")
    List<Invoice> joinedAndIt();

    @Query("select i from Invoice i left join fetch i.letter where i.letter.text = 'x' and i.letter is not null")
    List<Invoice> fetchedAndPath();

    @Query("select i from Invoice i join fetch i.letter where i.letter.id = 1 order by i.letter.text")
    List<Invoice> fetchedAndPathId();

    @Query("select t from Letter t where t.id in (select i.letter.id from Invoice i where i.letter.text = 'x')")
    List<Letter> subquery();

    @Query("select i from Invoice i join fetch i.letter")
    List<Invoice> fetch();

    @Query("select i from Invoice i left join fetch i.letter")
    List<Invoice> fetchLeft();

    @Query("select distinct i from Invoice i join fetch i.letter")
    List<Invoice> fetchDistinct();

    @Query("select a from Invoice i join i.letter a")
    List<Object> selectJoined();

    @Query("select a, i from Invoice i left join i.letter a")
    List<Object> selectJoinedBoth();

    @Query("select count(i) from Invoice i join i.letter a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Invoice i left join i.letter a")
    List<Object> countJoined();

    @Query("select i from Invoice i join i.letter a order by a.text")
    List<Invoice> joinedOrder();

    @Query("select i from Invoice i join fetch i.letter order by i.id limit 5")
    List<Invoice> fetchLimit();

    @Query("select i from Invoice i join i.letter a where a.text = 'x'")
    List<Invoice> joined();

    @Query("select i from Invoice i left join i.letter a where a.id is null")
    List<Invoice> joinedId();

    @Query("select i from Invoice i left join i.letter a where a is null")
    List<Invoice> joinedIt();

    @Query("select i from Invoice i left join i.letter a order by a.id")
    List<Invoice> joinedIdOrder();

    @Query("select i from Invoice i left join i.letter a on a.text = 'x' where a.id is not null")
    List<Invoice> joinedOn();

    @Query("select i from Invoice i left join i.letter a where a.id = 1 and a.text = 'x' order by a.id")
    List<Invoice> joinedBoth();

    @Query("select i from Invoice i join fetch i.letter a where a.text = 'x'")
    List<Invoice> fetchWhere();

    @Query("select i from Invoice i join fetch i.letter a where a.id = 1")
    List<Invoice> fetchWhereId();

    @Query("select i from Invoice i left join fetch i.letter a order by a.text, a.id")
    List<Invoice> fetchOrder();

    @Query("select a.id from Invoice i join i.letter a")
    List<Object> selectJoinedId();

    @Query("select i from Invoice i join fetch i.letter")
    List<Invoice> fetchPage(Pageable page);

    @Query(value = "select i from Invoice i left join fetch i.letter", countQuery = "select count(i) from Invoice i")
    org.springframework.data.domain.Page<Invoice> fetchPageAndTotal(Pageable page);

    @Query("select i from Invoice i join i.letter a")
    org.springframework.data.domain.Page<Invoice> joinedPage(Pageable page);

    List<Invoice> findByLetterText(String value);

    List<Invoice> findByLetterId(long id);

    List<Invoice> findByLetter(Letter other);

    List<Invoice> findByLetterIn(List<Letter> others);

    List<Invoice> findByLetterIsNull();

    List<Invoice> findByLetterIsNotNull();

    List<Invoice> findByLetterIsNotNullAndLetterText(String value);

    List<Invoice> findByLetterIdAndLetterText(long id, String value);

    List<Invoice> findByLetterTextAndLetterIsNotNull(String value);

    List<Invoice> findByLetterIsNotNullOrderByLetterTextAsc();

    List<Invoice> findByLetterOrderByLetterTextAsc(Letter other);

    List<Invoice> findByLetterTextIsNull();

    List<Invoice> findByLetterTextOrId(String value, long id);

    List<Invoice> findByOrderByLetterTextAsc();

    List<Invoice> findByOrderByLetterIdAsc();

    List<Invoice> findByLetterTextOrderByLetterTextAsc(String value);

    boolean existsByLetterText(String value);

    long countByLetterText(String value);

    long countByLetterId(long id);

    org.springframework.data.domain.Page<Invoice> findPageByLetterText(String value, Pageable page);

    void deleteByLetterText(String value);

    @EntityGraph(attributePaths = "letter")
    List<Invoice> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "letter")
    List<Invoice> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "letter")
    List<Invoice> findTop3ByIdGreaterThan(long id);
}

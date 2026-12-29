package shop.loads;

import java.util.List;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

/** The key is in the table of the other entity. */
public interface OtherSideKind extends JpaRepository<Member, Long> {
    @Query("select m.card from Member m")
    List<Object> select();

    @Query("select m.card.id from Member m")
    List<Object> selectId();

    @Query("select m.card.number from Member m")
    List<Object> selectProperty();

    @Query("select m, m.card from Member m")
    List<Object> selectBoth();

    @Query("select m from Member m where m.card.number = 'x'")
    List<Member> where();

    @Query("select m from Member m where m.card.id = 1")
    List<Member> whereId();

    @Query("select m from Member m where m.card = ?1")
    List<Member> whereSame(Card other);

    @Query("select m from Member m where m.card in ?1")
    List<Member> whereAmong(List<Card> others);

    @Query("select m from Member m where m.card is null")
    List<Member> isNull();

    @Query("select m from Member m where m.card is not null")
    List<Member> isNotNull();

    @Query("select m from Member m order by m.card.number")
    List<Member> orderByProperty();

    @Query("select m from Member m order by m.card.id")
    List<Member> orderById();

    @Query("select m from Member m order by m.card")
    List<Member> orderByIt();

    @Query("select count(m.card) from Member m")
    List<Object> countOfIt();

    @Query("select count(distinct m.card) from Member m")
    List<Object> countDistinct();

    @Query("select m.card.number, count(m) from Member m group by m.card.number")
    List<Object> groupByProperty();

    @Query("select m.card.id, count(m) from Member m group by m.card.id")
    List<Object> groupById();

    @Query("select m.card, count(m) from Member m group by m.card")
    List<Object> groupByIt();

    @Query("select m.card, count(m) from Member m where m.card.number = 'x' group by m.card order by count(m) desc, m.card.id desc")
    List<Object> groupByItAndOrderById();

    @Query("select count(m) from Member m group by m.card order by m.card.id")
    List<Object> groupByIdOnly();

    @Query("select a, count(m) from Member m join m.card a group by a order by a.id")
    List<Object> groupByJoined();

    @Query("select m.card from Member m where m.card.id > 1 order by m.card.id")
    List<Object> selectAndOrderById();

    @Query("select m from Member m left join m.card a where m.card is null")
    List<Member> joinedIsNull();

    @Query("select m from Member m left join m.card a where m.card.number = 'x' order by a.number")
    List<Member> joinedAndPath();

    @Query("select m from Member m left join m.card a where m.card is not null and a.number = 'x'")
    List<Member> joinedAndIt();

    @Query("select m from Member m left join fetch m.card where m.card.number = 'x' and m.card is not null")
    List<Member> fetchedAndPath();

    @Query("select m from Member m join fetch m.card where m.card.id = 1 order by m.card.number")
    List<Member> fetchedAndPathId();

    @Query("select t from Card t where t.id in (select m.card.id from Member m where m.card.number = 'x')")
    List<Card> subquery();

    @Query("select m from Member m join fetch m.card")
    List<Member> fetch();

    @Query("select m from Member m left join fetch m.card")
    List<Member> fetchLeft();

    @Query("select distinct m from Member m join fetch m.card")
    List<Member> fetchDistinct();

    @Query("select a from Member m join m.card a")
    List<Object> selectJoined();

    @Query("select a, m from Member m left join m.card a")
    List<Object> selectJoinedBoth();

    @Query("select count(m) from Member m join m.card a")
    List<Object> countOfJoin();

    @Query("select count(distinct a) from Member m left join m.card a")
    List<Object> countJoined();

    @Query("select m from Member m join m.card a order by a.number")
    List<Member> joinedOrder();

    @Query("select m from Member m join fetch m.card order by m.id limit 5")
    List<Member> fetchLimit();

    @Query("select m from Member m join m.card a where a.number = 'x'")
    List<Member> joined();

    @Query("select m from Member m left join m.card a where a.id is null")
    List<Member> joinedId();

    @Query("select m from Member m left join m.card a where a is null")
    List<Member> joinedIt();

    @Query("select m from Member m left join m.card a order by a.id")
    List<Member> joinedIdOrder();

    @Query("select m from Member m left join m.card a on a.number = 'x' where a.id is not null")
    List<Member> joinedOn();

    @Query("select m from Member m left join m.card a where a.id = 1 and a.number = 'x' order by a.id")
    List<Member> joinedBoth();

    @Query("select m from Member m join fetch m.card a where a.number = 'x'")
    List<Member> fetchWhere();

    @Query("select m from Member m join fetch m.card a where a.id = 1")
    List<Member> fetchWhereId();

    @Query("select m from Member m left join fetch m.card a order by a.number, a.id")
    List<Member> fetchOrder();

    @Query("select a.id from Member m join m.card a")
    List<Object> selectJoinedId();

    @Query("select m from Member m join fetch m.card")
    List<Member> fetchPage(Pageable page);

    @Query(value = "select m from Member m left join fetch m.card", countQuery = "select count(m) from Member m")
    org.springframework.data.domain.Page<Member> fetchPageAndTotal(Pageable page);

    @Query("select m from Member m join m.card a")
    org.springframework.data.domain.Page<Member> joinedPage(Pageable page);

    List<Member> findByCardNumber(String value);

    List<Member> findByCardId(long id);

    List<Member> findByCard(Card other);

    List<Member> findByCardIn(List<Card> others);

    List<Member> findByCardIsNull();

    List<Member> findByCardIsNotNull();

    List<Member> findByCardIsNotNullAndCardNumber(String value);

    List<Member> findByCardIdAndCardNumber(long id, String value);

    List<Member> findByCardNumberAndCardIsNotNull(String value);

    List<Member> findByCardIsNotNullOrderByCardNumberAsc();

    List<Member> findByCardOrderByCardNumberAsc(Card other);

    List<Member> findByCardNumberIsNull();

    List<Member> findByCardNumberOrId(String value, long id);

    List<Member> findByOrderByCardNumberAsc();

    List<Member> findByOrderByCardIdAsc();

    List<Member> findByCardNumberOrderByCardNumberAsc(String value);

    boolean existsByCardNumber(String value);

    long countByCardNumber(String value);

    long countByCardId(long id);

    org.springframework.data.domain.Page<Member> findPageByCardNumber(String value, Pageable page);

    void deleteByCardNumber(String value);

    @EntityGraph(attributePaths = "card")
    List<Member> findGraphByIdGreaterThan(long id);

    @EntityGraph(attributePaths = "card")
    List<Member> findGraphPageByIdGreaterThan(long id, Pageable page);

    @EntityGraph(attributePaths = "card")
    List<Member> findTop3ByIdGreaterThan(long id);
}

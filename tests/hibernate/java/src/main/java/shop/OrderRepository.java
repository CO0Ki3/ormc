package shop;

import jakarta.persistence.LockModeType;
import java.time.LocalDateTime;
import java.util.Collection;
import java.util.List;
import java.util.Optional;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.Pageable;
import org.springframework.data.domain.Slice;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Lock;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

/** Queries that Spring Data makes from names and from JPQL. */
public interface OrderRepository extends JpaRepository<Order, Long> {
    List<Order> findByStatus(OrderStatus status);

    Optional<Order> findOneByStatusAndPlacedAt(OrderStatus status, LocalDateTime placedAt);

    List<Order> findByStatusOrStatus(OrderStatus first, OrderStatus second);

    List<Order> findByStatusAndPlacedAtOrId(OrderStatus status, LocalDateTime placedAt, Long id);

    List<Order> findAllByStatusOrderByPlacedAtDescIdAsc(OrderStatus status);

    List<Order> findAllByOrderByPlacedAtDesc();

    List<Order> findByCustomer(Customer customer);

    List<Order> findByCustomerId(Long id);

    List<Order> findByCustomer_Id(Long id);

    List<Order> findByCustomerName(String name);

    List<Order> findByCustomer_NameAndCustomer_Email(String name, String email);

    List<Order> findByCustomerNameOrId(String name, Long id);

    List<Order> findByCustomerHomeCity(String city);

    List<Order> findByStatusOrderByCustomerNameAsc(OrderStatus status);

    List<Order> findByStatusIn(Collection<OrderStatus> statuses);

    List<Order> findByStatusNotIn(Collection<OrderStatus> statuses);

    List<Order> findByCustomerIn(List<Customer> customers);

    List<Order> findByCustomerIdIn(List<Long> ids);

    List<Order> findByStatusNot(OrderStatus status);

    List<Order> findByPlacedAtIsNull();

    List<Order> findByPlacedAtIsNotNullAndCustomerIsNull();

    List<Order> findByPlacedAtBetween(LocalDateTime from, LocalDateTime to);

    List<Order> findByPlacedAtAfterAndPlacedAtBefore(LocalDateTime from, LocalDateTime to);

    List<Order> findByIdGreaterThanAndIdLessThanEqual(Long from, Long to);

    List<Order> findByIdGreaterThanEqualAndIdLessThan(Long from, Long to);

    Optional<Order> findFirstByStatusOrderByIdDesc(OrderStatus status);

    List<Order> findTop3ByStatus(OrderStatus status);

    List<Order> findDistinctByLinesSku(String sku);

    List<Order> findByLinesSkuAndLinesQuantity(String sku, int quantity);

    List<Order> findByTagsLabel(String label);

    List<Order> findByLinesIsEmpty();

    boolean existsByStatus(OrderStatus status);

    boolean existsByCustomerIdAndStatus(Long id, OrderStatus status);

    long countByStatus(OrderStatus status);

    long countByCustomerName(String name);

    long countDistinctByLinesSku(String sku);

    void deleteByStatus(OrderStatus status);

    Page<Order> findPageByStatus(OrderStatus status, Pageable pageable);

    Page<Order> findPageByCustomerName(String name, Pageable pageable);

    Slice<Order> findSliceByStatus(OrderStatus status, Pageable pageable);

    List<Order> findListByStatus(OrderStatus status, Pageable pageable);

    List<OrderView> findViewByStatus(OrderStatus status);

    List<OrderSummary> findSummaryByStatus(OrderStatus status);

    @Lock(LockModeType.PESSIMISTIC_WRITE)
    Optional<Order> findLockedById(Long id);

    @EntityGraph(attributePaths = {"customer"})
    List<Order> findGraphByStatus(OrderStatus status);

    @EntityGraph(attributePaths = {"customer", "lines"})
    List<Order> findGraphsByStatus(OrderStatus status);

    @EntityGraph(attributePaths = "customer")
    List<Order> findGraphByCustomerName(String name);

    @Query("select o from Order o where o.status = :status")
    List<Order> jpql(@Param("status") OrderStatus status);

    @Query("SELECT o FROM Order o WHERE o.status = ?1 AND o.id > ?2 ORDER BY o.id DESC")
    List<Order> jpqlPositions(OrderStatus status, Long id);

    @Query("select o from Order o join fetch o.customer c left join fetch o.lines where c.name like %:name%")
    List<Order> jpqlFetch(@Param("name") String name);

    @Query("select distinct o from Order o join o.lines l where l.sku in :skus")
    List<Order> jpqlJoin(@Param("skus") List<String> skus);

    @Query("select o from Order o left join o.customer c on c.active = true where o.placedAt is not null")
    List<Order> jpqlOn();

    @Query("select o from Order o join Customer c on c.id = o.referredBy.id where c.name = 'a'")
    List<Order> jpqlEntityJoin();

    @Query("select new shop.OrderSummary(o.id, o.status) from Order o")
    List<OrderSummary> jpqlNew();

    @Query("select o.id, count(l), sum(l.quantity * l.unitPrice) from Order o join o.lines l group by o.id having count(l) > 1")
    List<Object[]> jpqlGroup();

    @Query("select o from Order o where (:status is null or o.status = :status) and o.customer.name = :name")
    List<Order> jpqlOptional(@Param("status") OrderStatus status, @Param("name") String name);

    @Query("select o from Order o where exists (select 1 from OrderLine l where l.order = o and l.sku = :sku)")
    List<Order> jpqlExists(@Param("sku") String sku);

    @Query("select o from Order o where o.id in (select l.order.id from OrderLine l where l.quantity between 1 and 5) or o.lines is empty")
    List<Order> jpqlIn();

    @Query("select o from Order o where o.placedAt = (select max(p.placedAt) from Order p where p.customer = o.customer)")
    List<Order> jpqlMax();

    @Query("select coalesce(sum(l.quantity), 0) from OrderLine l where not (l.sku = :sku or l.quantity <> 2)")
    long jpqlCoalesce(@Param("sku") String sku);

    @Query("select case when count(o) > 0 then true else false end from Order o where o.status = shop.OrderStatus.PAID")
    boolean jpqlCase();

    @Query("select o from Order o where lower(o.customer.name) like lower(concat('%', :name, '%'))")
    List<Order> jpqlConcat(@Param("name") String name);

    @Query("select o from Order o where o.status = 'PAID' and o.id != 3 and o.status not in ('PLACED', 'SHIPPED')")
    List<Order> jpqlConstants();

    @Query("select count(o) from Order o where o.placedAt < CURRENT_TIMESTAMP")
    long jpqlCount();

    @Query("from Order o order by o.customer.name asc nulls last, o.id")
    List<Order> jpqlWithoutSelect();

    @Query("select o from Order o where o.status = :status")
    Page<Order> jpqlPage(@Param("status") OrderStatus status, Pageable pageable);

    @Query(value = "select o from Order o join fetch o.customer", countQuery = "select count(o) from Order o")
    Page<Order> jpqlCountQuery(Pageable pageable);

    @Query("select o from Order o where o.id < :id order by o.id desc limit 5")
    List<Order> jpqlLimit(@Param("id") Long id);

    @Modifying
    @Query("update Order o set o.status = :status, o.placedAt = null where o.id in :ids")
    int jpqlUpdate(@Param("status") OrderStatus status, @Param("ids") List<Long> ids);

    @Modifying
    @Query("update OrderLine l set l.quantity = l.quantity + 1 where l.order.id = :id")
    int jpqlIncrease(@Param("id") Long id);

    @Modifying
    @Query("delete from OrderLine l where l.order = :order")
    int jpqlDelete(@Param("order") Order order);

    @Query(value = "select * from orders where status = :status", nativeQuery = true)
    List<Order> nativeSql(@Param("status") String status);
}

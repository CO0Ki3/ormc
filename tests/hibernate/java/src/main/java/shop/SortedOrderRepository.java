package shop;

import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.Pageable;
import org.springframework.data.domain.Sort;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

/** Only SortedOrders calls these, so the orders that it asks for are all there are. */
public interface SortedOrderRepository extends JpaRepository<Order, Long> {
    List<Order> findByStatus(OrderStatus status, Sort sort);

    List<Order> readByStatus(OrderStatus status, Sort sort);

    Page<Order> findByIdGreaterThan(Long id, Pageable pageable);

    List<Order> findByCustomerNameOrderByIdDesc(String name, Sort sort);

    @Query("select o from Order o where o.id > :id")
    List<Order> written(@Param("id") Long id, Sort sort);

    @Query("select o from Order o join o.customer c where o.id > :id order by o.id")
    List<Order> joined(@Param("id") Long id, Pageable pageable);

    List<Order> findByIdLessThan(Long id, Pageable pageable);

    @Query(value = "select * from orders o where o.status = :status", nativeQuery = true)
    Page<Order> nativePage(@Param("status") String status, Pageable pageable);

    @Query(value = "select o.* from orders o where o.status = :status order by o.id",
        countQuery = "select count(*) from orders where status = :status", nativeQuery = true)
    Page<Order> nativeCounted(@Param("status") String status, Pageable pageable);

    @Query(value = "select * from orders where status = :status for update", nativeQuery = true)
    List<Order> nativeLocked(@Param("status") String status, Pageable pageable);

    @Query(value = "select status, count(*) from orders group by status", nativeQuery = true)
    Page<Object[]> nativeGroups(Pageable pageable);
}

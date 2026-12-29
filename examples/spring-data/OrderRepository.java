package shop;

import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

interface OrderRepository extends JpaRepository<Order, Long> {
    List<Order> findByStatusAndCustomerEmailContaining(OrderStatus status, String email);

    @Query("select o from Order o join fetch o.customer where o.placedAt is not null")
    List<Order> placed();
}

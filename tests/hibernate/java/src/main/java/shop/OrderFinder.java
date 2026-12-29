package shop;

import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.JpaSpecificationExecutor;

public interface OrderFinder extends JpaRepository<Order, Long>, JpaSpecificationExecutor<Order> {}

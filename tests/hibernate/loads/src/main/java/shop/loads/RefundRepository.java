package shop.loads;

import java.util.List;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;

public interface RefundRepository extends JpaRepository<Refund, Long> {
    @EntityGraph(attributePaths = "purchase")
    List<Refund> findByIdLessThanEqual(long most);
}

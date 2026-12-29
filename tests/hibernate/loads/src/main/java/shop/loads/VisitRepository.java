package shop.loads;

import java.util.List;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;

public interface VisitRepository extends JpaRepository<Visit, Long> {
    @EntityGraph(attributePaths = "member")
    List<Visit> findByIdLessThanEqual(long most);
}

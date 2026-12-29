package shop.loads;

import java.util.List;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;

public interface MemberRepository extends JpaRepository<Member, Long> {
    @EntityGraph(attributePaths = "card")
    List<Member> findByIdLessThanEqual(long most);
}

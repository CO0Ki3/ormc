package shop.loads;

import java.util.List;
import org.springframework.data.jpa.repository.EntityGraph;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;

public interface CatalogRepository extends JpaRepository<Catalog, Long> {
    @EntityGraph(attributePaths = "pages")
    List<Catalog> findByIdLessThanEqual(long most);

    @EntityGraph(attributePaths = "pages")
    @Query("select c from Catalog c where c.id <= ?1")
    List<Catalog> graphOfQuery(long most);
}

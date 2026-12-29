package shop.saves;

import jakarta.persistence.EntityManager;
import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;
import org.springframework.transaction.annotation.Transactional;

interface ShelfRepository extends JpaRepository<Shelf, Long> {
    List<Shelf> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Shelf x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ShelfCalls {
    private final ShelfRepository repository;
    private final EntityManager em;

    ShelfCalls(ShelfRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Shelf shelf) { repository.save(shelf); }

    void saveAndFlush(Shelf shelf) { repository.saveAndFlush(shelf); }

    void saveAll(List<Shelf> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Shelf> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Shelf shelf) { repository.delete(shelf); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Shelf> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Shelf> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Shelf.class, id); }

    void getReference(Long id) { em.getReference(Shelf.class, id); }

    void persist(Shelf shelf) { em.persist(shelf); }

    void merge(Shelf shelf) { em.merge(shelf); }

    void remove(Shelf shelf) { em.remove(shelf); }

    void findAndSave(Long id) {
        Shelf shelf = repository.findById(id).orElseThrow();
        shelf.name = "other";
        repository.save(shelf);
    }

    void findAndDelete(Long id) {
        Shelf shelf = repository.findById(id).orElseThrow();
        repository.delete(shelf);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Shelf shelf) {
        repository.save(shelf);
        repository.save(shelf);
    }
}

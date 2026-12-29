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

interface CoatRepository extends JpaRepository<Coat, Long> {
    List<Coat> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Coat x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class CoatCalls {
    private final CoatRepository repository;
    private final EntityManager em;

    CoatCalls(CoatRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Coat coat) { repository.save(coat); }

    void saveAndFlush(Coat coat) { repository.saveAndFlush(coat); }

    void saveAll(List<Coat> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Coat> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Coat coat) { repository.delete(coat); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Coat> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Coat> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Coat.class, id); }

    void getReference(Long id) { em.getReference(Coat.class, id); }

    void persist(Coat coat) { em.persist(coat); }

    void merge(Coat coat) { em.merge(coat); }

    void remove(Coat coat) { em.remove(coat); }

    void findAndSave(Long id) {
        Coat coat = repository.findById(id).orElseThrow();
        coat.name = "other";
        repository.save(coat);
    }

    void findAndDelete(Long id) {
        Coat coat = repository.findById(id).orElseThrow();
        repository.delete(coat);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Coat coat) {
        repository.save(coat);
        repository.save(coat);
    }
}

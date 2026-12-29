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

interface LedgeRepository extends JpaRepository<Ledge, String> {
    List<Ledge> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Ledge x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class LedgeCalls {
    private final LedgeRepository repository;
    private final EntityManager em;

    LedgeCalls(LedgeRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Ledge ledge) { repository.save(ledge); }

    void saveAndFlush(Ledge ledge) { repository.saveAndFlush(ledge); }

    void saveAll(List<Ledge> all) { repository.saveAll(all); }

    void findById(String id) { repository.findById(id); }

    void getReferenceById(String id) { repository.getReferenceById(id); }

    void existsById(String id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Ledge> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<String> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Ledge ledge) { repository.delete(ledge); }

    void deleteById(String id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Ledge> all) { repository.deleteAll(all); }

    void deleteAllById(List<String> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Ledge> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<String> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(String id) { em.find(Ledge.class, id); }

    void getReference(String id) { em.getReference(Ledge.class, id); }

    void persist(Ledge ledge) { em.persist(ledge); }

    void merge(Ledge ledge) { em.merge(ledge); }

    void remove(Ledge ledge) { em.remove(ledge); }

    void findAndSave(String id) {
        Ledge ledge = repository.findById(id).orElseThrow();
        ledge.name = "other";
        repository.save(ledge);
    }

    void findAndDelete(String id) {
        Ledge ledge = repository.findById(id).orElseThrow();
        repository.delete(ledge);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(String id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Ledge ledge) {
        repository.save(ledge);
        repository.save(ledge);
    }
}

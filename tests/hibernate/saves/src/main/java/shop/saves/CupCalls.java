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

interface CupRepository extends JpaRepository<Cup, Long> {
    List<Cup> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Cup x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class CupCalls {
    private final CupRepository repository;
    private final EntityManager em;

    CupCalls(CupRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Cup cup) { repository.save(cup); }

    void saveAndFlush(Cup cup) { repository.saveAndFlush(cup); }

    void saveAll(List<Cup> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Cup> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Cup cup) { repository.delete(cup); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Cup> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Cup> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Cup.class, id); }

    void getReference(Long id) { em.getReference(Cup.class, id); }

    void persist(Cup cup) { em.persist(cup); }

    void merge(Cup cup) { em.merge(cup); }

    void remove(Cup cup) { em.remove(cup); }

    void findAndSave(Long id) {
        Cup cup = repository.findById(id).orElseThrow();
        cup.name = "other";
        repository.save(cup);
    }

    void findAndDelete(Long id) {
        Cup cup = repository.findById(id).orElseThrow();
        repository.delete(cup);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Cup cup) {
        repository.save(cup);
        repository.save(cup);
    }
}

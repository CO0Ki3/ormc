package shop.saves;

import jakarta.persistence.EntityManager;
import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.transaction.annotation.Transactional;

interface SpoonRepository extends JpaRepository<Spoon, String> {}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class SpoonCalls {
    private final SpoonRepository repository;
    private final EntityManager em;

    SpoonCalls(SpoonRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Spoon spoon) { repository.save(spoon); }

    void saveAndFlush(Spoon spoon) { repository.saveAndFlush(spoon); }

    void saveAll(List<Spoon> all) { repository.saveAll(all); }

    void findById(String id) { repository.findById(id); }

    void getReferenceById(String id) { repository.getReferenceById(id); }

    void existsById(String id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Spoon> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<String> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Spoon spoon) { repository.delete(spoon); }

    void deleteById(String id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Spoon> all) { repository.deleteAll(all); }

    void deleteAllById(List<String> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Spoon> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<String> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(String id) { em.find(Spoon.class, id); }

    void getReference(String id) { em.getReference(Spoon.class, id); }

    void persist(Spoon spoon) { em.persist(spoon); }

    void merge(Spoon spoon) { em.merge(spoon); }

    void remove(Spoon spoon) { em.remove(spoon); }

    void findAndSave(String id) {
        Spoon spoon = repository.findById(id).orElseThrow();
        spoon.name = "other";
        repository.save(spoon);
    }

    void findAndDelete(String id) {
        Spoon spoon = repository.findById(id).orElseThrow();
        repository.delete(spoon);
    }

    void findTwice(String id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Spoon spoon) {
        repository.save(spoon);
        repository.save(spoon);
    }
}

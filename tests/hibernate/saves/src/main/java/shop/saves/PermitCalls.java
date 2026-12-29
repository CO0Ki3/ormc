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

interface PermitRepository extends JpaRepository<Permit, Long> {
    List<Permit> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Permit x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class PermitCalls {
    private final PermitRepository repository;
    private final EntityManager em;

    PermitCalls(PermitRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Permit permit) { repository.save(permit); }

    void saveAndFlush(Permit permit) { repository.saveAndFlush(permit); }

    void saveAll(List<Permit> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Permit> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Permit permit) { repository.delete(permit); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Permit> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Permit> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Permit.class, id); }

    void getReference(Long id) { em.getReference(Permit.class, id); }

    void persist(Permit permit) { em.persist(permit); }

    void merge(Permit permit) { em.merge(permit); }

    void remove(Permit permit) { em.remove(permit); }

    void findAndSave(Long id) {
        Permit permit = repository.findById(id).orElseThrow();
        permit.name = "other";
        repository.save(permit);
    }

    void findAndDelete(Long id) {
        Permit permit = repository.findById(id).orElseThrow();
        repository.delete(permit);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Permit permit) {
        repository.save(permit);
        repository.save(permit);
    }
}

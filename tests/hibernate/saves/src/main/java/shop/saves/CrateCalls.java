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

interface CrateRepository extends JpaRepository<Crate, Long> {
    List<Crate> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Crate x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class CrateCalls {
    private final CrateRepository repository;
    private final EntityManager em;

    CrateCalls(CrateRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Crate crate) { repository.save(crate); }

    void saveAndFlush(Crate crate) { repository.saveAndFlush(crate); }

    void saveAll(List<Crate> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Crate> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Crate crate) { repository.delete(crate); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Crate> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Crate> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Crate.class, id); }

    void getReference(Long id) { em.getReference(Crate.class, id); }

    void persist(Crate crate) { em.persist(crate); }

    void merge(Crate crate) { em.merge(crate); }

    void remove(Crate crate) { em.remove(crate); }

    void findAndSave(Long id) {
        Crate crate = repository.findById(id).orElseThrow();
        crate.name = "other";
        repository.save(crate);
    }

    void findAndDelete(Long id) {
        Crate crate = repository.findById(id).orElseThrow();
        repository.delete(crate);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Crate crate) {
        repository.save(crate);
        repository.save(crate);
    }
}

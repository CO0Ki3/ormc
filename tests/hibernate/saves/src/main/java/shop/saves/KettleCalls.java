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

interface KettleRepository extends JpaRepository<Kettle, Long> {
    List<Kettle> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Kettle x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class KettleCalls {
    private final KettleRepository repository;
    private final EntityManager em;

    KettleCalls(KettleRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Kettle kettle) { repository.save(kettle); }

    void saveAndFlush(Kettle kettle) { repository.saveAndFlush(kettle); }

    void saveAll(List<Kettle> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Kettle> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Kettle kettle) { repository.delete(kettle); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Kettle> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Kettle> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Kettle.class, id); }

    void getReference(Long id) { em.getReference(Kettle.class, id); }

    void persist(Kettle kettle) { em.persist(kettle); }

    void merge(Kettle kettle) { em.merge(kettle); }

    void remove(Kettle kettle) { em.remove(kettle); }

    void findAndSave(Long id) {
        Kettle kettle = repository.findById(id).orElseThrow();
        kettle.name = "other";
        repository.save(kettle);
    }

    void findAndDelete(Long id) {
        Kettle kettle = repository.findById(id).orElseThrow();
        repository.delete(kettle);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Kettle kettle) {
        repository.save(kettle);
        repository.save(kettle);
    }
}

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

interface LampRepository extends JpaRepository<Lamp, Long> {
    List<Lamp> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Lamp x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class LampCalls {
    private final LampRepository repository;
    private final EntityManager em;

    LampCalls(LampRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Lamp lamp) { repository.save(lamp); }

    void saveAndFlush(Lamp lamp) { repository.saveAndFlush(lamp); }

    void saveAll(List<Lamp> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Lamp> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Lamp lamp) { repository.delete(lamp); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Lamp> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Lamp> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Lamp.class, id); }

    void getReference(Long id) { em.getReference(Lamp.class, id); }

    void persist(Lamp lamp) { em.persist(lamp); }

    void merge(Lamp lamp) { em.merge(lamp); }

    void remove(Lamp lamp) { em.remove(lamp); }

    void findAndSave(Long id) {
        Lamp lamp = repository.findById(id).orElseThrow();
        lamp.name = "other";
        repository.save(lamp);
    }

    void findAndDelete(Long id) {
        Lamp lamp = repository.findById(id).orElseThrow();
        repository.delete(lamp);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Lamp lamp) {
        repository.save(lamp);
        repository.save(lamp);
    }
}

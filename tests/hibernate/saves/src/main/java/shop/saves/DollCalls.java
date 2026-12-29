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

interface DollRepository extends JpaRepository<Doll, Long> {
    List<Doll> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Doll x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class DollCalls {
    private final DollRepository repository;
    private final EntityManager em;

    DollCalls(DollRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Doll doll) { repository.save(doll); }

    void saveAndFlush(Doll doll) { repository.saveAndFlush(doll); }

    void saveAll(List<Doll> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Doll> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Doll doll) { repository.delete(doll); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Doll> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Doll> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Doll.class, id); }

    void getReference(Long id) { em.getReference(Doll.class, id); }

    void persist(Doll doll) { em.persist(doll); }

    void merge(Doll doll) { em.merge(doll); }

    void remove(Doll doll) { em.remove(doll); }

    void findAndSave(Long id) {
        Doll doll = repository.findById(id).orElseThrow();
        doll.name = "other";
        repository.save(doll);
    }

    void findAndDelete(Long id) {
        Doll doll = repository.findById(id).orElseThrow();
        repository.delete(doll);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Doll doll) {
        repository.save(doll);
        repository.save(doll);
    }
}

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

interface ForkRepository extends JpaRepository<Fork, String> {
    List<Fork> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Fork x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ForkCalls {
    private final ForkRepository repository;
    private final EntityManager em;

    ForkCalls(ForkRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Fork fork) { repository.save(fork); }

    void saveAndFlush(Fork fork) { repository.saveAndFlush(fork); }

    void saveAll(List<Fork> all) { repository.saveAll(all); }

    void findById(String id) { repository.findById(id); }

    void getReferenceById(String id) { repository.getReferenceById(id); }

    void existsById(String id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Fork> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<String> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Fork fork) { repository.delete(fork); }

    void deleteById(String id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Fork> all) { repository.deleteAll(all); }

    void deleteAllById(List<String> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Fork> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<String> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(String id) { em.find(Fork.class, id); }

    void getReference(String id) { em.getReference(Fork.class, id); }

    void persist(Fork fork) { em.persist(fork); }

    void merge(Fork fork) { em.merge(fork); }

    void remove(Fork fork) { em.remove(fork); }

    void findAndSave(String id) {
        Fork fork = repository.findById(id).orElseThrow();
        fork.name = "other";
        repository.save(fork);
    }

    void findAndDelete(String id) {
        Fork fork = repository.findById(id).orElseThrow();
        repository.delete(fork);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(String id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Fork fork) {
        repository.save(fork);
        repository.save(fork);
    }
}

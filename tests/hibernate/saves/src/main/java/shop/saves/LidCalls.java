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

interface LidRepository extends JpaRepository<Lid, String> {
    List<Lid> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Lid x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class LidCalls {
    private final LidRepository repository;
    private final EntityManager em;

    LidCalls(LidRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Lid lid) { repository.save(lid); }

    void saveAndFlush(Lid lid) { repository.saveAndFlush(lid); }

    void saveAll(List<Lid> all) { repository.saveAll(all); }

    void findById(String id) { repository.findById(id); }

    void getReferenceById(String id) { repository.getReferenceById(id); }

    void existsById(String id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Lid> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<String> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Lid lid) { repository.delete(lid); }

    void deleteById(String id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Lid> all) { repository.deleteAll(all); }

    void deleteAllById(List<String> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Lid> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<String> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(String id) { em.find(Lid.class, id); }

    void getReference(String id) { em.getReference(Lid.class, id); }

    void persist(Lid lid) { em.persist(lid); }

    void merge(Lid lid) { em.merge(lid); }

    void remove(Lid lid) { em.remove(lid); }

    void findAndSave(String id) {
        Lid lid = repository.findById(id).orElseThrow();
        lid.name = "other";
        repository.save(lid);
    }

    void findAndDelete(String id) {
        Lid lid = repository.findById(id).orElseThrow();
        repository.delete(lid);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(String id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Lid lid) {
        repository.save(lid);
        repository.save(lid);
    }
}

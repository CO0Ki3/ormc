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

interface WokRepository extends JpaRepository<Wok, Long> {
    List<Wok> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Wok x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class WokCalls {
    private final WokRepository repository;
    private final EntityManager em;

    WokCalls(WokRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Wok wok) { repository.save(wok); }

    void saveAndFlush(Wok wok) { repository.saveAndFlush(wok); }

    void saveAll(List<Wok> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Wok> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Wok wok) { repository.delete(wok); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Wok> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Wok> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Wok.class, id); }

    void getReference(Long id) { em.getReference(Wok.class, id); }

    void persist(Wok wok) { em.persist(wok); }

    void merge(Wok wok) { em.merge(wok); }

    void remove(Wok wok) { em.remove(wok); }

    void findAndSave(Long id) {
        Wok wok = repository.findById(id).orElseThrow();
        wok.name = "other";
        repository.save(wok);
    }

    void findAndDelete(Long id) {
        Wok wok = repository.findById(id).orElseThrow();
        repository.delete(wok);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Wok wok) {
        repository.save(wok);
        repository.save(wok);
    }
}

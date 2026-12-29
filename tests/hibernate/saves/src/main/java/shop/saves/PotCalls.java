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

interface PotRepository extends JpaRepository<Pot, Long> {
    List<Pot> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Pot x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class PotCalls {
    private final PotRepository repository;
    private final EntityManager em;

    PotCalls(PotRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Pot pot) { repository.save(pot); }

    void saveAndFlush(Pot pot) { repository.saveAndFlush(pot); }

    void saveAll(List<Pot> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Pot> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Pot pot) { repository.delete(pot); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Pot> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Pot> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Pot.class, id); }

    void getReference(Long id) { em.getReference(Pot.class, id); }

    void persist(Pot pot) { em.persist(pot); }

    void merge(Pot pot) { em.merge(pot); }

    void remove(Pot pot) { em.remove(pot); }

    void findAndSave(Long id) {
        Pot pot = repository.findById(id).orElseThrow();
        pot.name = "other";
        repository.save(pot);
    }

    void findAndDelete(Long id) {
        Pot pot = repository.findById(id).orElseThrow();
        repository.delete(pot);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Pot pot) {
        repository.save(pot);
        repository.save(pot);
    }
}

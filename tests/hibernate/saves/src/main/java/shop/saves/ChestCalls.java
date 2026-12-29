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

interface ChestRepository extends JpaRepository<Chest, Long> {
    List<Chest> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Chest x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ChestCalls {
    private final ChestRepository repository;
    private final EntityManager em;

    ChestCalls(ChestRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Chest chest) { repository.save(chest); }

    void saveAndFlush(Chest chest) { repository.saveAndFlush(chest); }

    void saveAll(List<Chest> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Chest> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Chest chest) { repository.delete(chest); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Chest> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Chest> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Chest.class, id); }

    void getReference(Long id) { em.getReference(Chest.class, id); }

    void persist(Chest chest) { em.persist(chest); }

    void merge(Chest chest) { em.merge(chest); }

    void remove(Chest chest) { em.remove(chest); }

    void findAndSave(Long id) {
        Chest chest = repository.findById(id).orElseThrow();
        chest.name = "other";
        repository.save(chest);
    }

    void findAndDelete(Long id) {
        Chest chest = repository.findById(id).orElseThrow();
        repository.delete(chest);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Chest chest) {
        repository.save(chest);
        repository.save(chest);
    }
}

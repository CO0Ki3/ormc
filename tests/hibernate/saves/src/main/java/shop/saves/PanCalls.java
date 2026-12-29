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

interface PanRepository extends JpaRepository<Pan, Long> {
    List<Pan> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Pan x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class PanCalls {
    private final PanRepository repository;
    private final EntityManager em;

    PanCalls(PanRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Pan pan) { repository.save(pan); }

    void saveAndFlush(Pan pan) { repository.saveAndFlush(pan); }

    void saveAll(List<Pan> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Pan> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Pan pan) { repository.delete(pan); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Pan> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Pan> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Pan.class, id); }

    void getReference(Long id) { em.getReference(Pan.class, id); }

    void persist(Pan pan) { em.persist(pan); }

    void merge(Pan pan) { em.merge(pan); }

    void remove(Pan pan) { em.remove(pan); }

    void findAndSave(Long id) {
        Pan pan = repository.findById(id).orElseThrow();
        pan.name = "other";
        repository.save(pan);
    }

    void findAndDelete(Long id) {
        Pan pan = repository.findById(id).orElseThrow();
        repository.delete(pan);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Pan pan) {
        repository.save(pan);
        repository.save(pan);
    }
}

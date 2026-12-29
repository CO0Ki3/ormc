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

interface BoxRepository extends JpaRepository<Box, Long> {
    List<Box> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Box x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class BoxCalls {
    private final BoxRepository repository;
    private final EntityManager em;

    BoxCalls(BoxRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Box box) { repository.save(box); }

    void saveAndFlush(Box box) { repository.saveAndFlush(box); }

    void saveAll(List<Box> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Box> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Box box) { repository.delete(box); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Box> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Box> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Box.class, id); }

    void getReference(Long id) { em.getReference(Box.class, id); }

    void persist(Box box) { em.persist(box); }

    void merge(Box box) { em.merge(box); }

    void remove(Box box) { em.remove(box); }

    void findAndSave(Long id) {
        Box box = repository.findById(id).orElseThrow();
        box.name = "other";
        repository.save(box);
    }

    void findAndDelete(Long id) {
        Box box = repository.findById(id).orElseThrow();
        repository.delete(box);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Box box) {
        repository.save(box);
        repository.save(box);
    }
}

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

interface MugRepository extends JpaRepository<Mug, Long> {
    List<Mug> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Mug x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class MugCalls {
    private final MugRepository repository;
    private final EntityManager em;

    MugCalls(MugRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Mug mug) { repository.save(mug); }

    void saveAndFlush(Mug mug) { repository.saveAndFlush(mug); }

    void saveAll(List<Mug> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Mug> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Mug mug) { repository.delete(mug); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Mug> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Mug> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Mug.class, id); }

    void getReference(Long id) { em.getReference(Mug.class, id); }

    void persist(Mug mug) { em.persist(mug); }

    void merge(Mug mug) { em.merge(mug); }

    void remove(Mug mug) { em.remove(mug); }

    void findAndSave(Long id) {
        Mug mug = repository.findById(id).orElseThrow();
        mug.name = "other";
        repository.save(mug);
    }

    void findAndDelete(Long id) {
        Mug mug = repository.findById(id).orElseThrow();
        repository.delete(mug);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Mug mug) {
        repository.save(mug);
        repository.save(mug);
    }
}

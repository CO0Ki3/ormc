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

interface ChairRepository extends JpaRepository<Chair, Long> {
    List<Chair> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Chair x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ChairCalls {
    private final ChairRepository repository;
    private final EntityManager em;

    ChairCalls(ChairRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Chair chair) { repository.save(chair); }

    void saveAndFlush(Chair chair) { repository.saveAndFlush(chair); }

    void saveAll(List<Chair> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Chair> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Chair chair) { repository.delete(chair); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Chair> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Chair> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Chair.class, id); }

    void getReference(Long id) { em.getReference(Chair.class, id); }

    void persist(Chair chair) { em.persist(chair); }

    void merge(Chair chair) { em.merge(chair); }

    void remove(Chair chair) { em.remove(chair); }

    void findAndSave(Long id) {
        Chair chair = repository.findById(id).orElseThrow();
        chair.name = "other";
        repository.save(chair);
    }

    void findAndDelete(Long id) {
        Chair chair = repository.findById(id).orElseThrow();
        repository.delete(chair);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Chair chair) {
        repository.save(chair);
        repository.save(chair);
    }
}

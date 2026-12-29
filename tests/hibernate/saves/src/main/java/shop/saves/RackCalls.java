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

interface RackRepository extends JpaRepository<Rack, Long> {
    List<Rack> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Rack x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class RackCalls {
    private final RackRepository repository;
    private final EntityManager em;

    RackCalls(RackRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Rack rack) { repository.save(rack); }

    void saveAndFlush(Rack rack) { repository.saveAndFlush(rack); }

    void saveAll(List<Rack> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Rack> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Rack rack) { repository.delete(rack); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Rack> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Rack> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Rack.class, id); }

    void getReference(Long id) { em.getReference(Rack.class, id); }

    void persist(Rack rack) { em.persist(rack); }

    void merge(Rack rack) { em.merge(rack); }

    void remove(Rack rack) { em.remove(rack); }

    void findAndSave(Long id) {
        Rack rack = repository.findById(id).orElseThrow();
        rack.name = "other";
        repository.save(rack);
    }

    void findAndDelete(Long id) {
        Rack rack = repository.findById(id).orElseThrow();
        repository.delete(rack);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Rack rack) {
        repository.save(rack);
        repository.save(rack);
    }
}

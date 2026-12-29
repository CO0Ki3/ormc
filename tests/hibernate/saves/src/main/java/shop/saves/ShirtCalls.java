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

interface ShirtRepository extends JpaRepository<Shirt, Long> {
    List<Shirt> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Shirt x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ShirtCalls {
    private final ShirtRepository repository;
    private final EntityManager em;

    ShirtCalls(ShirtRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Shirt shirt) { repository.save(shirt); }

    void saveAndFlush(Shirt shirt) { repository.saveAndFlush(shirt); }

    void saveAll(List<Shirt> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Shirt> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Shirt shirt) { repository.delete(shirt); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Shirt> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Shirt> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Shirt.class, id); }

    void getReference(Long id) { em.getReference(Shirt.class, id); }

    void persist(Shirt shirt) { em.persist(shirt); }

    void merge(Shirt shirt) { em.merge(shirt); }

    void remove(Shirt shirt) { em.remove(shirt); }

    void findAndSave(Long id) {
        Shirt shirt = repository.findById(id).orElseThrow();
        shirt.name = "other";
        repository.save(shirt);
    }

    void findAndDelete(Long id) {
        Shirt shirt = repository.findById(id).orElseThrow();
        repository.delete(shirt);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Shirt shirt) {
        repository.save(shirt);
        repository.save(shirt);
    }
}

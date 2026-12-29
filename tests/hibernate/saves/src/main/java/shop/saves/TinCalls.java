package shop.saves;

import jakarta.persistence.EntityManager;
import java.util.List;
import java.util.UUID;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;
import org.springframework.transaction.annotation.Transactional;

interface TinRepository extends JpaRepository<Tin, UUID> {
    List<Tin> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Tin x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class TinCalls {
    private final TinRepository repository;
    private final EntityManager em;

    TinCalls(TinRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Tin tin) { repository.save(tin); }

    void saveAndFlush(Tin tin) { repository.saveAndFlush(tin); }

    void saveAll(List<Tin> all) { repository.saveAll(all); }

    void findById(UUID id) { repository.findById(id); }

    void getReferenceById(UUID id) { repository.getReferenceById(id); }

    void existsById(UUID id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Tin> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<UUID> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Tin tin) { repository.delete(tin); }

    void deleteById(UUID id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Tin> all) { repository.deleteAll(all); }

    void deleteAllById(List<UUID> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Tin> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<UUID> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(UUID id) { em.find(Tin.class, id); }

    void getReference(UUID id) { em.getReference(Tin.class, id); }

    void persist(Tin tin) { em.persist(tin); }

    void merge(Tin tin) { em.merge(tin); }

    void remove(Tin tin) { em.remove(tin); }

    void findAndSave(UUID id) {
        Tin tin = repository.findById(id).orElseThrow();
        tin.name = "other";
        repository.save(tin);
    }

    void findAndDelete(UUID id) {
        Tin tin = repository.findById(id).orElseThrow();
        repository.delete(tin);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(UUID id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Tin tin) {
        repository.save(tin);
        repository.save(tin);
    }
}

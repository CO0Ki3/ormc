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

interface KnifeRepository extends JpaRepository<Knife, Long> {
    List<Knife> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Knife x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class KnifeCalls {
    private final KnifeRepository repository;
    private final EntityManager em;

    KnifeCalls(KnifeRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Knife knife) { repository.save(knife); }

    void saveAndFlush(Knife knife) { repository.saveAndFlush(knife); }

    void saveAll(List<Knife> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Knife> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Knife knife) { repository.delete(knife); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Knife> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Knife> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Knife.class, id); }

    void getReference(Long id) { em.getReference(Knife.class, id); }

    void persist(Knife knife) { em.persist(knife); }

    void merge(Knife knife) { em.merge(knife); }

    void remove(Knife knife) { em.remove(knife); }

    void findAndSave(Long id) {
        Knife knife = repository.findById(id).orElseThrow();
        knife.name = "other";
        repository.save(knife);
    }

    void findAndDelete(Long id) {
        Knife knife = repository.findById(id).orElseThrow();
        repository.delete(knife);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Knife knife) {
        repository.save(knife);
        repository.save(knife);
    }
}

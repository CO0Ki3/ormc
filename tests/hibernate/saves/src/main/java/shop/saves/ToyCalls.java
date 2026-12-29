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

interface ToyRepository extends JpaRepository<Toy, Long> {
    List<Toy> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Toy x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ToyCalls {
    private final ToyRepository repository;
    private final EntityManager em;

    ToyCalls(ToyRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Toy toy) { repository.save(toy); }

    void saveAndFlush(Toy toy) { repository.saveAndFlush(toy); }

    void saveAll(List<Toy> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Toy> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Toy toy) { repository.delete(toy); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Toy> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Toy> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Toy.class, id); }

    void getReference(Long id) { em.getReference(Toy.class, id); }

    void persist(Toy toy) { em.persist(toy); }

    void merge(Toy toy) { em.merge(toy); }

    void remove(Toy toy) { em.remove(toy); }

    void findAndSave(Long id) {
        Toy toy = repository.findById(id).orElseThrow();
        toy.name = "other";
        repository.save(toy);
    }

    void findAndDelete(Long id) {
        Toy toy = repository.findById(id).orElseThrow();
        repository.delete(toy);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Toy toy) {
        repository.save(toy);
        repository.save(toy);
    }
}

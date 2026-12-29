package shop.saves;

import jakarta.persistence.EntityManager;
import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.transaction.annotation.Transactional;

interface PlateRepository extends JpaRepository<Plate, Long> {}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class PlateCalls {
    private final PlateRepository repository;
    private final EntityManager em;

    PlateCalls(PlateRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Plate plate) { repository.save(plate); }

    void saveAndFlush(Plate plate) { repository.saveAndFlush(plate); }

    void saveAll(List<Plate> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Plate> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Plate plate) { repository.delete(plate); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Plate> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Plate> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Plate.class, id); }

    void getReference(Long id) { em.getReference(Plate.class, id); }

    void persist(Plate plate) { em.persist(plate); }

    void merge(Plate plate) { em.merge(plate); }

    void remove(Plate plate) { em.remove(plate); }

    void findAndSave(Long id) {
        Plate plate = repository.findById(id).orElseThrow();
        plate.name = "other";
        repository.save(plate);
    }

    void findAndDelete(Long id) {
        Plate plate = repository.findById(id).orElseThrow();
        repository.delete(plate);
    }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Plate plate) {
        repository.save(plate);
        repository.save(plate);
    }
}

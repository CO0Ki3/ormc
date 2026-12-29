package shop.saves;

import jakarta.persistence.EntityManager;
import java.util.List;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.transaction.annotation.Transactional;

interface DeskLampRepository extends JpaRepository<DeskLamp, Long> {}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class DeskLampCalls {
    private final DeskLampRepository repository;
    private final EntityManager em;

    DeskLampCalls(DeskLampRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(DeskLamp deskLamp) { repository.save(deskLamp); }

    void saveAndFlush(DeskLamp deskLamp) { repository.saveAndFlush(deskLamp); }

    void saveAll(List<DeskLamp> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<DeskLamp> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(DeskLamp deskLamp) { repository.delete(deskLamp); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<DeskLamp> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<DeskLamp> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(DeskLamp.class, id); }

    void getReference(Long id) { em.getReference(DeskLamp.class, id); }

    void persist(DeskLamp deskLamp) { em.persist(deskLamp); }

    void merge(DeskLamp deskLamp) { em.merge(deskLamp); }

    void remove(DeskLamp deskLamp) { em.remove(deskLamp); }

    void findAndSave(Long id) {
        DeskLamp deskLamp = repository.findById(id).orElseThrow();
        deskLamp.name = "other";
        repository.save(deskLamp);
    }

    void findAndDelete(Long id) {
        DeskLamp deskLamp = repository.findById(id).orElseThrow();
        repository.delete(deskLamp);
    }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(DeskLamp deskLamp) {
        repository.save(deskLamp);
        repository.save(deskLamp);
    }
}

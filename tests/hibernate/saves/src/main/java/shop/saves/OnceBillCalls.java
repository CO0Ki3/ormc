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

interface OnceBillRepository extends JpaRepository<OnceBill, Long> {
    List<OnceBill> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from OnceBill x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class OnceBillCalls {
    private final OnceBillRepository repository;
    private final EntityManager em;

    OnceBillCalls(OnceBillRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(OnceBill onceBill) { repository.save(onceBill); }

    void saveAndFlush(OnceBill onceBill) { repository.saveAndFlush(onceBill); }

    void saveAll(List<OnceBill> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<OnceBill> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(OnceBill onceBill) { repository.delete(onceBill); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<OnceBill> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<OnceBill> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(OnceBill.class, id); }

    void getReference(Long id) { em.getReference(OnceBill.class, id); }

    void persist(OnceBill onceBill) { em.persist(onceBill); }

    void merge(OnceBill onceBill) { em.merge(onceBill); }

    void remove(OnceBill onceBill) { em.remove(onceBill); }

    void findAndSave(Long id) {
        OnceBill onceBill = repository.findById(id).orElseThrow();
        onceBill.name = "other";
        repository.save(onceBill);
    }

    void findAndDelete(Long id) {
        OnceBill onceBill = repository.findById(id).orElseThrow();
        repository.delete(onceBill);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(OnceBill onceBill) {
        repository.save(onceBill);
        repository.save(onceBill);
    }
}

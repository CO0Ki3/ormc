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

interface BillRepository extends JpaRepository<Bill, Long> {
    List<Bill> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Bill x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class BillCalls {
    private final BillRepository repository;
    private final EntityManager em;

    BillCalls(BillRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Bill bill) { repository.save(bill); }

    void saveAndFlush(Bill bill) { repository.saveAndFlush(bill); }

    void saveAll(List<Bill> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Bill> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Bill bill) { repository.delete(bill); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Bill> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Bill> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Bill.class, id); }

    void getReference(Long id) { em.getReference(Bill.class, id); }

    void persist(Bill bill) { em.persist(bill); }

    void merge(Bill bill) { em.merge(bill); }

    void remove(Bill bill) { em.remove(bill); }

    void findAndSave(Long id) {
        Bill bill = repository.findById(id).orElseThrow();
        bill.name = "other";
        repository.save(bill);
    }

    void findAndDelete(Long id) {
        Bill bill = repository.findById(id).orElseThrow();
        repository.delete(bill);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Bill bill) {
        repository.save(bill);
        repository.save(bill);
    }
}

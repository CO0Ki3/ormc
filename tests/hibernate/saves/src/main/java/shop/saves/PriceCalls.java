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

interface PriceRepository extends JpaRepository<Price, PriceId> {
    List<Price> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Price x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class PriceCalls {
    private final PriceRepository repository;
    private final EntityManager em;

    PriceCalls(PriceRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Price price) { repository.save(price); }

    void saveAndFlush(Price price) { repository.saveAndFlush(price); }

    void saveAll(List<Price> all) { repository.saveAll(all); }

    void findById(PriceId id) { repository.findById(id); }

    void getReferenceById(PriceId id) { repository.getReferenceById(id); }

    void existsById(PriceId id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Price> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<PriceId> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Price price) { repository.delete(price); }

    void deleteById(PriceId id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Price> all) { repository.deleteAll(all); }

    void deleteAllById(List<PriceId> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Price> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<PriceId> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(PriceId id) { em.find(Price.class, id); }

    void getReference(PriceId id) { em.getReference(Price.class, id); }

    void persist(Price price) { em.persist(price); }

    void merge(Price price) { em.merge(price); }

    void remove(Price price) { em.remove(price); }

    void findAndSave(PriceId id) {
        Price price = repository.findById(id).orElseThrow();
        price.name = "other";
        repository.save(price);
    }

    void findAndDelete(PriceId id) {
        Price price = repository.findById(id).orElseThrow();
        repository.delete(price);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(PriceId id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Price price) {
        repository.save(price);
        repository.save(price);
    }
}

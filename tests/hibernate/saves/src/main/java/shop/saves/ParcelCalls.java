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

interface ParcelRepository extends JpaRepository<Parcel, Long> {
    List<Parcel> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Parcel x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ParcelCalls {
    private final ParcelRepository repository;
    private final EntityManager em;

    ParcelCalls(ParcelRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Parcel parcel) { repository.save(parcel); }

    void saveAndFlush(Parcel parcel) { repository.saveAndFlush(parcel); }

    void saveAll(List<Parcel> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Parcel> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Parcel parcel) { repository.delete(parcel); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Parcel> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Parcel> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Parcel.class, id); }

    void getReference(Long id) { em.getReference(Parcel.class, id); }

    void persist(Parcel parcel) { em.persist(parcel); }

    void merge(Parcel parcel) { em.merge(parcel); }

    void remove(Parcel parcel) { em.remove(parcel); }

    void findAndSave(Long id) {
        Parcel parcel = repository.findById(id).orElseThrow();
        parcel.name = "other";
        repository.save(parcel);
    }

    void findAndDelete(Long id) {
        Parcel parcel = repository.findById(id).orElseThrow();
        repository.delete(parcel);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Parcel parcel) {
        repository.save(parcel);
        repository.save(parcel);
    }
}

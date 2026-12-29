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

interface WriterRepository extends JpaRepository<Writer, Long> {
    List<Writer> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Writer x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class WriterCalls {
    private final WriterRepository repository;
    private final EntityManager em;

    WriterCalls(WriterRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Writer writer) { repository.save(writer); }

    void saveAndFlush(Writer writer) { repository.saveAndFlush(writer); }

    void saveAll(List<Writer> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Writer> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Writer writer) { repository.delete(writer); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Writer> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Writer> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Writer.class, id); }

    void getReference(Long id) { em.getReference(Writer.class, id); }

    void persist(Writer writer) { em.persist(writer); }

    void merge(Writer writer) { em.merge(writer); }

    void remove(Writer writer) { em.remove(writer); }

    void findAndSave(Long id) {
        Writer writer = repository.findById(id).orElseThrow();
        writer.name = "other";
        repository.save(writer);
    }

    void findAndDelete(Long id) {
        Writer writer = repository.findById(id).orElseThrow();
        repository.delete(writer);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Writer writer) {
        repository.save(writer);
        repository.save(writer);
    }
}

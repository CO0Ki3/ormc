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

interface JarRepository extends JpaRepository<Jar, Long> {
    List<Jar> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Jar x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class JarCalls {
    private final JarRepository repository;
    private final EntityManager em;

    JarCalls(JarRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Jar jar) { repository.save(jar); }

    void saveAndFlush(Jar jar) { repository.saveAndFlush(jar); }

    void saveAll(List<Jar> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Jar> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Jar jar) { repository.delete(jar); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Jar> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Jar> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Jar.class, id); }

    void getReference(Long id) { em.getReference(Jar.class, id); }

    void persist(Jar jar) { em.persist(jar); }

    void merge(Jar jar) { em.merge(jar); }

    void remove(Jar jar) { em.remove(jar); }

    void findAndSave(Long id) {
        Jar jar = repository.findById(id).orElseThrow();
        jar.name = "other";
        repository.save(jar);
    }

    void findAndDelete(Long id) {
        Jar jar = repository.findById(id).orElseThrow();
        repository.delete(jar);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Jar jar) {
        repository.save(jar);
        repository.save(jar);
    }
}

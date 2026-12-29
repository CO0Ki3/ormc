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

interface TeaRepository extends JpaRepository<Tea, Long> {
    List<Tea> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Tea x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class TeaCalls {
    private final TeaRepository repository;
    private final EntityManager em;

    TeaCalls(TeaRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Tea tea) { repository.save(tea); }

    void saveAndFlush(Tea tea) { repository.saveAndFlush(tea); }

    void saveAll(List<Tea> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Tea> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Tea tea) { repository.delete(tea); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Tea> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Tea> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Tea.class, id); }

    void getReference(Long id) { em.getReference(Tea.class, id); }

    void persist(Tea tea) { em.persist(tea); }

    void merge(Tea tea) { em.merge(tea); }

    void remove(Tea tea) { em.remove(tea); }

    void findAndSave(Long id) {
        Tea tea = repository.findById(id).orElseThrow();
        tea.name = "other";
        repository.save(tea);
    }

    void findAndDelete(Long id) {
        Tea tea = repository.findById(id).orElseThrow();
        repository.delete(tea);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Tea tea) {
        repository.save(tea);
        repository.save(tea);
    }
}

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

interface LetterRepository extends JpaRepository<Letter, Long> {
    List<Letter> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Letter x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class LetterCalls {
    private final LetterRepository repository;
    private final EntityManager em;

    LetterCalls(LetterRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Letter letter) { repository.save(letter); }

    void saveAndFlush(Letter letter) { repository.saveAndFlush(letter); }

    void saveAll(List<Letter> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Letter> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Letter letter) { repository.delete(letter); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Letter> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Letter> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Letter.class, id); }

    void getReference(Long id) { em.getReference(Letter.class, id); }

    void persist(Letter letter) { em.persist(letter); }

    void merge(Letter letter) { em.merge(letter); }

    void remove(Letter letter) { em.remove(letter); }

    void findAndSave(Long id) {
        Letter letter = repository.findById(id).orElseThrow();
        letter.name = "other";
        repository.save(letter);
    }

    void findAndDelete(Long id) {
        Letter letter = repository.findById(id).orElseThrow();
        repository.delete(letter);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Letter letter) {
        repository.save(letter);
        repository.save(letter);
    }
}

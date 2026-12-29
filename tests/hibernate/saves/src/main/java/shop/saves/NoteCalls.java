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

interface NoteRepository extends JpaRepository<Note, Long> {
    List<Note> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Note x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class NoteCalls {
    private final NoteRepository repository;
    private final EntityManager em;

    NoteCalls(NoteRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Note note) { repository.save(note); }

    void saveAndFlush(Note note) { repository.saveAndFlush(note); }

    void saveAll(List<Note> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Note> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Note note) { repository.delete(note); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Note> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Note> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Note.class, id); }

    void getReference(Long id) { em.getReference(Note.class, id); }

    void persist(Note note) { em.persist(note); }

    void merge(Note note) { em.merge(note); }

    void remove(Note note) { em.remove(note); }

    void findAndSave(Long id) {
        Note note = repository.findById(id).orElseThrow();
        note.name = "other";
        repository.save(note);
    }

    void findAndDelete(Long id) {
        Note note = repository.findById(id).orElseThrow();
        repository.delete(note);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Note note) {
        repository.save(note);
        repository.save(note);
    }
}

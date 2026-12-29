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

interface FilmRepository extends JpaRepository<Film, Long> {
    List<Film> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Film x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class FilmCalls {
    private final FilmRepository repository;
    private final EntityManager em;

    FilmCalls(FilmRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Film film) { repository.save(film); }

    void saveAndFlush(Film film) { repository.saveAndFlush(film); }

    void saveAll(List<Film> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Film> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Film film) { repository.delete(film); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Film> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Film> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Film.class, id); }

    void getReference(Long id) { em.getReference(Film.class, id); }

    void persist(Film film) { em.persist(film); }

    void merge(Film film) { em.merge(film); }

    void remove(Film film) { em.remove(film); }

    void findAndSave(Long id) {
        Film film = repository.findById(id).orElseThrow();
        film.name = "other";
        repository.save(film);
    }

    void findAndDelete(Long id) {
        Film film = repository.findById(id).orElseThrow();
        repository.delete(film);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Film film) {
        repository.save(film);
        repository.save(film);
    }
}

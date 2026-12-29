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

interface BookRepository extends JpaRepository<Book, Long> {
    List<Book> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Book x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class BookCalls {
    private final BookRepository repository;
    private final EntityManager em;

    BookCalls(BookRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Book book) { repository.save(book); }

    void saveAndFlush(Book book) { repository.saveAndFlush(book); }

    void saveAll(List<Book> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Book> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Book book) { repository.delete(book); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Book> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Book> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Book.class, id); }

    void getReference(Long id) { em.getReference(Book.class, id); }

    void persist(Book book) { em.persist(book); }

    void merge(Book book) { em.merge(book); }

    void remove(Book book) { em.remove(book); }

    void findAndSave(Long id) {
        Book book = repository.findById(id).orElseThrow();
        book.name = "other";
        repository.save(book);
    }

    void findAndDelete(Long id) {
        Book book = repository.findById(id).orElseThrow();
        repository.delete(book);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Book book) {
        repository.save(book);
        repository.save(book);
    }
}

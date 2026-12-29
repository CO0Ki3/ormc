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

interface PersonRepository extends JpaRepository<Person, Long> {
    List<Person> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Person x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class PersonCalls {
    private final PersonRepository repository;
    private final EntityManager em;

    PersonCalls(PersonRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Person person) { repository.save(person); }

    void saveAndFlush(Person person) { repository.saveAndFlush(person); }

    void saveAll(List<Person> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Person> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Person person) { repository.delete(person); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Person> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Person> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Person.class, id); }

    void getReference(Long id) { em.getReference(Person.class, id); }

    void persist(Person person) { em.persist(person); }

    void merge(Person person) { em.merge(person); }

    void remove(Person person) { em.remove(person); }

    void findAndSave(Long id) {
        Person person = repository.findById(id).orElseThrow();
        person.name = "other";
        repository.save(person);
    }

    void findAndDelete(Long id) {
        Person person = repository.findById(id).orElseThrow();
        repository.delete(person);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Person person) {
        repository.save(person);
        repository.save(person);
    }
}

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

interface DrinkRepository extends JpaRepository<Drink, Long> {
    List<Drink> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Drink x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class DrinkCalls {
    private final DrinkRepository repository;
    private final EntityManager em;

    DrinkCalls(DrinkRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Drink drink) { repository.save(drink); }

    void saveAndFlush(Drink drink) { repository.saveAndFlush(drink); }

    void saveAll(List<Drink> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Drink> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Drink drink) { repository.delete(drink); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Drink> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Drink> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Drink.class, id); }

    void getReference(Long id) { em.getReference(Drink.class, id); }

    void persist(Drink drink) { em.persist(drink); }

    void merge(Drink drink) { em.merge(drink); }

    void remove(Drink drink) { em.remove(drink); }

    void findAndSave(Long id) {
        Drink drink = repository.findById(id).orElseThrow();
        drink.name = "other";
        repository.save(drink);
    }

    void findAndDelete(Long id) {
        Drink drink = repository.findById(id).orElseThrow();
        repository.delete(drink);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Drink drink) {
        repository.save(drink);
        repository.save(drink);
    }
}

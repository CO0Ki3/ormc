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

interface DishRepository extends JpaRepository<Dish, DishId> {
    List<Dish> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Dish x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class DishCalls {
    private final DishRepository repository;
    private final EntityManager em;

    DishCalls(DishRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Dish dish) { repository.save(dish); }

    void saveAndFlush(Dish dish) { repository.saveAndFlush(dish); }

    void saveAll(List<Dish> all) { repository.saveAll(all); }

    void findById(DishId id) { repository.findById(id); }

    void getReferenceById(DishId id) { repository.getReferenceById(id); }

    void existsById(DishId id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Dish> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<DishId> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Dish dish) { repository.delete(dish); }

    void deleteById(DishId id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Dish> all) { repository.deleteAll(all); }

    void deleteAllById(List<DishId> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Dish> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<DishId> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(DishId id) { em.find(Dish.class, id); }

    void getReference(DishId id) { em.getReference(Dish.class, id); }

    void persist(Dish dish) { em.persist(dish); }

    void merge(Dish dish) { em.merge(dish); }

    void remove(Dish dish) { em.remove(dish); }

    void findAndSave(DishId id) {
        Dish dish = repository.findById(id).orElseThrow();
        dish.name = "other";
        repository.save(dish);
    }

    void findAndDelete(DishId id) {
        Dish dish = repository.findById(id).orElseThrow();
        repository.delete(dish);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(DishId id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Dish dish) {
        repository.save(dish);
        repository.save(dish);
    }
}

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

interface OrderRepository extends JpaRepository<Order, Long> {
    List<Order> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Order x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class OrderCalls {
    private final OrderRepository repository;
    private final EntityManager em;

    OrderCalls(OrderRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Order order) { repository.save(order); }

    void saveAndFlush(Order order) { repository.saveAndFlush(order); }

    void saveAll(List<Order> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Order> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Order order) { repository.delete(order); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Order> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Order> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Order.class, id); }

    void getReference(Long id) { em.getReference(Order.class, id); }

    void persist(Order order) { em.persist(order); }

    void merge(Order order) { em.merge(order); }

    void remove(Order order) { em.remove(order); }

    void findAndSave(Long id) {
        Order order = repository.findById(id).orElseThrow();
        order.name = "other";
        repository.save(order);
    }

    void findAndDelete(Long id) {
        Order order = repository.findById(id).orElseThrow();
        repository.delete(order);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Order order) {
        repository.save(order);
        repository.save(order);
    }
}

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

interface CartRepository extends JpaRepository<Cart, Long> {
    List<Cart> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Cart x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class CartCalls {
    private final CartRepository repository;
    private final EntityManager em;

    CartCalls(CartRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Cart cart) { repository.save(cart); }

    void saveAndFlush(Cart cart) { repository.saveAndFlush(cart); }

    void saveAll(List<Cart> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Cart> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Cart cart) { repository.delete(cart); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Cart> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Cart> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Cart.class, id); }

    void getReference(Long id) { em.getReference(Cart.class, id); }

    void persist(Cart cart) { em.persist(cart); }

    void merge(Cart cart) { em.merge(cart); }

    void remove(Cart cart) { em.remove(cart); }

    void findAndSave(Long id) {
        Cart cart = repository.findById(id).orElseThrow();
        cart.name = "other";
        repository.save(cart);
    }

    void findAndDelete(Long id) {
        Cart cart = repository.findById(id).orElseThrow();
        repository.delete(cart);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Cart cart) {
        repository.save(cart);
        repository.save(cart);
    }
}

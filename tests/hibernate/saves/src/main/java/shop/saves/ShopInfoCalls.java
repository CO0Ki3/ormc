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

interface ShopInfoRepository extends JpaRepository<ShopInfo, Long> {
    List<ShopInfo> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from shop_info x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ShopInfoCalls {
    private final ShopInfoRepository repository;
    private final EntityManager em;

    ShopInfoCalls(ShopInfoRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(ShopInfo shopInfo) { repository.save(shopInfo); }

    void saveAndFlush(ShopInfo shopInfo) { repository.saveAndFlush(shopInfo); }

    void saveAll(List<ShopInfo> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<ShopInfo> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(ShopInfo shopInfo) { repository.delete(shopInfo); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<ShopInfo> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<ShopInfo> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(ShopInfo.class, id); }

    void getReference(Long id) { em.getReference(ShopInfo.class, id); }

    void persist(ShopInfo shopInfo) { em.persist(shopInfo); }

    void merge(ShopInfo shopInfo) { em.merge(shopInfo); }

    void remove(ShopInfo shopInfo) { em.remove(shopInfo); }

    void findAndSave(Long id) {
        ShopInfo shopInfo = repository.findById(id).orElseThrow();
        shopInfo.name = "other";
        repository.save(shopInfo);
    }

    void findAndDelete(Long id) {
        ShopInfo shopInfo = repository.findById(id).orElseThrow();
        repository.delete(shopInfo);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(ShopInfo shopInfo) {
        repository.save(shopInfo);
        repository.save(shopInfo);
    }
}

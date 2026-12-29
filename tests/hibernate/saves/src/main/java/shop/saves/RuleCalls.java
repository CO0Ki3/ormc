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

interface RuleRepository extends JpaRepository<Rule, Long> {
    List<Rule> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Rule x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class RuleCalls {
    private final RuleRepository repository;
    private final EntityManager em;

    RuleCalls(RuleRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Rule rule) { repository.save(rule); }

    void saveAndFlush(Rule rule) { repository.saveAndFlush(rule); }

    void saveAll(List<Rule> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Rule> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Rule rule) { repository.delete(rule); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Rule> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Rule> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Rule.class, id); }

    void getReference(Long id) { em.getReference(Rule.class, id); }

    void persist(Rule rule) { em.persist(rule); }

    void merge(Rule rule) { em.merge(rule); }

    void remove(Rule rule) { em.remove(rule); }

    void findAndSave(Long id) {
        Rule rule = repository.findById(id).orElseThrow();
        rule.name = "other";
        repository.save(rule);
    }

    void findAndDelete(Long id) {
        Rule rule = repository.findById(id).orElseThrow();
        repository.delete(rule);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Rule rule) {
        repository.save(rule);
        repository.save(rule);
    }
}

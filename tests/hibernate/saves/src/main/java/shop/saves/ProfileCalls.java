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

interface ProfileRepository extends JpaRepository<Profile, Long> {
    List<Profile> deleteByText(String text);

    long removeByText(String text);

    @Modifying @Query("delete from Profile x where x.text = :text")
    int dropByText(@Param("text") String text);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class ProfileCalls {
    private final ProfileRepository repository;
    private final EntityManager em;

    ProfileCalls(ProfileRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Profile profile) { repository.save(profile); }

    void saveAndFlush(Profile profile) { repository.saveAndFlush(profile); }

    void saveAll(List<Profile> all) { repository.saveAll(all); }

    void findById(Long id) { repository.findById(id); }

    void getReferenceById(Long id) { repository.getReferenceById(id); }

    void existsById(Long id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("text")); }

    Page<Profile> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<Long> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Profile profile) { repository.delete(profile); }

    void deleteById(Long id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Profile> all) { repository.deleteAll(all); }

    void deleteAllById(List<Long> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Profile> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<Long> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(Long id) { em.find(Profile.class, id); }

    void getReference(Long id) { em.getReference(Profile.class, id); }

    void persist(Profile profile) { em.persist(profile); }

    void merge(Profile profile) { em.merge(profile); }

    void remove(Profile profile) { em.remove(profile); }

    void findAndSave(Long id) {
        Profile profile = repository.findById(id).orElseThrow();
        profile.text = "other";
        repository.save(profile);
    }

    void findAndDelete(Long id) {
        Profile profile = repository.findById(id).orElseThrow();
        repository.delete(profile);
    }

    void deleteByName(String name) { repository.deleteByText(name); }

    void removeByName(String name) { repository.removeByText(name); }

    void dropByName(String name) { repository.dropByText(name); }

    void findTwice(Long id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Profile profile) {
        repository.save(profile);
        repository.save(profile);
    }
}

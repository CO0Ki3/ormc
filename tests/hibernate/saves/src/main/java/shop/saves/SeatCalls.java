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

interface SeatRepository extends JpaRepository<Seat, SeatId> {
    List<Seat> deleteByName(String name);

    long removeByName(String name);

    @Modifying @Query("delete from Seat x where x.name = :name")
    int dropByName(@Param("name") String name);
}

/** Every call that a repository has without saying so, and those of an entity manager. */
@Transactional
class SeatCalls {
    private final SeatRepository repository;
    private final EntityManager em;

    SeatCalls(SeatRepository repository, EntityManager em) {
        this.repository = repository;
        this.em = em;
    }

    void save(Seat seat) { repository.save(seat); }

    void saveAndFlush(Seat seat) { repository.saveAndFlush(seat); }

    void saveAll(List<Seat> all) { repository.saveAll(all); }

    void findById(SeatId id) { repository.findById(id); }

    void getReferenceById(SeatId id) { repository.getReferenceById(id); }

    void existsById(SeatId id) { repository.existsById(id); }

    void findAll() { repository.findAll(); }

    void findAllSorted() { repository.findAll(Sort.by("name")); }

    Page<Seat> findPage() { return repository.findAll(PageRequest.of(0, 1)); }

    void findAllById(List<SeatId> ids) { repository.findAllById(ids); }

    void count() { repository.count(); }

    void delete(Seat seat) { repository.delete(seat); }

    void deleteById(SeatId id) { repository.deleteById(id); }

    void deleteAll() { repository.deleteAll(); }

    void deleteThese(List<Seat> all) { repository.deleteAll(all); }

    void deleteAllById(List<SeatId> ids) { repository.deleteAllById(ids); }

    void deleteAllInBatch() { repository.deleteAllInBatch(); }

    void deleteTheseInBatch(List<Seat> all) { repository.deleteAllInBatch(all); }

    void deleteAllByIdInBatch(List<SeatId> ids) { repository.deleteAllByIdInBatch(ids); }

    void find(SeatId id) { em.find(Seat.class, id); }

    void getReference(SeatId id) { em.getReference(Seat.class, id); }

    void persist(Seat seat) { em.persist(seat); }

    void merge(Seat seat) { em.merge(seat); }

    void remove(Seat seat) { em.remove(seat); }

    void findAndSave(SeatId id) {
        Seat seat = repository.findById(id).orElseThrow();
        seat.name = "other";
        repository.save(seat);
    }

    void findAndDelete(SeatId id) {
        Seat seat = repository.findById(id).orElseThrow();
        repository.delete(seat);
    }

    void deleteByName(String name) { repository.deleteByName(name); }

    void removeByName(String name) { repository.removeByName(name); }

    void dropByName(String name) { repository.dropByName(name); }

    void findTwice(SeatId id) {
        repository.findById(id);
        repository.findById(id);
    }

    void saveTwice(Seat seat) {
        repository.save(seat);
        repository.save(seat);
    }
}

package shop;

import java.util.List;
import java.util.Optional;
import org.springframework.data.repository.CrudRepository;

public interface CustomerRepository extends CrudRepository<Customer, Long> {
    List<Customer> findByNameContaining(String name);

    List<Customer> findByNameContainingIgnoreCase(String name);

    List<Customer> findByNameIgnoreCase(String name);

    List<Customer> findByNameIgnoreCaseAndEmailIgnoreCase(String name, String email);

    List<Customer> findByNameLike(String name);

    List<Customer> findByNameNotLike(String name);

    List<Customer> findByNameStartingWithOrEmailEndingWith(String name, String email);

    List<Customer> findByNameNotContaining(String name);

    List<Customer> findByActiveTrue();

    List<Customer> findByActiveIsFalseAndNameIs(String name);

    List<Customer> findByActive(boolean active);

    List<Customer> findByHomeCityAndWorkZipCode(String city, String zipCode);

    List<Customer> findByNameEqualsOrderByNameDesc(String name);

    Optional<Customer> findByEmail(String email);

    void deleteAllByNameIsNull();
}

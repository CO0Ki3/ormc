package shop.loads;

import jakarta.persistence.*;
import org.hibernate.annotations.Proxy;

@Entity
@Proxy(lazy = false)
public class Flyer {
    @Id Long id;
    String text;
}

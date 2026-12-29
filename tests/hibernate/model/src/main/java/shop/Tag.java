package shop;

import jakarta.persistence.*;
import java.util.*;

@Entity
public class Tag extends BaseEntity {
    String label;
    @ManyToMany(mappedBy = "tags")
    List<Order> orders = new ArrayList<>();
}

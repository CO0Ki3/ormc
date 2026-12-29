package shop;

import jakarta.persistence.*;
import java.time.LocalDateTime;
import org.hibernate.annotations.SQLRestriction;

@Entity
@SQLRestriction("deleted_at is null and hidden = false")
public class Review extends BaseEntity {
    @ManyToOne(fetch = FetchType.LAZY)
    Order order;
    @ManyToOne(fetch = FetchType.LAZY)
    Review answerTo;
    int stars;
    boolean hidden;
    LocalDateTime deletedAt;
}

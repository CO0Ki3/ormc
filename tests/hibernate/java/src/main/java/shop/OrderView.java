package shop;

import java.time.LocalDateTime;

/** Only these properties are read. */
public interface OrderView {
    Long getId();

    LocalDateTime getPlacedAt();
}

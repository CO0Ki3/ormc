package shop;

import jakarta.persistence.*;

@Entity
@Table(name = AuditLog.TABLE, schema = "audit", catalog = "archive")
public class AuditLog extends BaseEntity {
    static final String TABLE = "audit_log";
    private static final String TEXT = "log_" + "text";

    @Column(name = TEXT)
    String text;
    @ManyToOne(fetch = FetchType.LAZY)
    @JoinColumn(name = Names.ORDER_KEY)
    Order order;
}

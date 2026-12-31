package depot.enums;

import org.jooq.Catalog;
import org.jooq.EnumType;
import org.jooq.Schema;
import depot.Depot;

public enum ParcelStatus implements EnumType {
    packed("packed"),

    sent("sent");

    private final String literal;

    private ParcelStatus(String literal) {
        this.literal = literal;
    }

    @Override
    public Catalog getCatalog() {
        return getSchema().getCatalog();
    }

    @Override
    public Schema getSchema() {
        return Depot.DEPOT;
    }

    @Override
    public String getName() {
        return "parcel_status";
    }

    @Override
    public String getLiteral() {
        return literal;
    }
}

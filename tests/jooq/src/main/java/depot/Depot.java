package depot;

import java.util.Arrays;
import java.util.List;
import org.jooq.Catalog;
import org.jooq.Table;
import org.jooq.impl.SchemaImpl;
import depot.tables.Boxes;
import depot.tables.Parcels;

public class Depot extends SchemaImpl {
    public static final Depot DEPOT = new Depot();

    public final Boxes BOXES = Boxes.BOXES;

    public final Parcels PARCELS = Parcels.PARCELS;

    private Depot() {
        super("depot", null);
    }

    @Override
    public Catalog getCatalog() {
        return null;
    }

    @Override
    public final List<Table<?>> getTables() {
        return Arrays.asList(Boxes.BOXES, Parcels.PARCELS);
    }
}

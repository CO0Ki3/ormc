package depot;

import org.jooq.ForeignKey;
import org.jooq.TableField;
import org.jooq.UniqueKey;
import org.jooq.impl.DSL;
import org.jooq.impl.Internal;
import depot.tables.Boxes;
import depot.tables.Parcels;
import depot.tables.records.BoxesRecord;
import depot.tables.records.ParcelsRecord;

public class Keys {
    public static final UniqueKey<BoxesRecord> BOXES_PKEY = Internal.createUniqueKey(Boxes.BOXES, DSL.name("boxes_pkey"), new TableField[] { Boxes.BOXES.SHELF, Boxes.BOXES.PLACE }, true);
    public static final UniqueKey<ParcelsRecord> PARCELS_PKEY = Internal.createUniqueKey(Parcels.PARCELS, DSL.name("parcels_pkey"), new TableField[] { Parcels.PARCELS.ID }, true);
    public static final UniqueKey<ParcelsRecord> PARCELS_LABEL_KEY = Internal.createUniqueKey(Parcels.PARCELS, DSL.name("parcels_label_key"), new TableField[] { Parcels.PARCELS.LABEL }, true);
    public static final ForeignKey<ParcelsRecord, BoxesRecord> PARCELS__PARCELS_BOX_FKEY = Internal.createForeignKey(Parcels.PARCELS, DSL.name("parcels_box_fkey"), new TableField[] { Parcels.PARCELS.SHELF, Parcels.PARCELS.PLACE }, Keys.BOXES_PKEY, new TableField[] { Boxes.BOXES.SHELF, Boxes.BOXES.PLACE }, true);
}

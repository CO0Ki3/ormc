package depot.tables;

import org.jooq.Condition;
import org.jooq.Field;
import org.jooq.ForeignKey;
import org.jooq.InverseForeignKey;
import org.jooq.Name;
import org.jooq.Path;
import org.jooq.Record;
import org.jooq.Schema;
import org.jooq.Table;
import org.jooq.TableField;
import org.jooq.TableOptions;
import org.jooq.UniqueKey;
import org.jooq.impl.DSL;
import org.jooq.impl.SQLDataType;
import org.jooq.impl.TableImpl;
import depot.Depot;
import depot.Keys;
import depot.tables.records.BoxesRecord;

public class Boxes extends TableImpl<BoxesRecord> {
    public static final Boxes BOXES = new Boxes();

    @Override
    public Class<BoxesRecord> getRecordType() {
        return BoxesRecord.class;
    }

    public final TableField<BoxesRecord, Integer> SHELF = createField(DSL.name("shelf"), SQLDataType.INTEGER.nullable(false), this, "");

    public final TableField<BoxesRecord, Integer> PLACE = createField(DSL.name("place"), SQLDataType.INTEGER.nullable(false), this, "");

    public final TableField<BoxesRecord, Boolean> FULL = createField(DSL.name("full"), SQLDataType.BOOLEAN.nullable(false).defaultValue(DSL.field(DSL.raw("false"), SQLDataType.BOOLEAN)), this, "");

    private Boxes(Name alias, Table<BoxesRecord> aliased) {
        this(alias, aliased, (Field<?>[]) null, null);
    }

    private Boxes(Name alias, Table<BoxesRecord> aliased, Field<?>[] parameters, Condition where) {
        super(alias, null, aliased, parameters, DSL.comment(""), TableOptions.table(), where);
    }

    public Boxes(String alias) {
        this(DSL.name(alias), BOXES);
    }

    public Boxes() {
        this(DSL.name("boxes"), null);
    }

    public <O extends Record> Boxes(Table<O> path, ForeignKey<O, BoxesRecord> childPath, InverseForeignKey<O, BoxesRecord> parentPath) {
        super(path, childPath, parentPath, BOXES);
    }

    public static class BoxesPath extends Boxes implements Path<BoxesRecord> {
        public <O extends Record> BoxesPath(Table<O> path, ForeignKey<O, BoxesRecord> childPath, InverseForeignKey<O, BoxesRecord> parentPath) {
            super(path, childPath, parentPath);
        }

        private BoxesPath(Name alias, Table<BoxesRecord> aliased) {
            super(alias, aliased);
        }

        @Override
        public BoxesPath as(String alias) {
            return new BoxesPath(DSL.name(alias), this);
        }
    }

    @Override
    public Schema getSchema() {
        return aliased() ? null : Depot.DEPOT;
    }

    @Override
    public UniqueKey<BoxesRecord> getPrimaryKey() {
        return Keys.BOXES_PKEY;
    }

    @Override
    public Boxes as(String alias) {
        return new Boxes(DSL.name(alias), this);
    }
}

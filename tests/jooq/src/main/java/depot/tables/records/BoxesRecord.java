package depot.tables.records;

import org.jooq.impl.UpdatableRecordImpl;
import depot.tables.Boxes;

public class BoxesRecord extends UpdatableRecordImpl<BoxesRecord> {
    public void setShelf(Integer value) {
        set(0, value);
    }

    public Integer getShelf() {
        return (Integer) get(0);
    }

    public void setPlace(Integer value) {
        set(1, value);
    }

    public Integer getPlace() {
        return (Integer) get(1);
    }

    public void setFull(Boolean value) {
        set(2, value);
    }

    public Boolean getFull() {
        return (Boolean) get(2);
    }

    public BoxesRecord() {
        super(Boxes.BOXES);
    }

    public BoxesRecord(Integer shelf, Integer place, Boolean full) {
        super(Boxes.BOXES);

        setShelf(shelf);
        setPlace(place);
        setFull(full);
        resetChangedOnNotNull();
    }
}

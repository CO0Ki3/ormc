package depot.tables.records;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.OffsetDateTime;
import java.util.UUID;
import org.jooq.JSON;
import org.jooq.JSONB;
import org.jooq.impl.UpdatableRecordImpl;
import depot.enums.ParcelStatus;
import depot.tables.Parcels;

public class ParcelsRecord extends UpdatableRecordImpl<ParcelsRecord> {
    public void setId(UUID value) {
        set(0, value);
    }

    public UUID getId() {
        return (UUID) get(0);
    }

    public void setShelf(Integer value) {
        set(1, value);
    }

    public Integer getShelf() {
        return (Integer) get(1);
    }

    public void setPlace(Integer value) {
        set(2, value);
    }

    public Integer getPlace() {
        return (Integer) get(2);
    }

    public void setLabel(String value) {
        set(3, value);
    }

    public String getLabel() {
        return (String) get(3);
    }

    public void setNote(String value) {
        set(4, value);
    }

    public String getNote() {
        return (String) get(4);
    }

    public void setWeight(Double value) {
        set(5, value);
    }

    public Double getWeight() {
        return (Double) get(5);
    }

    public void setHeight(Float value) {
        set(6, value);
    }

    public Float getHeight() {
        return (Float) get(6);
    }

    public void setPrice(BigDecimal value) {
        set(7, value);
    }

    public BigDecimal getPrice() {
        return (BigDecimal) get(7);
    }

    public void setSentOn(LocalDate value) {
        set(8, value);
    }

    public LocalDate getSentOn() {
        return (LocalDate) get(8);
    }

    public void setSentFrom(LocalTime value) {
        set(9, value);
    }

    public LocalTime getSentFrom() {
        return (LocalTime) get(9);
    }

    public void setSentAt(LocalDateTime value) {
        set(10, value);
    }

    public LocalDateTime getSentAt() {
        return (LocalDateTime) get(10);
    }

    public void setCreatedAt(OffsetDateTime value) {
        set(11, value);
    }

    public OffsetDateTime getCreatedAt() {
        return (OffsetDateTime) get(11);
    }

    public void setContent(JSONB value) {
        set(12, value);
    }

    public JSONB getContent() {
        return (JSONB) get(12);
    }

    public void setExtra(JSON value) {
        set(13, value);
    }

    public JSON getExtra() {
        return (JSON) get(13);
    }

    public void setStatus(ParcelStatus value) {
        set(14, value);
    }

    public ParcelStatus getStatus() {
        return (ParcelStatus) get(14);
    }

    public void setFragile(Boolean value) {
        set(15, value);
    }

    public Boolean getFragile() {
        return (Boolean) get(15);
    }

    public void setPicture(byte[] value) {
        set(16, value);
    }

    public byte[] getPicture() {
        return (byte[]) get(16);
    }

    public ParcelsRecord() {
        super(Parcels.PARCELS);
    }

    public ParcelsRecord(UUID id, Integer shelf, Integer place, String label, String note, Double weight, Float height, BigDecimal price, LocalDate sentOn, LocalTime sentFrom, LocalDateTime sentAt, OffsetDateTime createdAt, JSONB content, JSON extra, ParcelStatus status, Boolean fragile, byte[] picture) {
        super(Parcels.PARCELS);

        setId(id);
        setShelf(shelf);
        setPlace(place);
        setLabel(label);
        setNote(note);
        setWeight(weight);
        setHeight(height);
        setPrice(price);
        setSentOn(sentOn);
        setSentFrom(sentFrom);
        setSentAt(sentAt);
        setCreatedAt(createdAt);
        setContent(content);
        setExtra(extra);
        setStatus(status);
        setFragile(fragile);
        setPicture(picture);
        resetChangedOnNotNull();
    }
}

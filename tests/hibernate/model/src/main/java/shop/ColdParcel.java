package shop;

import jakarta.persistence.*;

@Entity
public class ColdParcel extends Parcel {
    int temperature;
}

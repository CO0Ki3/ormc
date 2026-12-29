package shop;

import jakarta.persistence.Embeddable;

@Embeddable
public class Address {
    String zipCode;
    String city;
}

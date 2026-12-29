package shop;

import jakarta.persistence.*;

@Entity
public class BankPayment extends Payment {
    String iban;
    @ManyToOne(fetch = FetchType.LAZY)
    Customer payer;
}

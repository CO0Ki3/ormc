package shop.flushes;

import jakarta.persistence.EntityManager;
import jakarta.persistence.PersistenceContext;
import java.util.*;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Propagation;
import org.springframework.transaction.annotation.Transactional;

/** What is sent in a transaction that only reads. */
@Service
@Transactional(readOnly = true)
public class Reads {
    private final Carts carts;
    private final Bills bills;
    private final Products products;
    private final Steps steps;
    @PersistenceContext private EntityManager manager;

    Reads(Carts carts, Bills bills, Products products, Steps steps) {
        this.carts = carts;
        this.bills = bills;
        this.products = products;
        this.steps = steps;
    }

    public void change(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.findByStatus("open");
    }

    public void changeAndSave(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.save(cart);
    }

    public void changeAndFlush(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.flush();
    }

    public void changeAndSaveAndFlush(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.saveAndFlush(cart);
    }

    public void saveNew() {
        carts.save(new Cart("a"));
    }

    public void saveNewWithItem() {
        Cart cart = new Cart("a");
        cart.add(1);
        carts.save(cart);
    }

    public void saveNewWithNumber() {
        bills.save(new Bill("a"));
    }

    public void saveNewAndFlush() {
        bills.saveAndFlush(new Bill("a"));
    }

    public void changeNewAndFlush() {
        Bill bill = bills.save(new Bill("a"));
        bill.setNote("b");
        bills.flush();
    }

    public void saveNewAndQuery() {
        bills.save(new Bill("a"));
        bills.findByNote("a");
    }

    public void saveGiven(Cart cart) {
        carts.save(cart);
    }

    public void saveGivenAndFlush(Cart cart) {
        carts.saveAndFlush(cart);
    }

    public void delete(Long id) {
        bills.deleteById(id);
    }

    public void deleteAndFlush(Long id) {
        bills.deleteById(id);
        bills.flush();
    }

    public void deleteAllInBatch() {
        parcelsOf();
        bills.deleteAllInBatch();
    }

    private void parcelsOf() {}

    public void updateAll() {
        carts.setAll("x");
    }

    public void deleteByStatus() {
        carts.deleteByStatus("closed");
    }

    public void addItem(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.add(1);
    }

    public void addItemAndFlush(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.add(1);
        carts.flush();
    }

    public void addItemAndSave(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.add(1);
        carts.save(cart);
    }

    public void callsWriter(Long id) {
        steps.rename(id);
    }

    public void callsSave() {
        steps.save();
    }

    public void callsWriterApart(Long id) {
        steps.renameApart(id);
    }

    public void callsSaveApart() {
        steps.saveApart();
    }

    @Transactional
    public void writes(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
    }

    public void callsItself(Long id) {
        writes(id);
    }

    @Transactional(readOnly = true, propagation = Propagation.SUPPORTS)
    public void saveIfAny() {
        bills.save(new Bill("a"));
        products.findByName("x");
    }

    @Transactional(readOnly = true, propagation = Propagation.SUPPORTS)
    public void changeIfAny(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        bills.save(new Bill("a"));
    }
}

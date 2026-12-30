package shop.flushes;

import jakarta.persistence.EntityManager;
import jakarta.persistence.PersistenceContext;
import java.io.IOException;
import java.util.*;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Propagation;
import org.springframework.transaction.annotation.Transactional;
import org.springframework.transaction.interceptor.TransactionAspectSupport;
import org.springframework.transaction.support.TransactionTemplate;

/** What the methods of another service do with the transaction that is there. */
@Service
class Steps {
    private final Carts carts;
    private final Bills bills;

    Steps(Carts carts, Bills bills) {
        this.carts = carts;
        this.bills = bills;
    }

    @Transactional
    public void rename(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional
    public void renameOf(Cart cart) {
        cart.setOwner("inner");
    }

    public void renameWithout(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void renameApart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void renameApartOf(Cart cart) {
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void saveApartOf(Cart cart) {
        carts.save(cart);
    }

    @Transactional(propagation = Propagation.NOT_SUPPORTED)
    public void renameOutside(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.SUPPORTS)
    public void renameIfAny(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.MANDATORY)
    public void renameInside(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.NEVER)
    public void renameNever(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(propagation = Propagation.NESTED)
    public void renameNested(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(readOnly = true)
    public void renameReading(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional(readOnly = true)
    public Bill saveReading() {
        return bills.save(new Bill("inner"));
    }

    @Transactional(readOnly = true, propagation = Propagation.REQUIRES_NEW)
    public void renameReadingApart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }

    @Transactional
    public Bill save() {
        return bills.save(new Bill("inner"));
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public Bill saveApart() {
        return bills.save(new Bill("inner"));
    }

    @Transactional
    public void fail() {
        throw new IllegalStateException("inner");
    }

    public void failWithout() {
        throw new IllegalStateException("inner");
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void failApart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
        throw new IllegalStateException("inner");
    }

    @Transactional
    public Cart load(Long id) {
        return carts.findById(id).orElseThrow();
    }

    @Transactional
    void renamePackage(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("inner");
    }
}

/** Where a transaction starts and ends. */
@Service
public class Bounds {
    private final Carts carts;
    private final Bills bills;
    private final Products products;
    private final Steps steps;
    private final TransactionTemplate template;
    @PersistenceContext private EntityManager manager;

    Bounds(Carts carts, Bills bills, Products products, Steps steps, TransactionTemplate template) {
        this.carts = carts;
        this.bills = bills;
        this.products = products;
        this.steps = steps;
        this.template = template;
    }

    // ---- without one

    public void changeOutside(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
    }

    public void changeOutsideAndSaveOther(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        bills.save(new Bill("b"));
    }

    public void changeOutsideAndSave(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.save(cart);
        cart.setStatus("b");
    }

    public void changeWhatAnotherLoads(Long id) {
        Cart cart = steps.load(id);
        cart.setOwner("a");
    }

    public void callsOne(Long id) {
        steps.rename(id);
        products.findByName("x");
    }

    public void callsWithout(Long id) {
        steps.renameWithout(id);
    }

    public void callsPackage(Long id) {
        steps.renamePackage(id);
    }

    public void callsIfAny(Long id) {
        steps.renameIfAny(id);
    }

    public void callsItself(Long id) {
        renameHere(id);
        products.findByName("x");
    }

    @Transactional
    public void renameHere(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("here");
    }

    @Transactional(propagation = Propagation.REQUIRES_NEW)
    public void renameHereApart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("here");
    }

    public void inTemplate(Long id) {
        template.executeWithoutResult(s -> {
            Cart cart = carts.findById(id).orElseThrow();
            cart.setOwner("a");
        });
        products.findByName("x");
    }

    public Cart inTemplateWithResult(Long id) {
        return template.execute(s -> {
            Cart cart = carts.findById(id).orElseThrow();
            cart.setOwner("a");
            return cart;
        });
    }

    // ---- with one

    @Transactional
    public void joins(Long id) {
        steps.rename(id);
        products.findByName("x");
    }

    @Transactional
    public void joinsWith(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        steps.renameOf(cart);
        products.findByName("x");
    }

    @Transactional
    public void joinsWithout(Long id) {
        steps.renameWithout(id);
        products.findByName("x");
    }

    @Transactional
    public void joinsIfAny(Long id) {
        steps.renameIfAny(id);
        products.findByName("x");
    }

    @Transactional
    public void joinsInside(Long id) {
        steps.renameInside(id);
        products.findByName("x");
    }

    @Transactional
    public void joinsNever(Long id) {
        steps.renameNever(id);
    }

    @Transactional
    public void joinsNested(Long id) {
        steps.renameNested(id);
    }

    @Transactional
    public void apart(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        steps.renameApart(other);
        products.findByName("x");
    }

    @Transactional
    public void apartWith(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        steps.renameApartOf(cart);
        products.findByName("x");
    }

    @Transactional
    public void savedApart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        steps.saveApartOf(cart);
        products.findByName("x");
    }

    @Transactional
    public void apartOfItself(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        renameHereApart(other);
        products.findByName("x");
    }

    @Transactional
    public void outside(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        steps.renameOutside(other);
        products.findByName("x");
    }

    @Transactional
    public void joinsReading(Long id) {
        steps.renameReading(id);
        products.findByName("x");
    }

    @Transactional
    public void joinsSaveReading() {
        steps.saveReading();
        products.findByName("x");
    }

    @Transactional
    public void readingApart(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        steps.renameReadingApart(other);
    }

    @Transactional
    public void inTemplateInside(Long id) {
        template.executeWithoutResult(s -> {
            Cart cart = carts.findById(id).orElseThrow();
            cart.setOwner("a");
        });
        products.findByName("x");
    }

    @Transactional
    public void savesApart(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        steps.saveApart();
        cart.setStatus("b");
    }

    // ---- errors

    @Transactional
    public void failsAfterApart(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("outer");
        steps.renameApart(other);
        throw new IllegalStateException();
    }

    @Transactional
    public void fails(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        throw new IllegalStateException();
    }

    @Transactional
    public void failsChecked(Long id) throws IOException {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        throw new IOException();
    }

    @Transactional(rollbackFor = Exception.class)
    public void failsCheckedAndGoesBack(Long id) throws IOException {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        throw new IOException();
    }

    @Transactional(noRollbackFor = IllegalStateException.class)
    public void failsAndStays(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        throw new IllegalStateException();
    }

    @Transactional
    public void failsAfterFlush(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        carts.flush();
        cart.setStatus("b");
        throw new IllegalStateException();
    }

    @Transactional
    public void catchesInner(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        try {
            steps.fail();
        } catch (IllegalStateException e) {
            cart.setStatus("failed");
        }
    }

    @Transactional
    public void catchesInnerWithout(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        try {
            steps.failWithout();
        } catch (IllegalStateException e) {
            cart.setStatus("failed");
        }
    }

    @Transactional
    public void catchesApart(Long id, Long other) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        try {
            steps.failApart(other);
        } catch (IllegalStateException e) {
            cart.setStatus("failed");
        }
    }

    @Transactional
    public void catchesRepository(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        try {
            carts.deleteById(null);
        } catch (RuntimeException e) {
            cart.setStatus("failed");
        }
    }

    @Transactional
    public void catchesOwn(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        try {
            Long.parseLong("x");
        } catch (NumberFormatException e) {
            cart.setStatus("failed");
        }
    }

    @Transactional
    public void marksItself(Long id) {
        Cart cart = carts.findById(id).orElseThrow();
        cart.setOwner("a");
        TransactionAspectSupport.currentTransactionStatus().setRollbackOnly();
    }

    public void changeInDefaultOutside(Long id) {
        bills.changeNote(id, "x");
    }

    public void createThroughDefaultOutside() {
        Bill bill = bills.getOrCreate("x");
        bill.setNote("y");
    }
}

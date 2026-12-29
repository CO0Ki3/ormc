package shop.flows;

import java.util.*;
import java.util.stream.Collectors;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;
import org.springframework.transaction.support.TransactionTemplate;

@Service
public class FlowService {
    private final CustomerRepository customers;
    private final PurchaseRepository purchases;
    private final PurchaseLineRepository lines;
    private final PostRepository posts;
    private final ReplyRepository replies;
    private final PaperRepository papers;
    private final SheetRepository sheets;
    private final CouponRepository coupons;
    private final CourseRepository courses;
    private final SignupRepository signups;
    private final TripRepository trips;
    private final TicketRepository tickets;
    private final TransactionTemplate template;

    FlowService(CustomerRepository customers, PurchaseRepository purchases, PurchaseLineRepository lines, PostRepository posts, ReplyRepository replies, PaperRepository papers, SheetRepository sheets, CouponRepository coupons, CourseRepository courses, SignupRepository signups, TripRepository trips, TicketRepository tickets, TransactionTemplate template) {
        this.customers = customers;
        this.purchases = purchases;
        this.lines = lines;
        this.posts = posts;
        this.replies = replies;
        this.papers = papers;
        this.sheets = sheets;
        this.coupons = coupons;
        this.courses = courses;
        this.signups = signups;
        this.trips = trips;
        this.tickets = tickets;
        this.template = template;
    }

    private Customer load(Long id) {
        return customers.findById(id).orElseThrow(() -> new IllegalArgumentException("none"));
    }

    private static void checkName(Customer c, String name) {
        if (!c.getName().equals(name)) {
            throw new IllegalStateException("not yours");
        }
    }

    @Transactional
    public void f01ChangeTwo(Long id) {
        Customer c = customers.findById(id).orElseThrow();
        c.setName("a");
        c.setEmail("b");
        customers.save(c);
    }

    public void f02ChangeTwoNoTx(Long id) {
        Customer c = customers.findById(id).orElseThrow();
        c.setName("a");
        c.setEmail("b");
        customers.save(c);
    }

    @Transactional
    public void f03SaveInLoop(List<String> names) {
        for (String name : names) { Customer c = new Customer(name); customers.save(c); }
    }

    @Transactional
    public void f04ReplyTo(Long id) {
        Post post = posts.findById(id).orElseThrow();
        replies.save(new Reply(post, "x"));
    }

    @Transactional
    public void f05NewAndOldLines(Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        p.getLines().get(0).setCount(9);
        p.addLine("n1", 1);
        p.addLine("n2", 1);
        purchases.save(p);
    }

    @Transactional
    public void f06RemoveFirstLine(Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        p.getLines().remove(0);
        purchases.save(p);
    }

    @Transactional
    public void f07RemoveLineById(Long id, Long lineId) {
        Purchase p = purchases.findById(id).orElseThrow();
        p.getLines().removeIf(l -> l.getId().equals(lineId));
    }

    @Transactional
    public void f08DeletePost(Long id) {
        Post post = posts.findById(id).orElseThrow(() -> new IllegalArgumentException("no"));
        posts.delete(post);
    }

    @Transactional
    public void f09SaveTwice(String name) {
        Customer c = customers.save(new Customer(name));
        c.setEmail("e");
        customers.save(c);
    }

    @Transactional
    public void f10SaveThenQuery(Long id) {
        Customer c = customers.findById(id).orElseThrow();
        c.setName("a");
        customers.save(c);
        customers.findByEmail("a");
    }

    @Transactional
    public void f11ExistsThenSave(UUID id) {
        if (!sheets.existsById(id)) { sheets.save(new Sheet(id, "t")); }
    }

    @Transactional
    public void f12ChangeWithHelper(Long id) {
        Customer c = load(id);
        c.setName("a");
        customers.save(c);
    }

    @Transactional
    public void f13SaveMapped(List<String> names) {
        List<Customer> all = names.stream().map(Customer::new).toList();
        customers.saveAll(all);
    }

    @Transactional
    public void f14SaveMappedLambda(List<String> names, Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        lines.saveAll(names.stream().map(n -> new PurchaseLine(p, n, 1)).collect(Collectors.toList()));
    }

    @Transactional
    public void f15NewPaper(String title) {
        papers.save(new Paper(title));
    }

    public void f16NewSheet(String title) {
        sheets.save(new Sheet(UUID.randomUUID(), title));
    }

    @Transactional
    public void f17NewCoupon(String code) {
        coupons.save(new Coupon(code, 5));
    }

    public void f18ChangeCoupon(String code) {
        Coupon c = coupons.findById(code).orElseThrow();
        c.setAmount(7);
        coupons.save(c);
    }

    public void f19DeleteNoTx(Long id) {
        Customer c = customers.findById(id).orElseThrow();
        customers.delete(c);
    }

    public void f20DeleteByIdNoTx(Long id) {
        purchases.deleteById(id);
    }

    @Transactional
    public void f21DeleteAllBatch() {
        purchases.deleteAllInBatch();
    }

    @Transactional
    public void f22AddAfterSave(Long id) {
        Customer c = customers.findById(id).orElseThrow();
        Purchase p = new Purchase(c);
        purchases.save(p);
        p.addLine("x", 1);
        p.addLine("y", 2);
        p.setTotal(3);
    }

    @Transactional
    public void f23DeleteLineOfLoaded(Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        PurchaseLine line = p.getLines().get(0);
        lines.delete(line);
    }

    @Transactional
    public void f24DeleteLineAlone(Long lineId) {
        PurchaseLine line = lines.findById(lineId).orElseThrow();
        lines.delete(line);
    }

    @Transactional
    public void f25ReplaceLines(Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        p.getLines().clear();
        p.addLine("n", 1);
        purchases.save(p);
    }

    @Transactional
    public void f26DeleteThenSaveLines(Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        lines.deleteByPurchaseId(id);
        lines.save(new PurchaseLine(p, "z", 1));
    }

    @Transactional
    public void f27Upsert(String email) {
        customers.findByEmail(email).ifPresentOrElse(c -> { c.setName("a"); customers.save(c); }, () -> customers.save(new Customer("a")));
    }

    @Transactional
    public void f28ReplyByReference(Long id) {
        replies.save(new Reply(posts.getReferenceById(id), "x"));
    }

    @Transactional
    public void f29FromRequest(Long id, String name) {
        customers.save(new Customer(id, name));
    }

    @Transactional
    public void f30View(Long id) {
        posts.findById(id).ifPresent(post -> { post.setViews(post.getViews() + 1); posts.save(post); });
    }

    @Transactional
    public void f31Signup(Long courseId, Long customerId) {
        Course a = courses.findById(courseId).orElseThrow();
        Customer b = customers.findById(customerId).orElseThrow();
        signups.save(new Signup(a, b));
    }

    @Transactional
    public void f32SignupWithId(Long courseId, Long customerId) {
        Course a = courses.findById(courseId).orElseThrow();
        Customer b = customers.findById(customerId).orElseThrow();
        signups.save(new Signup(new SignupId(courseId, customerId), a, b));
    }

    @Transactional
    public void f33GuardedDelete(Long id, String name) {
        Customer c = customers.findById(id).orElseThrow();
        checkName(c, name);
        customers.delete(c);
    }

    @Transactional
    public void f34SetPlaces(Long id, Set<String> places) {
        Trip t = trips.findById(id).orElseThrow();
        t.setPlaces(places);
        trips.save(t);
    }

    @Transactional
    public void f35NewPurchaseWithLines(Long id, List<String> products) {
        Purchase p = new Purchase(customers.findById(id).orElseThrow());
        for (String s : products) p.addLine(s, 1);
        purchases.save(p);
    }

    @Transactional
    public void f36SaveEach(List<Customer> all) {
        all.forEach(customers::save);
    }

    @Transactional
    public void f37DirtyOnly(Long id) {
        Customer c = customers.findById(id).orElseThrow();
        c.setName("a");
    }

    @Transactional
    public void f38DeletePostWithReplies(Long id) {
        Post post = posts.findById(id).orElseThrow();
        replies.deleteAll(post.getReplies());
        posts.delete(post);
    }

    public void f39ChangeNoTxLines(Long id) {
        Purchase p = purchases.findById(id).orElseThrow();
        p.setMemo("m");
        purchases.save(p);
    }

    @Transactional
    public void f40MapSave(Long id) {
        customers.findById(id).map(c -> { c.setName("z"); return customers.save(c); }).orElseThrow();
    }

    public void f41InTemplate(Long id) {
        template.executeWithoutResult(s -> { Customer c = customers.findById(id).orElseThrow(); c.setName("q"); customers.save(c); });
    }

    @Transactional
    public void f42DeleteAllOneByOne() {
        purchases.deleteAll();
    }

    @Transactional
    public void f43NewCouponIfNone(String code) {
        Coupon c = coupons.findById(code).orElseGet(() -> new Coupon(code, 1));
        c.setAmount(2);
        coupons.save(c);
    }

    @Transactional
    public void f44CountBySave(String name) {
        if (customers.existsByName(name)) throw new IllegalStateException();
        customers.saveAndFlush(new Customer(name));
    }

    @Transactional
    public void f45ReadPlace(Long id) {
        Ticket ticket = tickets.findById(id).orElseThrow();
        ticket.getPlace();
    }

    @Transactional
    public void f46FillPlace(Long id) {
        Ticket ticket = tickets.findById(id).orElseThrow();
        ticket.getPlace().setRow("a");
    }

    @Transactional
    public void f47EmptyPlace(Long id) {
        Ticket ticket = tickets.findById(id).orElseThrow();
        ticket.setPlace(new Place());
    }

    @Transactional(readOnly = true)
    public void f48ChangeReadOnly(Long id) {
        Customer c = load(id);
        c.setName("new");
    }

    @Transactional
    public void f49ChangeFoundByEmail(String email) {
        Customer c = customers.findByEmail(email).orElseThrow();
        c.setName("new");
    }
}

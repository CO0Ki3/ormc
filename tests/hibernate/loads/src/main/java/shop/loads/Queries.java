package shop.loads;

import static shop.loads.QBuyer.buyer;
import static shop.loads.QCatalog.catalog;
import static shop.loads.QPage.page;
import static shop.loads.QPurchase.purchase;
import static shop.loads.QRefund.refund;

import com.querydsl.core.Tuple;
import com.querydsl.jpa.impl.JPAQuery;
import com.querydsl.jpa.impl.JPAQueryFactory;
import jakarta.persistence.EntityManager;
import jakarta.persistence.criteria.CriteriaBuilder;
import jakarta.persistence.criteria.CriteriaQuery;
import jakarta.persistence.criteria.Root;
import java.util.List;

/** Queries for one row and for several, by an id that is not exceeded. */
public class Queries {
    private final EntityManager em;
    private final JPAQueryFactory queries;

    public Queries(EntityManager em) {
        this.em = em;
        this.queries = new JPAQueryFactory(em);
    }

    private <T> List<T> find(String text, Class<T> type, long most) {
        return em.createQuery(text, type).setParameter("most", most).getResultList();
    }

    public List<Purchase> purchases(long most) {
        return find("select p from Purchase p where p.id <= :most", Purchase.class, most);
    }

    public List<Buyer> buyers(long most) {
        return find("select b from Buyer b where b.id <= :most", Buyer.class, most);
    }

    public List<Purchase> joined(long most) {
        return find("select p from Purchase p join p.buyer b where b.name is null and p.id <= :most", Purchase.class, most);
    }

    public List<Purchase> fetched(long most) {
        return find("select p from Purchase p join fetch p.buyer where p.id <= :most", Purchase.class, most);
    }

    public List<Purchase> fetchedTwice(long most) {
        return find("select p from Purchase p join fetch p.buyer b join fetch b.city where p.id <= :most", Purchase.class, most);
    }

    public List<Refund> refunds(long most) {
        return find("select r from Refund r where r.id <= :most", Refund.class, most);
    }

    public List<Complaint> complaints(long most) {
        return find("select c from Complaint c where c.id <= :most", Complaint.class, most);
    }

    public List<Escalation> escalations(long most) {
        return find("select e from Escalation e where e.id <= :most", Escalation.class, most);
    }

    public List<Product> products(long most) {
        return find("select p from Product p where p.id <= :most", Product.class, most);
    }

    public List<Basket> baskets(long most) {
        return find("select b from Basket b where b.id <= :most", Basket.class, most);
    }

    public List<Basket> basketsFetched(long most) {
        return find("select b from Basket b join fetch b.items where b.id <= :most", Basket.class, most);
    }

    public List<BasketItem> basketItems(long most) {
        return find("select b from BasketItem b where b.id <= :most", BasketItem.class, most);
    }

    public List<BasketItem> basketItemsFetched(long most) {
        return find("select i from BasketItem i join fetch i.basket where i.id <= :most", BasketItem.class, most);
    }

    public List<Stock> stocks(long most) {
        return find("select s from Stock s where s.id <= :most", Stock.class, most);
    }

    public List<Catalog> catalogs(long most) {
        return find("select c from Catalog c where c.id <= :most", Catalog.class, most);
    }

    public List<CatalogOrder> catalogOrders(long most) {
        return find("select c from CatalogOrder c where c.id <= :most", CatalogOrder.class, most);
    }

    public List<Catalog> catalogsFetched(long most) {
        return find("select c from Catalog c join fetch c.sections where c.id <= :most", Catalog.class, most);
    }

    public List<PenCase> penCases(long most) {
        return find("select p from PenCase p where p.id <= :most", PenCase.class, most);
    }

    public List<Pen> pens(long most) {
        return find("select p from Pen p where p.id <= :most", Pen.class, most);
    }

    public List<Topic> topics(long most) {
        return find("select t from Topic t where t.id <= :most", Topic.class, most);
    }

    public List<Article> articles(long most) {
        return find("select a from Article a where a.id <= :most", Article.class, most);
    }

    public List<Member> members(long most) {
        return find("select m from Member m where m.id <= :most", Member.class, most);
    }

    public List<Card> cards(long most) {
        return find("select c from Card c where c.id <= :most", Card.class, most);
    }

    public List<Card> cardsFetched(long most) {
        return find("select c from Card c join fetch c.member where c.id <= :most", Card.class, most);
    }

    public List<Locker> lockers(long most) {
        return find("select l from Locker l where l.id <= :most", Locker.class, most);
    }

    public List<Visit> visits(long most) {
        return find("select v from Visit v where v.id <= :most", Visit.class, most);
    }

    public List<Receipt> receipts(long most) {
        return find("select r from Receipt r where r.id <= :most", Receipt.class, most);
    }

    public List<ReceiptCopy> receiptCopies(long most) {
        return find("select r from ReceiptCopy r where r.id <= :most", ReceiptCopy.class, most);
    }

    public List<Clerk> clerks(long most) {
        return find("select c from Clerk c where c.id <= :most", Clerk.class, most);
    }

    public List<Desk> desks(long most) {
        return find("select d from Desk d where d.id <= :most", Desk.class, most);
    }

    public List<Badge> badges(long most) {
        return find("select b from Badge b where b.id <= :most", Badge.class, most);
    }

    public List<BadgeScan> badgeScans(long most) {
        return find("select b from BadgeScan b where b.id <= :most", BadgeScan.class, most);
    }

    public List<Category> categories(long most) {
        return find("select c from Category c where c.id <= :most", Category.class, most);
    }

    public List<Folder> folders(long most) {
        return find("select f from Folder f where f.id <= :most", Folder.class, most);
    }

    public List<FolderLink> folderLinks(long most) {
        return find("select f from FolderLink f where f.id <= :most", FolderLink.class, most);
    }

    public List<Depot> depots(long most) {
        return find("select d from Depot d where d.id <= :most", Depot.class, most);
    }

    public List<Transfer> transfers(long most) {
        return find("select t from Transfer t where t.id <= :most", Transfer.class, most);
    }

    public List<Box> boxes(long most) {
        return find("select b from Box b where b.id <= :most", Box.class, most);
    }

    public List<Crate> crates(long most) {
        return find("select c from Crate c where c.id <= :most", Crate.class, most);
    }

    public List<Rack> racks(long most) {
        return find("select r from Rack r where r.id <= :most", Rack.class, most);
    }

    public List<Rack> racksJoined(long most) {
        return find("select r from Rack r join r.coats c where c.name is null and r.id <= :most order by r.name", Rack.class, most);
    }

    public List<Ticket> tickets(long most) {
        return find("select t from Ticket t where t.id <= :most", Ticket.class, most);
    }

    public List<TicketUse> ticketUses(long most) {
        return find("select t from TicketUse t where t.id <= :most", TicketUse.class, most);
    }

    public List<Pay> pays(long most) {
        return find("select p from Pay p where p.id <= :most", Pay.class, most);
    }

    public List<CashPay> cashPays(long most) {
        return find("select c from CashPay c where c.id <= :most", CashPay.class, most);
    }

    public List<Bill> bills(long most) {
        return find("select b from Bill b where b.id <= :most", Bill.class, most);
    }

    public List<CashBill> cashBills(long most) {
        return find("select c from CashBill c where c.id <= :most", CashBill.class, most);
    }

    public List<Delivery> deliveries(long most) {
        return find("select d from Delivery d where d.id <= :most", Delivery.class, most);
    }

    public List<CourierDelivery> courierDeliveries(long most) {
        return find("select c from CourierDelivery c where c.id <= :most", CourierDelivery.class, most);
    }

    public List<Shipment> shipments(long most) {
        return find("select s from Shipment s where s.id <= :most", Shipment.class, most);
    }

    public List<CourierShipment> courierShipments(long most) {
        return find("select c from CourierShipment c where c.id <= :most", CourierShipment.class, most);
    }

    public List<Route> routes(long most) {
        return find("select r from Route r where r.id <= :most", Route.class, most);
    }

    public List<Branch> branches(long most) {
        return find("select b from Branch b where b.id <= :most", Branch.class, most);
    }

    public List<Sign> signs(long most) {
        return find("select s from Sign s where s.id <= :most", Sign.class, most);
    }

    public List<Offer> offers(long most) {
        return find("select o from Offer o where o.id <= :most", Offer.class, most);
    }

    public List<Leaflet> leaflets(long most) {
        return find("select l from Leaflet l where l.id <= :most", Leaflet.class, most);
    }

    public List<Ad> ads(long most) {
        return find("select a from Ad a where a.id <= :most", Ad.class, most);
    }

    public List<AdSpace> adSpaces(long most) {
        return find("select a from AdSpace a where a.id <= :most", AdSpace.class, most);
    }

    public List<Coupon> coupons(long most) {
        return find("select c from Coupon c where c.id <= :most", Coupon.class, most);
    }

    public List<CouponUse> couponUses(long most) {
        return find("select c from CouponUse c where c.id <= :most", CouponUse.class, most);
    }

    public List<Scan> scans(long most) {
        return find("select s from Scan s where s.id <= :most", Scan.class, most);
    }

    public List<ScanCheck> scanChecks(long most) {
        return find("select s from ScanCheck s where s.id <= :most", ScanCheck.class, most);
    }

    public List<Seat> seats(long most) {
        return find("select s from Seat s where s.maker.id <= :most", Seat.class, most);
    }

    public List<Booking> bookings(long most) {
        return find("select b from Booking b where b.id <= :most", Booking.class, most);
    }

    public List<Album> albums(long most) {
        return find("select a from Album a where a.id <= :most", Album.class, most);
    }

    public List<Playlist> playlists(long most) {
        return find("select p from Playlist p where p.id <= :most", Playlist.class, most);
    }

    public List<Fair> fairs(long most) {
        return find("select f from Fair f where f.id <= :most", Fair.class, most);
    }

    public List<Refund> refundsFetched(long most) {
        return find("select r from Refund r join fetch r.purchase left join fetch r.region where r.id <= :most", Refund.class, most);
    }

    public List<Complaint> complaintsFetched(long most) {
        return find("select c from Complaint c left join fetch c.refund r left join fetch r.purchase where c.id <= :most", Complaint.class, most);
    }

    public List<Ad> adsFetched(long most) {
        return find("select a from Ad a join fetch a.offer where a.id <= :most", Ad.class, most);
    }

    public List<Badge> badgesFetched(long most) {
        return find("select b from Badge b join fetch b.region where b.id <= :most", Badge.class, most);
    }

    public List<Ticket> ticketsFetched(long most) {
        return find("select t from Ticket t left join fetch t.label left join fetch t.shelf left join fetch t.by where t.id <= :most", Ticket.class, most);
    }

    public List<Member> membersFetched(long most) {
        return find("select m from Member m left join fetch m.card left join fetch m.locker where m.id <= :most", Member.class, most);
    }

    public List<Visit> visitsFetched(long most) {
        return find("select v from Visit v join fetch v.member m left join fetch m.card where v.id <= :most", Visit.class, most);
    }

    public List<PenCase> penCasesFetched(long most) {
        return find("select c from PenCase c join fetch c.pens where c.id <= :most", PenCase.class, most);
    }

    public List<Catalog> pagesFetched(long most) {
        return find("select c from Catalog c left join fetch c.pages where c.id <= :most order by c.name", Catalog.class, most);
    }

    public List<Catalog> pagesJoined(long most) {
        return find("select distinct c from Catalog c join c.pages p where p.title is null and c.id <= :most", Catalog.class, most);
    }

    public List<Display> displaysFetched(long most) {
        return find("select d from Display d left join fetch d.labels left join fetch d.back where d.id <= :most", Display.class, most);
    }

    public List<Display> displaysOrdered(long most) {
        return find("select d from Display d left join fetch d.labels l where d.id <= :most order by l.text", Display.class, most);
    }

    public List<Display> displaysDistinct(long most) {
        return find("select distinct d from Display d left join fetch d.back where d.id <= :most", Display.class, most);
    }

    public List<Poster> posters(long most) {
        return find("select p from Poster p where p.id <= :most", Poster.class, most);
    }

    public List<PosterOrder> posterOrders(long most) {
        return find("select o from PosterOrder o where o.id <= :most", PosterOrder.class, most);
    }

    public List<Audit> audits(long most) {
        return find("select a from Audit a where a.id <= :most", Audit.class, most);
    }

    public List<Pin> pins(long most) {
        return find("select p from Pin p where p.id <= :most", Pin.class, most);
    }

    public List<PinUse> pinUses(long most) {
        return find("select p from PinUse p where p.id <= :most", PinUse.class, most);
    }

    public List<Lanyard> lanyards(long most) {
        return find("select l from Lanyard l where l.id <= :most", Lanyard.class, most);
    }

    public List<Lanyard> lanyardsFetched(long most) {
        return find("select l from Lanyard l join fetch l.pins where l.id <= :most", Lanyard.class, most);
    }

    public List<Safe> safes(long most) {
        return find("select s from Safe s where s.id <= :most", Safe.class, most);
    }

    public List<SafeUse> safeUses(long most) {
        return find("select s from SafeUse s where s.id <= :most", SafeUse.class, most);
    }

    public List<Invoice> invoices(long most) {
        return find("select i from Invoice i where i.id <= :most", Invoice.class, most);
    }

    public List<Letter> letters(long most) {
        return find("select l from Letter l where l.id <= :most", Letter.class, most);
    }

    public List<InvoiceUse> invoiceUses(long most) {
        return find("select i from InvoiceUse i where i.id <= :most", InvoiceUse.class, most);
    }

    public List<Board> boards(long most) {
        return find("select b from Board b where b.id <= :most", Board.class, most);
    }

    public List<BoardUse> boardUses(long most) {
        return find("select b from BoardUse b where b.id <= :most", BoardUse.class, most);
    }

    public List<Vendor> vendors(long most) {
        return find("select v from Vendor v where v.id <= :most", Vendor.class, most);
    }

    public List<VendorInfo> vendorInfos(long most) {
        return find("select v from VendorInfo v where v.id <= :most", VendorInfo.class, most);
    }

    public List<Vehicle> vehicles(long most) {
        return find("select v from Vehicle v where v.id <= :most", Vehicle.class, most);
    }

    public List<VehicleUse> vehicleUses(long most) {
        return find("select v from VehicleUse v where v.id <= :most", VehicleUse.class, most);
    }

    public List<Neighbor> neighbors(long most) {
        return find("select n from Neighbor n where n.id <= :most", Neighbor.class, most);
    }

    public List<Page> pagesOfCatalogs(long most) {
        return find("select p from Catalog c join c.pages p where c.id <= :most", Page.class, most);
    }

    public List<BasketItem> itemsOfBaskets(long most) {
        return find("select i from Basket b join b.items i where b.id <= :most and i.id < 100", BasketItem.class, most);
    }

    public List<Card> cardsOfMembers(long most) {
        return find("select c from Member m join m.card c where m.id <= :most", Card.class, most);
    }

    public List<Member> membersOfCards(long most) {
        return find("select m from Card c join c.member m where c.id <= :most", Member.class, most);
    }

    public List<Object[]> purchasesAndBuyers(long most) {
        return find("select p, b from Purchase p join p.buyer b where p.id <= :most", Object[].class, most);
    }

    public List<Object[]> pathAndPurchase(long most) {
        return find("select p.buyer, p from Purchase p where p.id <= :most", Object[].class, most);
    }

    public List<Page> pagesOfQueryDsl(long most) {
        return queries.select(page).from(catalog).join(catalog.pages, page).where(catalog.id.loe(most)).fetch();
    }

    public List<Refund> refundsOfQueryDsl(long most) {
        return queries.selectFrom(refund).leftJoin(refund.purchase).fetchJoin().where(refund.id.loe(most)).fetch();
    }

    public List<Refund> refundsOfCriteria(long most) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Refund> query = cb.createQuery(Refund.class);
        Root<Refund> root = query.from(Refund.class);
        root.fetch("region");
        query.select(root).where(cb.le(root.get("id"), most));
        return em.createQuery(query).getResultList();
    }

    /** The first condition has a join to fetch, the other one does not. */
    public List<Purchase> fetchedOrNot(boolean fetch, long most) {
        JPAQuery<Purchase> query = queries.selectFrom(purchase).where(purchase.id.loe(most));
        if (fetch) {
            query.leftJoin(purchase.buyer, buyer).fetchJoin();
        }
        return query.fetch();
    }

    public List<Buyer> selectedPath(long most) {
        return queries.select(purchase.buyer).from(purchase).where(purchase.id.loe(most)).fetch();
    }

    public List<Tuple> entityAndValue(long most) {
        return queries.select(purchase, purchase.total).from(purchase).where(purchase.id.loe(most)).fetch();
    }

    public List<Long> onlyValues(long most) {
        return queries.select(purchase.buyer.id).from(purchase).where(purchase.id.loe(most)).fetch();
    }

    public List<Purchase> criteria(long most) {
        CriteriaBuilder cb = em.getCriteriaBuilder();
        CriteriaQuery<Purchase> query = cb.createQuery(Purchase.class);
        Root<Purchase> root = query.from(Purchase.class);
        root.fetch("giftFor");
        query.select(root).where(cb.le(root.get("id"), most));
        return em.createQuery(query).getResultList();
    }

    public List<?> sql(long most) {
        return em.createNativeQuery("select * from purchase where id <= :most", Purchase.class)
            .setParameter("most", most).getResultList();
    }

    public int change(long most) {
        return em.createQuery("update Purchase p set p.total = 1 where p.id <= :most")
            .setParameter("most", most).executeUpdate();
    }
}

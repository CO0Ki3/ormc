package shop.loads;

import static shop.loads.QAd.ad;
import static shop.loads.QBoard.board;
import static shop.loads.QBranch.branch;
import static shop.loads.QBuyer.buyer;
import static shop.loads.QCard.card;
import static shop.loads.QCatalog.catalog;
import static shop.loads.QCatalogOrder.catalogOrder;
import static shop.loads.QCoded.coded;
import static shop.loads.QComplaint.complaint;
import static shop.loads.QDisplay.display;
import static shop.loads.QEscalation.escalation;
import static shop.loads.QInvoice.invoice;
import static shop.loads.QLabel.label;
import static shop.loads.QLetter.letter;
import static shop.loads.QMaker.maker;
import static shop.loads.QMember.member;
import static shop.loads.QNotice.notice;
import static shop.loads.QOffer.offer;
import static shop.loads.QPage.page;
import static shop.loads.QPurchase.purchase;
import static shop.loads.QRefund.refund;
import static shop.loads.QRegion.region;
import static shop.loads.QSafe.safe;
import static shop.loads.QSafeKey.safeKey;
import static shop.loads.QScan.scan;

import com.querydsl.jpa.impl.JPAQueryFactory;
import java.util.List;

/** Every kind of association in every clause of QueryDSL. */
public class KindsOfQueryDsl {
    private final JPAQueryFactory queries;

    public KindsOfQueryDsl(JPAQueryFactory queries) {
        this.queries = queries;
    }

    public List<Buyer> plainSelect() {
        return queries.select(purchase.giftFor).from(purchase).fetch();
    }

    public List<Purchase> plainWhere() {
        return queries.selectFrom(purchase).where(purchase.giftFor.name.eq("x")).fetch();
    }

    public List<Purchase> plainWhereId() {
        return queries.selectFrom(purchase).where(purchase.giftFor.id.eq(1L)).fetch();
    }

    public List<Purchase> plainIsNull() {
        return queries.selectFrom(purchase).where(purchase.giftFor.isNull()).fetch();
    }

    public List<Purchase> plainOrder() {
        return queries.selectFrom(purchase).orderBy(purchase.giftFor.name.desc()).fetch();
    }

    public List<Purchase> plainOrderId() {
        return queries.selectFrom(purchase).orderBy(purchase.giftFor.id.asc()).fetch();
    }

    public List<Purchase> plainWhereAndOrder() {
        return queries.selectFrom(purchase).where(purchase.giftFor.name.eq("x")).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> plainWhereAndOrderId() {
        return queries.selectFrom(purchase).where(purchase.giftFor.name.eq("x")).orderBy(purchase.giftFor.id.asc()).fetch();
    }

    public List<Purchase> plainWhereIdAndOrder() {
        return queries.selectFrom(purchase).where(purchase.giftFor.id.eq(1L)).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> plainWhereIdAndOrderId() {
        return queries.selectFrom(purchase).where(purchase.giftFor.id.eq(1L)).orderBy(purchase.giftFor.id.asc()).fetch();
    }

    public List<Purchase> plainWhereItAndOrder() {
        return queries.selectFrom(purchase).where(purchase.giftFor.isNotNull()).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> plainOrderBeforeWhere() {
        return queries.selectFrom(purchase).orderBy(purchase.giftFor.name.asc()).where(purchase.giftFor.name.eq("x")).fetch();
    }

    public List<Purchase> plainOrderTwice() {
        return queries.selectFrom(purchase).orderBy(purchase.giftFor.name.asc(), purchase.giftFor.id.desc()).fetch();
    }

    public List<Purchase> plainFetchAndOrder() {
        return queries.selectFrom(purchase).leftJoin(purchase.giftFor).fetchJoin().orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> plainAliasAndOrder() {
        return queries.selectFrom(purchase).leftJoin(purchase.giftFor, buyer).fetchJoin().where(buyer.id.eq(1L)).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<String> plainSelectAndOrder() {
        return queries.select(purchase.giftFor.name).from(purchase).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> plainFetchPage() {
        return queries.selectFrom(purchase).leftJoin(purchase.giftFor).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Purchase> plainFetchAndWhere() {
        return queries.selectFrom(purchase).leftJoin(purchase.giftFor).fetchJoin().where(purchase.giftFor.name.eq("x")).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> plainJoined() {
        return queries.selectFrom(purchase).leftJoin(purchase.giftFor, buyer).where(buyer.name.eq("x")).orderBy(buyer.id.asc()).fetch();
    }

    public List<Purchase> plainJoinedId() {
        return queries.selectFrom(purchase).join(purchase.giftFor, buyer).where(buyer.id.eq(1L)).fetch();
    }

    public List<Buyer> plainSelectJoined() {
        return queries.select(buyer).from(purchase).join(purchase.giftFor, buyer).fetch();
    }

    public List<Long> plainCount() {
        return queries.select(purchase.giftFor.count()).from(purchase).fetch();
    }

    public List<String> plainGroup() {
        return queries.select(purchase.giftFor.name).from(purchase).groupBy(purchase.giftFor.name).fetch();
    }

    public List<Purchase> plainFirst() {
        return java.util.Arrays.asList(queries.selectFrom(purchase).leftJoin(purchase.giftFor).fetchJoin().fetchFirst());
    }

    public List<Purchase> requiredSelect() {
        return queries.select(refund.purchase).from(refund).fetch();
    }

    public List<Refund> requiredWhere() {
        return queries.selectFrom(refund).where(refund.purchase.total.eq(1)).fetch();
    }

    public List<Refund> requiredWhereId() {
        return queries.selectFrom(refund).where(refund.purchase.id.eq(1L)).fetch();
    }

    public List<Refund> requiredIsNull() {
        return queries.selectFrom(refund).where(refund.purchase.isNull()).fetch();
    }

    public List<Refund> requiredOrder() {
        return queries.selectFrom(refund).orderBy(refund.purchase.total.desc()).fetch();
    }

    public List<Refund> requiredOrderId() {
        return queries.selectFrom(refund).orderBy(refund.purchase.id.asc()).fetch();
    }

    public List<Refund> requiredWhereAndOrder() {
        return queries.selectFrom(refund).where(refund.purchase.total.eq(1)).orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Refund> requiredWhereAndOrderId() {
        return queries.selectFrom(refund).where(refund.purchase.total.eq(1)).orderBy(refund.purchase.id.asc()).fetch();
    }

    public List<Refund> requiredWhereIdAndOrder() {
        return queries.selectFrom(refund).where(refund.purchase.id.eq(1L)).orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Refund> requiredWhereIdAndOrderId() {
        return queries.selectFrom(refund).where(refund.purchase.id.eq(1L)).orderBy(refund.purchase.id.asc()).fetch();
    }

    public List<Refund> requiredWhereItAndOrder() {
        return queries.selectFrom(refund).where(refund.purchase.isNotNull()).orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Refund> requiredOrderBeforeWhere() {
        return queries.selectFrom(refund).orderBy(refund.purchase.total.asc()).where(refund.purchase.total.eq(1)).fetch();
    }

    public List<Refund> requiredOrderTwice() {
        return queries.selectFrom(refund).orderBy(refund.purchase.total.asc(), refund.purchase.id.desc()).fetch();
    }

    public List<Refund> requiredFetchAndOrder() {
        return queries.selectFrom(refund).leftJoin(refund.purchase).fetchJoin().orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Refund> requiredAliasAndOrder() {
        return queries.selectFrom(refund).leftJoin(refund.purchase, purchase).fetchJoin().where(purchase.id.eq(1L)).orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Integer> requiredSelectAndOrder() {
        return queries.select(refund.purchase.total).from(refund).orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Refund> requiredFetchPage() {
        return queries.selectFrom(refund).leftJoin(refund.purchase).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Refund> requiredFetchAndWhere() {
        return queries.selectFrom(refund).leftJoin(refund.purchase).fetchJoin().where(refund.purchase.total.eq(1)).orderBy(refund.purchase.total.asc()).fetch();
    }

    public List<Refund> requiredJoined() {
        return queries.selectFrom(refund).leftJoin(refund.purchase, purchase).where(purchase.total.eq(1)).orderBy(purchase.id.asc()).fetch();
    }

    public List<Refund> requiredJoinedId() {
        return queries.selectFrom(refund).join(refund.purchase, purchase).where(purchase.id.eq(1L)).fetch();
    }

    public List<Purchase> requiredSelectJoined() {
        return queries.select(purchase).from(refund).join(refund.purchase, purchase).fetch();
    }

    public List<Long> requiredCount() {
        return queries.select(refund.purchase.count()).from(refund).fetch();
    }

    public List<Integer> requiredGroup() {
        return queries.select(refund.purchase.total).from(refund).groupBy(refund.purchase.total).fetch();
    }

    public List<Refund> requiredFirst() {
        return java.util.Arrays.asList(queries.selectFrom(refund).leftJoin(refund.purchase).fetchJoin().fetchFirst());
    }

    public List<Region> requiredKeySelect() {
        return queries.select(refund.region).from(refund).fetch();
    }

    public List<Refund> requiredKeyWhere() {
        return queries.selectFrom(refund).where(refund.region.name.eq("x")).fetch();
    }

    public List<Refund> requiredKeyWhereId() {
        return queries.selectFrom(refund).where(refund.region.id.eq(1L)).fetch();
    }

    public List<Refund> requiredKeyIsNull() {
        return queries.selectFrom(refund).where(refund.region.isNull()).fetch();
    }

    public List<Refund> requiredKeyOrder() {
        return queries.selectFrom(refund).orderBy(refund.region.name.desc()).fetch();
    }

    public List<Refund> requiredKeyOrderId() {
        return queries.selectFrom(refund).orderBy(refund.region.id.asc()).fetch();
    }

    public List<Refund> requiredKeyWhereAndOrder() {
        return queries.selectFrom(refund).where(refund.region.name.eq("x")).orderBy(refund.region.name.asc()).fetch();
    }

    public List<Refund> requiredKeyWhereAndOrderId() {
        return queries.selectFrom(refund).where(refund.region.name.eq("x")).orderBy(refund.region.id.asc()).fetch();
    }

    public List<Refund> requiredKeyWhereIdAndOrder() {
        return queries.selectFrom(refund).where(refund.region.id.eq(1L)).orderBy(refund.region.name.asc()).fetch();
    }

    public List<Refund> requiredKeyWhereIdAndOrderId() {
        return queries.selectFrom(refund).where(refund.region.id.eq(1L)).orderBy(refund.region.id.asc()).fetch();
    }

    public List<Refund> requiredKeyWhereItAndOrder() {
        return queries.selectFrom(refund).where(refund.region.isNotNull()).orderBy(refund.region.name.asc()).fetch();
    }

    public List<Refund> requiredKeyOrderBeforeWhere() {
        return queries.selectFrom(refund).orderBy(refund.region.name.asc()).where(refund.region.name.eq("x")).fetch();
    }

    public List<Refund> requiredKeyOrderTwice() {
        return queries.selectFrom(refund).orderBy(refund.region.name.asc(), refund.region.id.desc()).fetch();
    }

    public List<Refund> requiredKeyFetchAndOrder() {
        return queries.selectFrom(refund).leftJoin(refund.region).fetchJoin().orderBy(refund.region.name.asc()).fetch();
    }

    public List<Refund> requiredKeyAliasAndOrder() {
        return queries.selectFrom(refund).leftJoin(refund.region, region).fetchJoin().where(region.id.eq(1L)).orderBy(refund.region.name.asc()).fetch();
    }

    public List<String> requiredKeySelectAndOrder() {
        return queries.select(refund.region.name).from(refund).orderBy(refund.region.name.asc()).fetch();
    }

    public List<Refund> requiredKeyFetchPage() {
        return queries.selectFrom(refund).leftJoin(refund.region).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Refund> requiredKeyFetchAndWhere() {
        return queries.selectFrom(refund).leftJoin(refund.region).fetchJoin().where(refund.region.name.eq("x")).orderBy(refund.region.name.asc()).fetch();
    }

    public List<Refund> requiredKeyJoined() {
        return queries.selectFrom(refund).leftJoin(refund.region, region).where(region.name.eq("x")).orderBy(region.id.asc()).fetch();
    }

    public List<Refund> requiredKeyJoinedId() {
        return queries.selectFrom(refund).join(refund.region, region).where(region.id.eq(1L)).fetch();
    }

    public List<Region> requiredKeySelectJoined() {
        return queries.select(region).from(refund).join(refund.region, region).fetch();
    }

    public List<Long> requiredKeyCount() {
        return queries.select(refund.region.count()).from(refund).fetch();
    }

    public List<String> requiredKeyGroup() {
        return queries.select(refund.region.name).from(refund).groupBy(refund.region.name).fetch();
    }

    public List<Refund> requiredKeyFirst() {
        return java.util.Arrays.asList(queries.selectFrom(refund).leftJoin(refund.region).fetchJoin().fetchFirst());
    }

    public List<Coded> otherColumnSelect() {
        return queries.select(scan.coded).from(scan).fetch();
    }

    public List<Scan> otherColumnWhere() {
        return queries.selectFrom(scan).where(scan.coded.name.eq("x")).fetch();
    }

    public List<Scan> otherColumnWhereId() {
        return queries.selectFrom(scan).where(scan.coded.id.eq(1L)).fetch();
    }

    public List<Scan> otherColumnIsNull() {
        return queries.selectFrom(scan).where(scan.coded.isNull()).fetch();
    }

    public List<Scan> otherColumnOrder() {
        return queries.selectFrom(scan).orderBy(scan.coded.name.desc()).fetch();
    }

    public List<Scan> otherColumnOrderId() {
        return queries.selectFrom(scan).orderBy(scan.coded.id.asc()).fetch();
    }

    public List<Scan> otherColumnWhereAndOrder() {
        return queries.selectFrom(scan).where(scan.coded.name.eq("x")).orderBy(scan.coded.name.asc()).fetch();
    }

    public List<Scan> otherColumnWhereAndOrderId() {
        return queries.selectFrom(scan).where(scan.coded.name.eq("x")).orderBy(scan.coded.id.asc()).fetch();
    }

    public List<Scan> otherColumnWhereIdAndOrder() {
        return queries.selectFrom(scan).where(scan.coded.id.eq(1L)).orderBy(scan.coded.name.asc()).fetch();
    }

    public List<Scan> otherColumnWhereIdAndOrderId() {
        return queries.selectFrom(scan).where(scan.coded.id.eq(1L)).orderBy(scan.coded.id.asc()).fetch();
    }

    public List<Scan> otherColumnWhereItAndOrder() {
        return queries.selectFrom(scan).where(scan.coded.isNotNull()).orderBy(scan.coded.name.asc()).fetch();
    }

    public List<Scan> otherColumnOrderBeforeWhere() {
        return queries.selectFrom(scan).orderBy(scan.coded.name.asc()).where(scan.coded.name.eq("x")).fetch();
    }

    public List<Scan> otherColumnOrderTwice() {
        return queries.selectFrom(scan).orderBy(scan.coded.name.asc(), scan.coded.id.desc()).fetch();
    }

    public List<Scan> otherColumnFetchAndOrder() {
        return queries.selectFrom(scan).leftJoin(scan.coded).fetchJoin().orderBy(scan.coded.name.asc()).fetch();
    }

    public List<Scan> otherColumnAliasAndOrder() {
        return queries.selectFrom(scan).leftJoin(scan.coded, coded).fetchJoin().where(coded.id.eq(1L)).orderBy(scan.coded.name.asc()).fetch();
    }

    public List<String> otherColumnSelectAndOrder() {
        return queries.select(scan.coded.name).from(scan).orderBy(scan.coded.name.asc()).fetch();
    }

    public List<Scan> otherColumnFetchPage() {
        return queries.selectFrom(scan).leftJoin(scan.coded).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Scan> otherColumnFetchAndWhere() {
        return queries.selectFrom(scan).leftJoin(scan.coded).fetchJoin().where(scan.coded.name.eq("x")).orderBy(scan.coded.name.asc()).fetch();
    }

    public List<Scan> otherColumnJoined() {
        return queries.selectFrom(scan).leftJoin(scan.coded, coded).where(coded.name.eq("x")).orderBy(coded.id.asc()).fetch();
    }

    public List<Scan> otherColumnJoinedId() {
        return queries.selectFrom(scan).join(scan.coded, coded).where(coded.id.eq(1L)).fetch();
    }

    public List<Coded> otherColumnSelectJoined() {
        return queries.select(coded).from(scan).join(scan.coded, coded).fetch();
    }

    public List<Long> otherColumnCount() {
        return queries.select(scan.coded.count()).from(scan).fetch();
    }

    public List<String> otherColumnGroup() {
        return queries.select(scan.coded.name).from(scan).groupBy(scan.coded.name).fetch();
    }

    public List<Scan> otherColumnFirst() {
        return java.util.Arrays.asList(queries.selectFrom(scan).leftJoin(scan.coded).fetchJoin().fetchFirst());
    }

    public List<Maker> embeddedSelect() {
        return queries.select(branch.contact.via).from(branch).fetch();
    }

    public List<Branch> embeddedWhere() {
        return queries.selectFrom(branch).where(branch.contact.via.name.eq("x")).fetch();
    }

    public List<Branch> embeddedWhereId() {
        return queries.selectFrom(branch).where(branch.contact.via.id.eq(1L)).fetch();
    }

    public List<Branch> embeddedIsNull() {
        return queries.selectFrom(branch).where(branch.contact.via.isNull()).fetch();
    }

    public List<Branch> embeddedOrder() {
        return queries.selectFrom(branch).orderBy(branch.contact.via.name.desc()).fetch();
    }

    public List<Branch> embeddedOrderId() {
        return queries.selectFrom(branch).orderBy(branch.contact.via.id.asc()).fetch();
    }

    public List<Branch> embeddedWhereAndOrder() {
        return queries.selectFrom(branch).where(branch.contact.via.name.eq("x")).orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<Branch> embeddedWhereAndOrderId() {
        return queries.selectFrom(branch).where(branch.contact.via.name.eq("x")).orderBy(branch.contact.via.id.asc()).fetch();
    }

    public List<Branch> embeddedWhereIdAndOrder() {
        return queries.selectFrom(branch).where(branch.contact.via.id.eq(1L)).orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<Branch> embeddedWhereIdAndOrderId() {
        return queries.selectFrom(branch).where(branch.contact.via.id.eq(1L)).orderBy(branch.contact.via.id.asc()).fetch();
    }

    public List<Branch> embeddedWhereItAndOrder() {
        return queries.selectFrom(branch).where(branch.contact.via.isNotNull()).orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<Branch> embeddedOrderBeforeWhere() {
        return queries.selectFrom(branch).orderBy(branch.contact.via.name.asc()).where(branch.contact.via.name.eq("x")).fetch();
    }

    public List<Branch> embeddedOrderTwice() {
        return queries.selectFrom(branch).orderBy(branch.contact.via.name.asc(), branch.contact.via.id.desc()).fetch();
    }

    public List<Branch> embeddedFetchAndOrder() {
        return queries.selectFrom(branch).leftJoin(branch.contact.via).fetchJoin().orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<Branch> embeddedAliasAndOrder() {
        return queries.selectFrom(branch).leftJoin(branch.contact.via, maker).fetchJoin().where(maker.id.eq(1L)).orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<String> embeddedSelectAndOrder() {
        return queries.select(branch.contact.via.name).from(branch).orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<Branch> embeddedFetchPage() {
        return queries.selectFrom(branch).leftJoin(branch.contact.via).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Branch> embeddedFetchAndWhere() {
        return queries.selectFrom(branch).leftJoin(branch.contact.via).fetchJoin().where(branch.contact.via.name.eq("x")).orderBy(branch.contact.via.name.asc()).fetch();
    }

    public List<Branch> embeddedJoined() {
        return queries.selectFrom(branch).leftJoin(branch.contact.via, maker).where(maker.name.eq("x")).orderBy(maker.id.asc()).fetch();
    }

    public List<Branch> embeddedJoinedId() {
        return queries.selectFrom(branch).join(branch.contact.via, maker).where(maker.id.eq(1L)).fetch();
    }

    public List<Maker> embeddedSelectJoined() {
        return queries.select(maker).from(branch).join(branch.contact.via, maker).fetch();
    }

    public List<Long> embeddedCount() {
        return queries.select(branch.contact.via.count()).from(branch).fetch();
    }

    public List<String> embeddedGroup() {
        return queries.select(branch.contact.via.name).from(branch).groupBy(branch.contact.via.name).fetch();
    }

    public List<Branch> embeddedFirst() {
        return java.util.Arrays.asList(queries.selectFrom(branch).leftJoin(branch.contact.via).fetchJoin().fetchFirst());
    }

    public List<Card> otherSideSelect() {
        return queries.select(member.card).from(member).fetch();
    }

    public List<Member> otherSideWhere() {
        return queries.selectFrom(member).where(member.card.number.eq("x")).fetch();
    }

    public List<Member> otherSideWhereId() {
        return queries.selectFrom(member).where(member.card.id.eq(1L)).fetch();
    }

    public List<Member> otherSideIsNull() {
        return queries.selectFrom(member).where(member.card.isNull()).fetch();
    }

    public List<Member> otherSideOrder() {
        return queries.selectFrom(member).orderBy(member.card.number.desc()).fetch();
    }

    public List<Member> otherSideOrderId() {
        return queries.selectFrom(member).orderBy(member.card.id.asc()).fetch();
    }

    public List<Member> otherSideWhereAndOrder() {
        return queries.selectFrom(member).where(member.card.number.eq("x")).orderBy(member.card.number.asc()).fetch();
    }

    public List<Member> otherSideWhereAndOrderId() {
        return queries.selectFrom(member).where(member.card.number.eq("x")).orderBy(member.card.id.asc()).fetch();
    }

    public List<Member> otherSideWhereIdAndOrder() {
        return queries.selectFrom(member).where(member.card.id.eq(1L)).orderBy(member.card.number.asc()).fetch();
    }

    public List<Member> otherSideWhereIdAndOrderId() {
        return queries.selectFrom(member).where(member.card.id.eq(1L)).orderBy(member.card.id.asc()).fetch();
    }

    public List<Member> otherSideWhereItAndOrder() {
        return queries.selectFrom(member).where(member.card.isNotNull()).orderBy(member.card.number.asc()).fetch();
    }

    public List<Member> otherSideOrderBeforeWhere() {
        return queries.selectFrom(member).orderBy(member.card.number.asc()).where(member.card.number.eq("x")).fetch();
    }

    public List<Member> otherSideOrderTwice() {
        return queries.selectFrom(member).orderBy(member.card.number.asc(), member.card.id.desc()).fetch();
    }

    public List<Member> otherSideFetchAndOrder() {
        return queries.selectFrom(member).leftJoin(member.card).fetchJoin().orderBy(member.card.number.asc()).fetch();
    }

    public List<Member> otherSideAliasAndOrder() {
        return queries.selectFrom(member).leftJoin(member.card, card).fetchJoin().where(card.id.eq(1L)).orderBy(member.card.number.asc()).fetch();
    }

    public List<String> otherSideSelectAndOrder() {
        return queries.select(member.card.number).from(member).orderBy(member.card.number.asc()).fetch();
    }

    public List<Member> otherSideFetchPage() {
        return queries.selectFrom(member).leftJoin(member.card).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Member> otherSideFetchAndWhere() {
        return queries.selectFrom(member).leftJoin(member.card).fetchJoin().where(member.card.number.eq("x")).orderBy(member.card.number.asc()).fetch();
    }

    public List<Member> otherSideJoined() {
        return queries.selectFrom(member).leftJoin(member.card, card).where(card.number.eq("x")).orderBy(card.id.asc()).fetch();
    }

    public List<Member> otherSideJoinedId() {
        return queries.selectFrom(member).join(member.card, card).where(card.id.eq(1L)).fetch();
    }

    public List<Card> otherSideSelectJoined() {
        return queries.select(card).from(member).join(member.card, card).fetch();
    }

    public List<Long> otherSideCount() {
        return queries.select(member.card.count()).from(member).fetch();
    }

    public List<String> otherSideGroup() {
        return queries.select(member.card.number).from(member).groupBy(member.card.number).fetch();
    }

    public List<Member> otherSideFirst() {
        return java.util.Arrays.asList(queries.selectFrom(member).leftJoin(member.card).fetchJoin().fetchFirst());
    }

    public List<SafeKey> requiredOtherSideSelect() {
        return queries.select(safe.safeKey).from(safe).fetch();
    }

    public List<Safe> requiredOtherSideWhere() {
        return queries.selectFrom(safe).where(safe.safeKey.shape.eq("x")).fetch();
    }

    public List<Safe> requiredOtherSideWhereId() {
        return queries.selectFrom(safe).where(safe.safeKey.id.eq(1L)).fetch();
    }

    public List<Safe> requiredOtherSideIsNull() {
        return queries.selectFrom(safe).where(safe.safeKey.isNull()).fetch();
    }

    public List<Safe> requiredOtherSideOrder() {
        return queries.selectFrom(safe).orderBy(safe.safeKey.shape.desc()).fetch();
    }

    public List<Safe> requiredOtherSideOrderId() {
        return queries.selectFrom(safe).orderBy(safe.safeKey.id.asc()).fetch();
    }

    public List<Safe> requiredOtherSideWhereAndOrder() {
        return queries.selectFrom(safe).where(safe.safeKey.shape.eq("x")).orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<Safe> requiredOtherSideWhereAndOrderId() {
        return queries.selectFrom(safe).where(safe.safeKey.shape.eq("x")).orderBy(safe.safeKey.id.asc()).fetch();
    }

    public List<Safe> requiredOtherSideWhereIdAndOrder() {
        return queries.selectFrom(safe).where(safe.safeKey.id.eq(1L)).orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<Safe> requiredOtherSideWhereIdAndOrderId() {
        return queries.selectFrom(safe).where(safe.safeKey.id.eq(1L)).orderBy(safe.safeKey.id.asc()).fetch();
    }

    public List<Safe> requiredOtherSideWhereItAndOrder() {
        return queries.selectFrom(safe).where(safe.safeKey.isNotNull()).orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<Safe> requiredOtherSideOrderBeforeWhere() {
        return queries.selectFrom(safe).orderBy(safe.safeKey.shape.asc()).where(safe.safeKey.shape.eq("x")).fetch();
    }

    public List<Safe> requiredOtherSideOrderTwice() {
        return queries.selectFrom(safe).orderBy(safe.safeKey.shape.asc(), safe.safeKey.id.desc()).fetch();
    }

    public List<Safe> requiredOtherSideFetchAndOrder() {
        return queries.selectFrom(safe).leftJoin(safe.safeKey).fetchJoin().orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<Safe> requiredOtherSideAliasAndOrder() {
        return queries.selectFrom(safe).leftJoin(safe.safeKey, safeKey).fetchJoin().where(safeKey.id.eq(1L)).orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<String> requiredOtherSideSelectAndOrder() {
        return queries.select(safe.safeKey.shape).from(safe).orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<Safe> requiredOtherSideFetchPage() {
        return queries.selectFrom(safe).leftJoin(safe.safeKey).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Safe> requiredOtherSideFetchAndWhere() {
        return queries.selectFrom(safe).leftJoin(safe.safeKey).fetchJoin().where(safe.safeKey.shape.eq("x")).orderBy(safe.safeKey.shape.asc()).fetch();
    }

    public List<Safe> requiredOtherSideJoined() {
        return queries.selectFrom(safe).leftJoin(safe.safeKey, safeKey).where(safeKey.shape.eq("x")).orderBy(safeKey.id.asc()).fetch();
    }

    public List<Safe> requiredOtherSideJoinedId() {
        return queries.selectFrom(safe).join(safe.safeKey, safeKey).where(safeKey.id.eq(1L)).fetch();
    }

    public List<SafeKey> requiredOtherSideSelectJoined() {
        return queries.select(safeKey).from(safe).join(safe.safeKey, safeKey).fetch();
    }

    public List<Long> requiredOtherSideCount() {
        return queries.select(safe.safeKey.count()).from(safe).fetch();
    }

    public List<String> requiredOtherSideGroup() {
        return queries.select(safe.safeKey.shape).from(safe).groupBy(safe.safeKey.shape).fetch();
    }

    public List<Safe> requiredOtherSideFirst() {
        return java.util.Arrays.asList(queries.selectFrom(safe).leftJoin(safe.safeKey).fetchJoin().fetchFirst());
    }

    public List<Letter> sameKeySelect() {
        return queries.select(invoice.letter).from(invoice).fetch();
    }

    public List<Invoice> sameKeyWhere() {
        return queries.selectFrom(invoice).where(invoice.letter.text.eq("x")).fetch();
    }

    public List<Invoice> sameKeyWhereId() {
        return queries.selectFrom(invoice).where(invoice.letter.id.eq(1L)).fetch();
    }

    public List<Invoice> sameKeyIsNull() {
        return queries.selectFrom(invoice).where(invoice.letter.isNull()).fetch();
    }

    public List<Invoice> sameKeyOrder() {
        return queries.selectFrom(invoice).orderBy(invoice.letter.text.desc()).fetch();
    }

    public List<Invoice> sameKeyOrderId() {
        return queries.selectFrom(invoice).orderBy(invoice.letter.id.asc()).fetch();
    }

    public List<Invoice> sameKeyWhereAndOrder() {
        return queries.selectFrom(invoice).where(invoice.letter.text.eq("x")).orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<Invoice> sameKeyWhereAndOrderId() {
        return queries.selectFrom(invoice).where(invoice.letter.text.eq("x")).orderBy(invoice.letter.id.asc()).fetch();
    }

    public List<Invoice> sameKeyWhereIdAndOrder() {
        return queries.selectFrom(invoice).where(invoice.letter.id.eq(1L)).orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<Invoice> sameKeyWhereIdAndOrderId() {
        return queries.selectFrom(invoice).where(invoice.letter.id.eq(1L)).orderBy(invoice.letter.id.asc()).fetch();
    }

    public List<Invoice> sameKeyWhereItAndOrder() {
        return queries.selectFrom(invoice).where(invoice.letter.isNotNull()).orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<Invoice> sameKeyOrderBeforeWhere() {
        return queries.selectFrom(invoice).orderBy(invoice.letter.text.asc()).where(invoice.letter.text.eq("x")).fetch();
    }

    public List<Invoice> sameKeyOrderTwice() {
        return queries.selectFrom(invoice).orderBy(invoice.letter.text.asc(), invoice.letter.id.desc()).fetch();
    }

    public List<Invoice> sameKeyFetchAndOrder() {
        return queries.selectFrom(invoice).leftJoin(invoice.letter).fetchJoin().orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<Invoice> sameKeyAliasAndOrder() {
        return queries.selectFrom(invoice).leftJoin(invoice.letter, letter).fetchJoin().where(letter.id.eq(1L)).orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<String> sameKeySelectAndOrder() {
        return queries.select(invoice.letter.text).from(invoice).orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<Invoice> sameKeyFetchPage() {
        return queries.selectFrom(invoice).leftJoin(invoice.letter).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Invoice> sameKeyFetchAndWhere() {
        return queries.selectFrom(invoice).leftJoin(invoice.letter).fetchJoin().where(invoice.letter.text.eq("x")).orderBy(invoice.letter.text.asc()).fetch();
    }

    public List<Invoice> sameKeyJoined() {
        return queries.selectFrom(invoice).leftJoin(invoice.letter, letter).where(letter.text.eq("x")).orderBy(letter.id.asc()).fetch();
    }

    public List<Invoice> sameKeyJoinedId() {
        return queries.selectFrom(invoice).join(invoice.letter, letter).where(letter.id.eq(1L)).fetch();
    }

    public List<Letter> sameKeySelectJoined() {
        return queries.select(letter).from(invoice).join(invoice.letter, letter).fetch();
    }

    public List<Long> sameKeyCount() {
        return queries.select(invoice.letter.count()).from(invoice).fetch();
    }

    public List<String> sameKeyGroup() {
        return queries.select(invoice.letter.text).from(invoice).groupBy(invoice.letter.text).fetch();
    }

    public List<Invoice> sameKeyFirst() {
        return java.util.Arrays.asList(queries.selectFrom(invoice).leftJoin(invoice.letter).fetchJoin().fetchFirst());
    }

    public List<Offer> restrictedSelect() {
        return queries.select(ad.offer).from(ad).fetch();
    }

    public List<Ad> restrictedWhere() {
        return queries.selectFrom(ad).where(ad.offer.text.eq("x")).fetch();
    }

    public List<Ad> restrictedWhereId() {
        return queries.selectFrom(ad).where(ad.offer.id.eq(1L)).fetch();
    }

    public List<Ad> restrictedIsNull() {
        return queries.selectFrom(ad).where(ad.offer.isNull()).fetch();
    }

    public List<Ad> restrictedOrder() {
        return queries.selectFrom(ad).orderBy(ad.offer.text.desc()).fetch();
    }

    public List<Ad> restrictedOrderId() {
        return queries.selectFrom(ad).orderBy(ad.offer.id.asc()).fetch();
    }

    public List<Ad> restrictedWhereAndOrder() {
        return queries.selectFrom(ad).where(ad.offer.text.eq("x")).orderBy(ad.offer.text.asc()).fetch();
    }

    public List<Ad> restrictedWhereAndOrderId() {
        return queries.selectFrom(ad).where(ad.offer.text.eq("x")).orderBy(ad.offer.id.asc()).fetch();
    }

    public List<Ad> restrictedWhereIdAndOrder() {
        return queries.selectFrom(ad).where(ad.offer.id.eq(1L)).orderBy(ad.offer.text.asc()).fetch();
    }

    public List<Ad> restrictedWhereIdAndOrderId() {
        return queries.selectFrom(ad).where(ad.offer.id.eq(1L)).orderBy(ad.offer.id.asc()).fetch();
    }

    public List<Ad> restrictedWhereItAndOrder() {
        return queries.selectFrom(ad).where(ad.offer.isNotNull()).orderBy(ad.offer.text.asc()).fetch();
    }

    public List<Ad> restrictedOrderBeforeWhere() {
        return queries.selectFrom(ad).orderBy(ad.offer.text.asc()).where(ad.offer.text.eq("x")).fetch();
    }

    public List<Ad> restrictedOrderTwice() {
        return queries.selectFrom(ad).orderBy(ad.offer.text.asc(), ad.offer.id.desc()).fetch();
    }

    public List<Ad> restrictedFetchAndOrder() {
        return queries.selectFrom(ad).leftJoin(ad.offer).fetchJoin().orderBy(ad.offer.text.asc()).fetch();
    }

    public List<Ad> restrictedAliasAndOrder() {
        return queries.selectFrom(ad).leftJoin(ad.offer, offer).fetchJoin().where(offer.id.eq(1L)).orderBy(ad.offer.text.asc()).fetch();
    }

    public List<String> restrictedSelectAndOrder() {
        return queries.select(ad.offer.text).from(ad).orderBy(ad.offer.text.asc()).fetch();
    }

    public List<Ad> restrictedFetchPage() {
        return queries.selectFrom(ad).leftJoin(ad.offer).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Ad> restrictedFetchAndWhere() {
        return queries.selectFrom(ad).leftJoin(ad.offer).fetchJoin().where(ad.offer.text.eq("x")).orderBy(ad.offer.text.asc()).fetch();
    }

    public List<Ad> restrictedJoined() {
        return queries.selectFrom(ad).leftJoin(ad.offer, offer).where(offer.text.eq("x")).orderBy(offer.id.asc()).fetch();
    }

    public List<Ad> restrictedJoinedId() {
        return queries.selectFrom(ad).join(ad.offer, offer).where(offer.id.eq(1L)).fetch();
    }

    public List<Offer> restrictedSelectJoined() {
        return queries.select(offer).from(ad).join(ad.offer, offer).fetch();
    }

    public List<Long> restrictedCount() {
        return queries.select(ad.offer.count()).from(ad).fetch();
    }

    public List<String> restrictedGroup() {
        return queries.select(ad.offer.text).from(ad).groupBy(ad.offer.text).fetch();
    }

    public List<Ad> restrictedFirst() {
        return java.util.Arrays.asList(queries.selectFrom(ad).leftJoin(ad.offer).fetchJoin().fetchFirst());
    }

    public List<Catalog> listFetch() {
        return queries.selectFrom(catalog).leftJoin(catalog.pages).fetchJoin().fetch();
    }

    public List<Catalog> listFetchPage() {
        return queries.selectFrom(catalog).leftJoin(catalog.pages).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Catalog> listFirst() {
        return java.util.Arrays.asList(queries.selectFrom(catalog).leftJoin(catalog.pages).fetchJoin().fetchFirst());
    }

    public List<Catalog> listIsEmpty() {
        return queries.selectFrom(catalog).where(catalog.pages.isEmpty()).fetch();
    }

    public List<Catalog> listSize() {
        return queries.selectFrom(catalog).where(catalog.pages.size().gt(1)).fetch();
    }

    public List<Catalog> listAny() {
        return queries.selectFrom(catalog).where(catalog.pages.any().title.eq("x")).fetch();
    }

    public List<Catalog> listAnyId() {
        return queries.selectFrom(catalog).where(catalog.pages.any().id.eq(1L)).fetch();
    }

    public List<Catalog> listJoined() {
        return queries.selectFrom(catalog).join(catalog.pages, page).where(page.id.eq(1L)).orderBy(page.title.asc()).fetch();
    }

    public List<Catalog> listJoinedOrderId() {
        return queries.selectFrom(catalog).join(catalog.pages, page).orderBy(page.id.asc()).fetch();
    }

    public List<Page> listSelectJoined() {
        return queries.select(page).from(catalog).join(catalog.pages, page).fetch();
    }

    public List<Board> restrictedListFetch() {
        return queries.selectFrom(board).leftJoin(board.notices).fetchJoin().fetch();
    }

    public List<Board> restrictedListFetchPage() {
        return queries.selectFrom(board).leftJoin(board.notices).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Board> restrictedListFirst() {
        return java.util.Arrays.asList(queries.selectFrom(board).leftJoin(board.notices).fetchJoin().fetchFirst());
    }

    public List<Board> restrictedListIsEmpty() {
        return queries.selectFrom(board).where(board.notices.isEmpty()).fetch();
    }

    public List<Board> restrictedListSize() {
        return queries.selectFrom(board).where(board.notices.size().gt(1)).fetch();
    }

    public List<Board> restrictedListAny() {
        return queries.selectFrom(board).where(board.notices.any().text.eq("x")).fetch();
    }

    public List<Board> restrictedListAnyId() {
        return queries.selectFrom(board).where(board.notices.any().id.eq(1L)).fetch();
    }

    public List<Board> restrictedListJoined() {
        return queries.selectFrom(board).join(board.notices, notice).where(notice.id.eq(1L)).orderBy(notice.text.asc()).fetch();
    }

    public List<Board> restrictedListJoinedOrderId() {
        return queries.selectFrom(board).join(board.notices, notice).orderBy(notice.id.asc()).fetch();
    }

    public List<Notice> restrictedListSelectJoined() {
        return queries.select(notice).from(board).join(board.notices, notice).fetch();
    }

    public List<Display> linkFetch() {
        return queries.selectFrom(display).leftJoin(display.labels).fetchJoin().fetch();
    }

    public List<Display> linkFetchPage() {
        return queries.selectFrom(display).leftJoin(display.labels).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Display> linkFirst() {
        return java.util.Arrays.asList(queries.selectFrom(display).leftJoin(display.labels).fetchJoin().fetchFirst());
    }

    public List<Display> linkIsEmpty() {
        return queries.selectFrom(display).where(display.labels.isEmpty()).fetch();
    }

    public List<Display> linkSize() {
        return queries.selectFrom(display).where(display.labels.size().gt(1)).fetch();
    }

    public List<Display> linkAny() {
        return queries.selectFrom(display).where(display.labels.any().text.eq("x")).fetch();
    }

    public List<Display> linkAnyId() {
        return queries.selectFrom(display).where(display.labels.any().id.eq(1L)).fetch();
    }

    public List<Display> linkJoined() {
        return queries.selectFrom(display).join(display.labels, label).where(label.id.eq(1L)).orderBy(label.text.asc()).fetch();
    }

    public List<Display> linkJoinedOrderId() {
        return queries.selectFrom(display).join(display.labels, label).orderBy(label.id.asc()).fetch();
    }

    public List<Label> linkSelectJoined() {
        return queries.select(label).from(display).join(display.labels, label).fetch();
    }

    public List<Display> valuesFetch() {
        return queries.selectFrom(display).leftJoin(display.notes).fetchJoin().fetch();
    }

    public List<Display> valuesFetchPage() {
        return queries.selectFrom(display).leftJoin(display.notes).fetchJoin().offset(5).limit(10).fetch();
    }

    public List<Display> valuesFirst() {
        return java.util.Arrays.asList(queries.selectFrom(display).leftJoin(display.notes).fetchJoin().fetchFirst());
    }

    public List<Display> valuesIsEmpty() {
        return queries.selectFrom(display).where(display.notes.isEmpty()).fetch();
    }

    public List<Display> valuesSize() {
        return queries.selectFrom(display).where(display.notes.size().gt(1)).fetch();
    }

    public List<Display> valuesAny() {
        return queries.selectFrom(display).where(display.notes.any().eq("x")).fetch();
    }

    public List<Display> valuesContains() {
        return queries.selectFrom(display).where(display.notes.contains("x")).fetch();
    }

    public List<Purchase> twoWays() {
        return queries.selectFrom(purchase).where(purchase.buyer.name.eq("x")).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> twoWaysAndFetch() {
        return queries.selectFrom(purchase).leftJoin(purchase.sentTo).fetchJoin().where(purchase.buyer.name.eq("x")).orderBy(purchase.giftFor.name.asc()).fetch();
    }

    public List<Purchase> furtherOrder() {
        return queries.selectFrom(purchase).orderBy(purchase.buyer.city.name.asc()).fetch();
    }

    public List<Purchase> furtherOrderAndWhere() {
        return queries.selectFrom(purchase).where(purchase.buyer.name.eq("x")).orderBy(purchase.buyer.city.name.asc()).fetch();
    }

    public List<Purchase> furtherWhereAndOrder() {
        return queries.selectFrom(purchase).where(purchase.buyer.city.name.eq("x")).orderBy(purchase.buyer.name.asc()).fetch();
    }

    public List<Purchase> furtherId() {
        return queries.selectFrom(purchase).where(purchase.buyer.city.id.eq(1L)).orderBy(purchase.buyer.city.id.asc()).fetch();
    }

    public List<Page> ownerBetween() {
        return queries.select(page).from(catalogOrder).join(catalogOrder.catalog, catalog).join(catalog.pages, page).fetch();
    }

    public List<com.querydsl.core.Tuple> ownerBetweenAndRoot() {
        return queries.select(catalogOrder, page).from(catalogOrder).join(catalogOrder.catalog, catalog).join(catalog.pages, page).fetch();
    }

    public List<Escalation> unusedBeforeUsed() {
        return queries.selectFrom(escalation).join(escalation.complaint, complaint).join(complaint.refund, refund).join(refund.purchase, purchase).fetch();
    }

    public List<Refund> unusedChain() {
        return queries.selectFrom(refund).join(refund.purchase, purchase).leftJoin(purchase.buyer, buyer).fetch();
    }
}

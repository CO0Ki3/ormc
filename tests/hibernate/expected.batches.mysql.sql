-- Queries.adSpaces
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,m1_0.id,m1_0.name,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = 0) left join maker m1_0 on m1_0.id=o1_0.maker_id where a1_0.id in (?,?,?,?,?,?,?,?,?,?)
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,m1_0.id,m1_0.name,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = 0) left join maker m1_0 on m1_0.id=o1_0.maker_id where a1_0.id=?
select as1_0.id,as1_0.ad_id from ad_space as1_0 where as1_0.id<=?
-- Queries.ads
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.id<=?
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,m1_0.id,m1_0.name,o1_0.text from offer o1_0 left join maker m1_0 on m1_0.id=o1_0.maker_id where o1_0.id in (?,?,?,?,?,?,?,?,?,?) and (o1_0.hidden = 0)
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,m1_0.id,m1_0.name,o1_0.text from offer o1_0 left join maker m1_0 on m1_0.id=o1_0.maker_id where o1_0.id=? and (o1_0.hidden = 0)
-- Queries.adsFetched
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = 0) where a1_0.id<=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- Queries.albums
select a1_0.id from album a1_0 where a1_0.id<=?
select p1_0.album_id,p1_0.name,p1_0.id from photo p1_0 where p1_0.album_id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.album_id,p1_0.name,p1_0.id from photo p1_0 where p1_0.album_id=?
-- Queries.articles
select a1_0.id,a1_0.subject_id,a1_0.title from article a1_0 where a1_0.id<=?
select a1_0.topics_id,a1_1.id,s1_0.id,s1_0.name,a1_1.title from article_topic a1_0 join article a1_1 on a1_1.id=a1_0.articles_id left join maker s1_0 on s1_0.id=a1_1.subject_id where a1_0.topics_id in (?,?,?,?,?,?,?,?,?,?)
select a1_0.topics_id,a1_1.id,s1_0.id,s1_0.name,a1_1.title from article_topic a1_0 join article a1_1 on a1_1.id=a1_0.articles_id left join maker s1_0 on s1_0.id=a1_1.subject_id where a1_0.topics_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select t1_0.articles_id,t1_1.id,t1_1.name from article_topic t1_0 join topic t1_1 on t1_1.id=t1_0.topics_id where t1_0.articles_id in (?,?,?,?,?,?,?,?,?,?)
select t1_0.articles_id,t1_1.id,t1_1.name from article_topic t1_0 join topic t1_1 on t1_1.id=t1_0.topics_id where t1_0.articles_id=?
-- Queries.audits
select a1_0.id from audit a1_0 where a1_0.id<=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select r1_0.audit_id,r1_0.id,r1_0.purchase_id,p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.audit_id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.audit_id,r1_0.id,r1_0.purchase_id,p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.audit_id=?
-- Queries.badgeScans
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id=?
select bs1_0.id,bs1_0.badge_region_id from badge_scan bs1_0 where bs1_0.id<=?
-- Queries.badges
select b1_0.region_id,b1_0.code from badge b1_0 where b1_0.region_id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.badgesFetched
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id<=?
-- Queries.basketItems
select b1_0.id,b1_0.name,i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,p1_0.maker_id,p1_0.name from basket b1_0 left join basket_item i1_0 on b1_0.id=i1_0.basket_id left join product p1_0 on p1_0.id=i1_0.product_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,b1_0.name,i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,p1_0.maker_id,p1_0.name from basket b1_0 left join basket_item i1_0 on b1_0.id=i1_0.basket_id left join product p1_0 on p1_0.id=i1_0.product_id where b1_0.id=?
select bi1_0.id,bi1_0.amount,bi1_0.basket_id,bi1_0.product_id from basket_item bi1_0 where bi1_0.id<=?
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id=?
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id=?
-- Queries.basketItemsFetched
select bi1_0.id,bi1_0.amount,b1_0.id,b1_0.name,bi1_0.product_id from basket_item bi1_0 join basket b1_0 on b1_0.id=bi1_0.basket_id where bi1_0.id<=?
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id=?
select i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,m1_0.id,m1_0.name,p1_0.name from basket_item i1_0 left join product p1_0 on p1_0.id=i1_0.product_id left join maker m1_0 on m1_0.id=p1_0.maker_id where i1_0.basket_id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,m1_0.id,m1_0.name,p1_0.name from basket_item i1_0 left join product p1_0 on p1_0.id=i1_0.product_id left join maker m1_0 on m1_0.id=p1_0.maker_id where i1_0.basket_id=?
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id=?
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id=?
-- Queries.baskets
select b1_0.id,b1_0.name from basket b1_0 where b1_0.id<=?
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id=?
select i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,m1_0.id,m1_0.name,p1_0.name from basket_item i1_0 left join product p1_0 on p1_0.id=i1_0.product_id left join maker m1_0 on m1_0.id=p1_0.maker_id where i1_0.basket_id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,m1_0.id,m1_0.name,p1_0.name from basket_item i1_0 left join product p1_0 on p1_0.id=i1_0.product_id left join maker m1_0 on m1_0.id=p1_0.maker_id where i1_0.basket_id=?
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id=?
-- Queries.basketsFetched
select b1_0.id,i1_0.basket_id,i1_0.id,i1_0.amount,i1_0.product_id,b1_0.name from basket b1_0 join basket_item i1_0 on b1_0.id=i1_0.basket_id where b1_0.id<=?
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id=?
-- Queries.bills
select b1_0.id,b1_0.pay_id from bill b1_0 where b1_0.id<=?
select p1_0.id,p1_0.kind,p1_0.amount,p1_0.number,p1_0.note,t1_0.id,t1_0.name from pay p1_0 left join maker t1_0 on t1_0.id=p1_0.till_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,p1_0.kind,p1_0.amount,p1_0.number,p1_0.note,t1_0.id,t1_0.name from pay p1_0 left join maker t1_0 on t1_0.id=p1_0.till_id where p1_0.id=?
-- Queries.boardUses
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = 0) where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = 0) where b1_0.id=?
select bu1_0.id,bu1_0.board_id from board_use bu1_0 where bu1_0.id<=?
-- Queries.boards
select b1_0.id,b1_0.name from board b1_0 where b1_0.id<=?
select n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from notice n1_0 where n1_0.board_id in (?,?,?,?,?,?,?,?,?,?) and (n1_0.hidden = 0)
select n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from notice n1_0 where n1_0.board_id=? and (n1_0.hidden = 0)
-- Queries.bookings
select b1_0.id,b1_0.hall,b1_0.seat_number from booking b1_0 where b1_0.id<=?
select s1_0.hall,s1_0.number,m1_0.id,m1_0.name,s1_0.name from seat s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where (s1_0.hall,s1_0.number) in ((?,?))
select s1_0.hall,s1_0.number,m1_0.id,m1_0.name,s1_0.name from seat s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where (s1_0.hall,s1_0.number) in ((?,?),(?,?),(?,?),(?,?),(?,?),(?,?),(?,?),(?,?),(?,?),(?,?))
-- Queries.boxes
select b1_0.id,b1_0.shelf_id from box b1_0 where b1_0.id<=?
select s1_0.id,m1_0.id,m1_0.name,s1_0.name from shelf s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where s1_0.id in (?,?,?,?,?)
select s1_0.id,m1_0.id,m1_0.name,s1_0.name from shelf s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where s1_0.id=?
-- Queries.branches
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.id<=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- Queries.buyers
select b1_0.id,b1_0.city_id,b1_0.name from buyer b1_0 where b1_0.id<=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
-- Queries.cards
select c1_0.id,c1_0.member_id,c1_0.number from card c1_0 where c1_0.id<=?
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id=?
-- Queries.cardsFetched
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from card c1_0 join member m1_0 on m1_0.id=c1_0.member_id where c1_0.id<=?
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
-- Queries.cardsOfMembers
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id<=?
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
-- Queries.cashBills
select cb1_0.id,cb1_0.pay_id from cash_bill cb1_0 where cb1_0.id<=?
select cp1_0.id,cp1_0.amount,cp1_0.note,t1_0.id,t1_0.name from pay cp1_0 left join maker t1_0 on t1_0.id=cp1_0.till_id where cp1_0.kind='CashPay' and cp1_0.id in (?,?,?,?,?,?,?,?,?,?)
select cp1_0.id,cp1_0.amount,cp1_0.note,t1_0.id,t1_0.name from pay cp1_0 left join maker t1_0 on t1_0.id=cp1_0.till_id where cp1_0.kind='CashPay' and cp1_0.id=?
-- Queries.cashPays
select cp1_0.id,cp1_0.amount,cp1_0.note,cp1_0.till_id from pay cp1_0 where cp1_0.id<=? and cp1_0.kind='CashPay'
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- Queries.catalogOrders
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from catalog c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join section s1_0 on c1_0.id=s1_0.part_of left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from catalog c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join section s1_0 on c1_0.id=s1_0.part_of left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where c1_0.id=?
select co1_0.id,co1_0.catalog_id from catalog_order co1_0 where co1_0.id<=?
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.title desc,p1_0.id
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id=? order by p1_0.title desc,p1_0.id
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.catalogs
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where c1_0.id<=?
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.title desc,p1_0.id
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id=? order by p1_0.title desc,p1_0.id
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of in (?,?,?,?,?,?,?,?,?,?)
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of=?
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.catalogsFetched
select c1_0.id,c1_0.maker_id,c1_0.name,s1_0.part_of,s1_0.id,s1_0.printer_id,s1_0.title from catalog c1_0 join section s1_0 on c1_0.id=s1_0.part_of where c1_0.id<=?
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select l1_0.section_id,l1_1.id,l1_1.text from section_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.section_id,l1_1.id,l1_1.text from section_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.section_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.title desc,p1_0.id
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id=? order by p1_0.title desc,p1_0.id
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.categories
select c1_0.id,c1_0.name,c1_0.parent_id from category c1_0 where c1_0.id<=?
select c1_0.id,c1_0.name,p1_0.id,p1_0.name,p1_0.parent_id from category c1_0 left join category p1_0 on p1_0.id=c1_0.parent_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c1_0.name,p1_0.id,p1_0.name,p1_0.parent_id from category c1_0 left join category p1_0 on p1_0.id=c1_0.parent_id where c1_0.id=?
-- Queries.change
update purchase p1_0 set total=1 where p1_0.id<=?
-- Queries.clerks
select c1_0.id,c1_0.desk_id,c1_0.name from clerk c1_0 where c1_0.id<=?
select c1_0.id,d1_0.id,c2_0.id,c2_0.desk_id,c2_0.name,d1_0.name,c1_0.name from clerk c1_0 left join desk d1_0 on d1_0.id=c1_0.desk_id left join clerk c2_0 on c2_0.id=d1_0.clerk_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,d1_0.id,c2_0.id,c2_0.desk_id,c2_0.name,d1_0.name,c1_0.name from clerk c1_0 left join desk d1_0 on d1_0.id=c1_0.desk_id left join clerk c2_0 on c2_0.id=d1_0.clerk_id where c1_0.id=?
select d1_0.id,c1_0.id,d2_0.id,d2_0.clerk_id,d2_0.name,c1_0.name,d1_0.name from desk d1_0 left join clerk c1_0 on c1_0.id=d1_0.clerk_id left join desk d2_0 on d2_0.id=c1_0.desk_id where d1_0.id in (?,?,?,?,?,?,?,?,?,?)
select d1_0.id,c1_0.id,d2_0.id,d2_0.clerk_id,d2_0.name,c1_0.name,d1_0.name from desk d1_0 left join clerk c1_0 on c1_0.id=d1_0.clerk_id left join desk d2_0 on d2_0.id=c1_0.desk_id where d1_0.id=?
-- Queries.complaints
select c1_0.id,c1_0.refund_id from complaint c1_0 where c1_0.id<=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select r1_0.id,r1_0.purchase_id,p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.purchase_id,p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id=?
-- Queries.complaintsFetched
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from complaint c1_0 left join refund r1_0 on r1_0.id=c1_0.refund_id left join purchase p1_0 on p1_0.id=r1_0.purchase_id where c1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.couponUses
select c1_0.id,c1_0.flyer_id,c1_0.stamp_id,c1_0.sticker_id,c1_0.voucher_id from coupon c1_0 where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c1_0.flyer_id,c1_0.stamp_id,c1_0.sticker_id,c1_0.voucher_id from coupon c1_0 where c1_0.id=?
select cu1_0.id,cu1_0.coupon_id from coupon_use cu1_0 where cu1_0.id<=?
select f1_0.id,f1_0.text from flyer f1_0 where f1_0.id in (?,?,?,?,?,?,?,?,?,?)
select f1_0.id,f1_0.text from flyer f1_0 where f1_0.id=?
select s1_0.id,s1_0.text from sticker s1_0 where s1_0.id in (?,?,?,?,?,?,?,?,?,?)
select s1_0.id,s1_0.text from sticker s1_0 where s1_0.id=?
select v1_0.id,m1_0.id,m1_0.name,v1_0.text from voucher v1_0 left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id in (?,?,?,?,?,?,?,?,?,?)
select v1_0.id,m1_0.id,m1_0.name,v1_0.text from voucher v1_0 left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id=?
-- Queries.coupons
select c1_0.id,c1_0.flyer_id,c1_0.stamp_id,c1_0.sticker_id,c1_0.voucher_id from coupon c1_0 where c1_0.id<=?
select f1_0.id,f1_0.text from flyer f1_0 where f1_0.id in (?,?,?,?,?,?,?,?,?,?)
select f1_0.id,f1_0.text from flyer f1_0 where f1_0.id=?
select s1_0.id,s1_0.text from sticker s1_0 where s1_0.id in (?,?,?,?,?,?,?,?,?,?)
select s1_0.id,s1_0.text from sticker s1_0 where s1_0.id=?
select v1_0.id,m1_0.id,m1_0.name,v1_0.text from voucher v1_0 left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id in (?,?,?,?,?,?,?,?,?,?)
select v1_0.id,m1_0.id,m1_0.name,v1_0.text from voucher v1_0 left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id=?
-- Queries.courierDeliveries
select cd1_0.id,cd1_1.place,cd1_1.region_id,cd1_0.courier,cd1_0.vehicle_id from courier_delivery cd1_0 join delivery cd1_1 on cd1_0.id=cd1_1.id where cd1_0.id<=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.courierShipments
select cd1_0.id,cd1_1.place,r1_0.id,r1_0.name,cd1_0.courier,v1_0.id,v1_0.name from courier_delivery cd1_0 join delivery cd1_1 on cd1_0.id=cd1_1.id left join region r1_0 on r1_0.id=cd1_1.region_id left join maker v1_0 on v1_0.id=cd1_0.vehicle_id where cd1_0.id in (?,?,?,?,?,?,?,?,?,?)
select cd1_0.id,cd1_1.place,r1_0.id,r1_0.name,cd1_0.courier,v1_0.id,v1_0.name from courier_delivery cd1_0 join delivery cd1_1 on cd1_0.id=cd1_1.id left join region r1_0 on r1_0.id=cd1_1.region_id left join maker v1_0 on v1_0.id=cd1_0.vehicle_id where cd1_0.id=?
select cs1_0.id,cs1_0.delivery_id from courier_shipment cs1_0 where cs1_0.id<=?
-- Queries.crates
select b1_0.crate_id,b1_0.id,b1_0.name from bottle b1_0 where b1_0.crate_id in (?,?,?,?,?)
select b1_0.crate_id,b1_0.id,b1_0.name from bottle b1_0 where b1_0.crate_id=?
select c1_0.id,c1_0.name from crate c1_0 where c1_0.id<=?
-- Queries.criteria
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.deliveries
select d1_0.id,case when d1_1.id is not null then 1 when d1_2.id is not null then 2 when d1_0.id is not null then 0 end,d1_0.place,d1_0.region_id,d1_1.courier,d1_1.vehicle_id,d1_2.door from delivery d1_0 left join courier_delivery d1_1 on d1_0.id=d1_1.id left join pickup_delivery d1_2 on d1_0.id=d1_2.id where d1_0.id<=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.depots
select d1_0.id from depot d1_0 where d1_0.id<=?
select i1_0.target_id,i1_0.id,o1_0.id from transfer i1_0 left join depot o1_0 on o1_0.id=i1_0.origin_id where i1_0.target_id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.target_id,i1_0.id,o1_0.id from transfer i1_0 left join depot o1_0 on o1_0.id=i1_0.origin_id where i1_0.target_id=?
select o1_0.origin_id,o1_0.id,t1_0.id from transfer o1_0 left join depot t1_0 on t1_0.id=o1_0.target_id where o1_0.origin_id in (?,?,?,?,?,?,?,?,?,?)
select o1_0.origin_id,o1_0.id,t1_0.id from transfer o1_0 left join depot t1_0 on t1_0.id=o1_0.target_id where o1_0.origin_id=?
-- Queries.desks
select c1_0.id,d1_0.id,c2_0.id,c2_0.desk_id,c2_0.name,d1_0.name,c1_0.name from clerk c1_0 left join desk d1_0 on d1_0.id=c1_0.desk_id left join clerk c2_0 on c2_0.id=d1_0.clerk_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,d1_0.id,c2_0.id,c2_0.desk_id,c2_0.name,d1_0.name,c1_0.name from clerk c1_0 left join desk d1_0 on d1_0.id=c1_0.desk_id left join clerk c2_0 on c2_0.id=d1_0.clerk_id where c1_0.id=?
select d1_0.id,c1_0.id,d2_0.id,d2_0.clerk_id,d2_0.name,c1_0.name,d1_0.name from desk d1_0 left join clerk c1_0 on c1_0.id=d1_0.clerk_id left join desk d2_0 on d2_0.id=c1_0.desk_id where d1_0.id in (?,?,?,?,?,?,?,?,?,?)
select d1_0.id,c1_0.id,d2_0.id,d2_0.clerk_id,d2_0.name,c1_0.name,d1_0.name from desk d1_0 left join clerk c1_0 on c1_0.id=d1_0.clerk_id left join desk d2_0 on d2_0.id=c1_0.desk_id where d1_0.id=?
select d1_0.id,d1_0.clerk_id,d1_0.name from desk d1_0 where d1_0.id<=?
-- Queries.displaysDistinct
select distinct d1_0.id,b1_0.display_id,b1_1.id,b1_1.text,d1_0.name,b1_0.back_id from display d1_0 left join display_back b1_0 on d1_0.id=b1_0.display_id left join label b1_1 on b1_1.id=b1_0.back_id where d1_0.id<=? order by b1_0.back_id
-- Queries.displaysFetched
select d1_0.id,b1_0.display_id,b1_1.id,b1_1.text,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id left join display_back b1_0 on d1_0.id=b1_0.display_id left join label b1_1 on b1_1.id=b1_0.back_id where d1_0.id<=? order by l1_1.text desc,b1_0.back_id
-- Queries.displaysOrdered
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where d1_0.id<=? order by l1_1.text,l1_1.text desc
-- Queries.entityAndValue
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.escalations
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from complaint c1_0 left join refund r1_0 on r1_0.id=c1_0.refund_id left join purchase p1_0 on p1_0.id=r1_0.purchase_id left join region r2_0 on r2_0.id=r1_0.made_in where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from complaint c1_0 left join refund r1_0 on r1_0.id=c1_0.refund_id left join purchase p1_0 on p1_0.id=r1_0.purchase_id left join region r2_0 on r2_0.id=r1_0.made_in where c1_0.id=?
select e1_0.id,e1_0.complaint_id from escalation e1_0 where e1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.fairs
select f1_0.id from fair f1_0 where f1_0.id<=?
select o1_0.fair_id,o1_1.id,o1_1.hidden,o1_1.leaflet_id,m1_0.id,m1_0.name,o1_1.text from fair_offer o1_0 join offer o1_1 on o1_1.id=o1_0.offers_id left join maker m1_0 on m1_0.id=o1_1.maker_id where o1_0.fair_id in (?,?,?,?,?,?,?,?,?,?) and ( o1_1.hidden = 0)
select o1_0.fair_id,o1_1.id,o1_1.hidden,o1_1.leaflet_id,m1_0.id,m1_0.name,o1_1.text from fair_offer o1_0 join offer o1_1 on o1_1.id=o1_0.offers_id left join maker m1_0 on m1_0.id=o1_1.maker_id where o1_0.fair_id=? and ( o1_1.hidden = 0)
-- Queries.fetched
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.fetchedOrNot
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.fetchedTwice
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,c1_0.id,c1_0.country_id,c1_0.name,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id join city c1_0 on c1_0.id=b1_0.city_id where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.folderLinks
select c1_0.parent_id,c1_0.id,c1_0.name from folder c1_0 where c1_0.parent_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.parent_id,c1_0.id,c1_0.name from folder c1_0 where c1_0.parent_id=?
select f1_0.id,f1_0.name,f1_0.parent_id,c1_0.parent_id,c1_0.id,c1_0.name from folder f1_0 left join folder c1_0 on f1_0.id=c1_0.parent_id where f1_0.id in (?,?,?,?,?,?,?,?,?,?)
select f1_0.id,f1_0.name,f1_0.parent_id,c1_0.parent_id,c1_0.id,c1_0.name from folder f1_0 left join folder c1_0 on f1_0.id=c1_0.parent_id where f1_0.id=?
select fl1_0.id,fl1_0.folder_id from folder_link fl1_0 where fl1_0.id<=?
-- Queries.folders
select c1_0.parent_id,c1_0.id,c1_0.name from folder c1_0 where c1_0.parent_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.parent_id,c1_0.id,c1_0.name from folder c1_0 where c1_0.parent_id=?
select f1_0.id,f1_0.name,f1_0.parent_id from folder f1_0 where f1_0.id<=?
-- Queries.invoiceUses
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id=?
select iu1_0.id,iu1_0.invoice_id from invoice_use iu1_0 where iu1_0.id<=?
-- Queries.invoices
select i1_0.id,i1_0.number from invoice i1_0 where i1_0.id<=?
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from letter l1_0 left join invoice i1_0 on l1_0.id=i1_0.id where l1_0.id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from letter l1_0 left join invoice i1_0 on l1_0.id=i1_0.id where l1_0.id=?
-- Queries.itemsOfBaskets
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id=?
select i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,m1_0.id,m1_0.name,p1_0.name from basket_item i1_0 left join product p1_0 on p1_0.id=i1_0.product_id left join maker m1_0 on m1_0.id=p1_0.maker_id where i1_0.basket_id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.basket_id,i1_0.id,i1_0.amount,p1_0.id,m1_0.id,m1_0.name,p1_0.name from basket_item i1_0 left join product p1_0 on p1_0.id=i1_0.product_id left join maker m1_0 on m1_0.id=p1_0.maker_id where i1_0.basket_id=?
select i1_0.id,i1_0.amount,b1_0.id,b1_0.name,i1_0.product_id from basket b1_0 join basket_item i1_0 on b1_0.id=i1_0.basket_id where b1_0.id<=? and i1_0.id<100
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id=?
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id=?
-- Queries.joined
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where b1_0.name is null and p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.lanyards
select l1_0.id from lanyard l1_0 where l1_0.id<=?
select p1_0.lanyard_id,p1_1.badge_region_id,b1_0.region_id,b1_0.code,r1_0.id,r1_0.name,c1_0.pin_badge_region_id,c1_0.colors from lanyard_pin p1_0 join pin p1_1 on p1_1.badge_region_id=p1_0.pins_badge_region_id left join badge b1_0 on b1_0.region_id=p1_1.badge_region_id left join region r1_0 on r1_0.id=b1_0.region_id left join pin_colors c1_0 on p1_1.badge_region_id=c1_0.pin_badge_region_id where p1_0.lanyard_id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.lanyard_id,p1_1.badge_region_id,b1_0.region_id,b1_0.code,r1_0.id,r1_0.name,c1_0.pin_badge_region_id,c1_0.colors from lanyard_pin p1_0 join pin p1_1 on p1_1.badge_region_id=p1_0.pins_badge_region_id left join badge b1_0 on b1_0.region_id=p1_1.badge_region_id left join region r1_0 on r1_0.id=b1_0.region_id left join pin_colors c1_0 on p1_1.badge_region_id=c1_0.pin_badge_region_id where p1_0.lanyard_id=?
-- Queries.lanyardsFetched
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id=?
select c1_0.pin_badge_region_id,c1_0.colors from pin_colors c1_0 where c1_0.pin_badge_region_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.pin_badge_region_id,c1_0.colors from pin_colors c1_0 where c1_0.pin_badge_region_id=?
select l1_0.id,p1_0.lanyard_id,p1_1.badge_region_id from lanyard l1_0 join lanyard_pin p1_0 on l1_0.id=p1_0.lanyard_id join pin p1_1 on p1_1.badge_region_id=p1_0.pins_badge_region_id where l1_0.id<=?
-- Queries.leaflets
select l1_0.id from leaflet l1_0 where l1_0.id<=?
select o1_0.leaflet_id,o1_0.id,o1_0.hidden,m1_0.id,m1_0.name,o1_0.text from offer o1_0 left join maker m1_0 on m1_0.id=o1_0.maker_id where o1_0.leaflet_id in (?,?,?,?,?,?,?,?,?,?) and (o1_0.hidden = 0)
select o1_0.leaflet_id,o1_0.id,o1_0.hidden,m1_0.id,m1_0.name,o1_0.text from offer o1_0 left join maker m1_0 on m1_0.id=o1_0.maker_id where o1_0.leaflet_id=? and (o1_0.hidden = 0)
-- Queries.letters
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id=?
select l1_0.id,l1_0.text from letter l1_0 where l1_0.id<=?
-- Queries.lockers
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.id<=?
-- Queries.members
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from card c1_0 left join member m1_0 on m1_0.id=c1_0.member_id where c1_0.member_id=?
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select m1_0.id,m1_0.name from member m1_0 where m1_0.id<=?
-- Queries.membersFetched
select m1_0.id,c1_0.id,c1_0.number,l1_0.id,l1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id left join locker l1_0 on m1_0.id=l1_0.member_id where m1_0.id<=?
-- Queries.membersOfCards
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from card c1_0 join member m1_0 on m1_0.id=c1_0.member_id where c1_0.id<=?
-- Queries.neighbors
select f1_0.neighbor_id,f1_1.id,b1_0.id,b1_0.best_id from neighbor_neighbor f1_0 join neighbor f1_1 on f1_1.id=f1_0.friends_id left join neighbor b1_0 on b1_0.id=f1_1.best_id where f1_0.neighbor_id in (?,?,?,?,?,?,?,?,?,?)
select f1_0.neighbor_id,f1_1.id,b1_0.id,b1_0.best_id from neighbor_neighbor f1_0 join neighbor f1_1 on f1_1.id=f1_0.friends_id left join neighbor b1_0 on b1_0.id=f1_1.best_id where f1_0.neighbor_id=?
select n1_0.id,b1_0.id,b1_0.best_id,f1_0.neighbor_id,f1_1.id,f2_0.neighbor_id,f2_1.id,b3_0.id,b3_0.best_id from neighbor n1_0 left join neighbor b1_0 on b1_0.id=n1_0.best_id left join neighbor_neighbor f1_0 on b1_0.id=f1_0.neighbor_id left join neighbor f1_1 on f1_1.id=f1_0.friends_id left join neighbor_neighbor f2_0 on n1_0.id=f2_0.neighbor_id left join neighbor f2_1 on f2_1.id=f2_0.friends_id left join neighbor b3_0 on b3_0.id=f2_1.best_id where n1_0.id in (?,?,?,?,?,?,?,?,?,?)
select n1_0.id,b1_0.id,b1_0.best_id,f1_0.neighbor_id,f1_1.id,f2_0.neighbor_id,f2_1.id,b3_0.id,b3_0.best_id from neighbor n1_0 left join neighbor b1_0 on b1_0.id=n1_0.best_id left join neighbor_neighbor f1_0 on b1_0.id=f1_0.neighbor_id left join neighbor f1_1 on f1_1.id=f1_0.friends_id left join neighbor_neighbor f2_0 on n1_0.id=f2_0.neighbor_id left join neighbor f2_1 on f2_1.id=f2_0.friends_id left join neighbor b3_0 on b3_0.id=f2_1.best_id where n1_0.id=?
select n1_0.id,n1_0.best_id from neighbor n1_0 where n1_0.id<=?
-- Queries.offers
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from offer o1_0 where (o1_0.hidden = 0) and o1_0.id<=?
-- Queries.onlyValues
select p1_0.buyer_id from purchase p1_0 where p1_0.id<=?
-- Queries.pagesFetched
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id<=? order by c1_0.name,p1_0.title desc,p1_0.id
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of in (?,?,?,?,?,?,?,?,?,?)
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of=?
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.pagesJoined
select distinct c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title is null and c1_0.id<=?
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.title desc,p1_0.id
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id=? order by p1_0.title desc,p1_0.id
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of in (?,?,?,?,?,?,?,?,?,?)
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of=?
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.pagesOfCatalogs
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.title desc,p1_0.id
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id=? order by p1_0.title desc,p1_0.id
select p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id<=?
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of in (?,?,?,?,?,?,?,?,?,?)
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of=?
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.pagesOfQueryDsl
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.page_id,l1_1.id,l1_1.text from page_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.page_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.title desc,p1_0.id
select p1_0.catalog_id,p1_0.id,p2_0.id,p2_0.name,p1_0.title from page p1_0 left join maker p2_0 on p2_0.id=p1_0.printer_id where p1_0.catalog_id=? order by p1_0.title desc,p1_0.id
select p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id<=?
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of in (?,?,?,?,?,?,?,?,?,?)
select s1_0.part_of,s1_0.id,l1_0.section_id,l1_1.id,l1_1.text,p1_0.id,p1_0.name,s1_0.title from section s1_0 left join section_label l1_0 on s1_0.id=l1_0.section_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker p1_0 on p1_0.id=s1_0.printer_id where s1_0.part_of=?
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.catalog_id,w1_0.words from catalog_words w1_0 where w1_0.catalog_id=?
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id in (?,?,?,?,?,?,?,?,?,?)
select w1_0.section_id,w1_0.words from section_words w1_0 where w1_0.section_id=?
-- Queries.pathAndPurchase
select b1_0.id,b1_0.city_id,b1_0.name,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.pays
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.id,p1_0.kind,p1_0.amount,p1_0.number,p1_0.note,p1_0.till_id from pay p1_0 where p1_0.id<=?
-- Queries.penCases
select p1_0.pen_case_id,p1_0.id,p1_0.color from pen p1_0 where p1_0.pen_case_id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.id
select p1_0.pen_case_id,p1_0.id,p1_0.color from pen p1_0 where p1_0.pen_case_id=? order by p1_0.id
select pc1_0.id from pen_case pc1_0 where pc1_0.id<=?
-- Queries.penCasesFetched
select pc1_0.id,p1_0.pen_case_id,p1_0.id,p1_0.color from pen_case pc1_0 join pen p1_0 on pc1_0.id=p1_0.pen_case_id where pc1_0.id<=? order by p1_0.id
-- Queries.pens
select p1_0.id,p1_0.color,p1_0.pen_case_id from pen p1_0 where p1_0.id<=?
select pc1_0.id,p1_0.pen_case_id,p1_0.id,p1_0.color from pen_case pc1_0 left join pen p1_0 on pc1_0.id=p1_0.pen_case_id where pc1_0.id in (?,?,?,?,?,?,?,?,?,?) order by p1_0.id
select pc1_0.id,p1_0.pen_case_id,p1_0.id,p1_0.color from pen_case pc1_0 left join pen p1_0 on pc1_0.id=p1_0.pen_case_id where pc1_0.id=? order by p1_0.id
-- Queries.pinUses
select p1_0.badge_region_id,b1_0.region_id,b1_0.code,r1_0.id,r1_0.name,c1_0.pin_badge_region_id,c1_0.colors from pin p1_0 join badge b1_0 on b1_0.region_id=p1_0.badge_region_id join region r1_0 on r1_0.id=b1_0.region_id left join pin_colors c1_0 on p1_0.badge_region_id=c1_0.pin_badge_region_id where p1_0.badge_region_id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.badge_region_id,b1_0.region_id,b1_0.code,r1_0.id,r1_0.name,c1_0.pin_badge_region_id,c1_0.colors from pin p1_0 join badge b1_0 on b1_0.region_id=p1_0.badge_region_id join region r1_0 on r1_0.id=b1_0.region_id left join pin_colors c1_0 on p1_0.badge_region_id=c1_0.pin_badge_region_id where p1_0.badge_region_id=?
select pu1_0.id,pu1_0.pin_badge_region_id from pin_use pu1_0 where pu1_0.id<=?
-- Queries.pins
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.region_id,b1_0.code,r1_0.id,r1_0.name from badge b1_0 join region r1_0 on r1_0.id=b1_0.region_id where b1_0.region_id=?
select c1_0.pin_badge_region_id,c1_0.colors from pin_colors c1_0 where c1_0.pin_badge_region_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.pin_badge_region_id,c1_0.colors from pin_colors c1_0 where c1_0.pin_badge_region_id=?
select p1_0.badge_region_id from pin p1_0 where p1_0.badge_region_id<=?
-- Queries.playlists
select p1_0.id from playlist p1_0 where p1_0.id<=?
select s1_0.playlist_id,s1_0.songs_order,s1_1.id,s1_1.text from playlist_label s1_0 join label s1_1 on s1_1.id=s1_0.songs_id where s1_0.playlist_id in (?,?,?,?,?,?,?,?,?,?)
select s1_0.playlist_id,s1_0.songs_order,s1_1.id,s1_1.text from playlist_label s1_0 join label s1_1 on s1_1.id=s1_0.songs_id where s1_0.playlist_id=?
-- Queries.posterOrders
select l1_0.poster_id,l1_1.id,l1_1.text from poster_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.poster_id in (?,?,?,?,?,?,?,?,?,?) order by l1_0.labels_id desc
select l1_0.poster_id,l1_1.id,l1_1.text from poster_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.poster_id=? order by l1_0.labels_id desc
select p1_0.id,n1_0.poster_id,n1_0.notes from poster p1_0 left join poster_notes n1_0 on p1_0.id=n1_0.poster_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?) order by n1_0.notes
select p1_0.id,n1_0.poster_id,n1_0.notes from poster p1_0 left join poster_notes n1_0 on p1_0.id=n1_0.poster_id where p1_0.id=? order by n1_0.notes
select po1_0.id,po1_0.poster_id from poster_order po1_0 where po1_0.id<=?
-- Queries.posters
select l1_0.poster_id,l1_1.id,l1_1.text from poster_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.poster_id in (?,?,?,?,?,?,?,?,?,?) order by l1_0.labels_id desc
select l1_0.poster_id,l1_1.id,l1_1.text from poster_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.poster_id=? order by l1_0.labels_id desc
select n1_0.poster_id,n1_0.notes from poster_notes n1_0 where n1_0.poster_id in (?,?,?,?,?,?,?,?,?,?) order by n1_0.notes
select n1_0.poster_id,n1_0.notes from poster_notes n1_0 where n1_0.poster_id=? order by n1_0.notes
select p1_0.id from poster p1_0 where p1_0.id<=?
-- Queries.products
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.product_id,c1_0.colors from product_colors c1_0 where c1_0.product_id=?
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.product_id,l1_1.id,l1_1.text from product_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.product_id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.id,p1_0.maker_id,p1_0.name from product p1_0 where p1_0.id<=?
-- Queries.purchases
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.purchasesAndBuyers
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,b1_0.id,b1_0.city_id,b1_0.name from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.racks
select c1_0.rack_id,c1_0.id,c1_0.name from coat c1_0 where c1_0.rack_id in (select r1_0.id from rack r1_0 where r1_0.id<=?)
select c1_0.rack_id,c1_0.id,c1_0.name from coat c1_0 where c1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id<=?
-- Queries.racksJoined
select c1_0.rack_id,c1_0.id,c1_0.name from coat c1_0 where c1_0.rack_id=?
select c2_0.rack_id,c2_0.id,c2_0.name from coat c2_0 where c2_0.rack_id in (select r1_0.id from rack r1_0 join coat c1_0 on r1_0.id=c1_0.rack_id where c1_0.name is null and r1_0.id<=?)
select r1_0.id,r1_0.name from rack r1_0 join coat c1_0 on r1_0.id=c1_0.rack_id where c1_0.name is null and r1_0.id<=? order by r1_0.name
-- Queries.receiptCopies
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from card c1_0 left join member m1_0 on m1_0.id=c1_0.member_id where c1_0.member_id=?
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select r1_0.id,v1_0.id,m1_0.id,m1_0.name from receipt r1_0 left join visit v1_0 on v1_0.id=r1_0.visit_id left join member m1_0 on m1_0.id=v1_0.member_id where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,v1_0.id,m1_0.id,m1_0.name from receipt r1_0 left join visit v1_0 on v1_0.id=r1_0.visit_id left join member m1_0 on m1_0.id=v1_0.member_id where r1_0.id=?
select rc1_0.id,rc1_0.receipt_id from receipt_copy rc1_0 where rc1_0.id<=?
-- Queries.receipts
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select r1_0.id,r1_0.visit_id from receipt r1_0 where r1_0.id<=?
select v1_0.id,m1_0.id,c1_0.id,c1_0.number,m1_0.name from visit v1_0 left join member m1_0 on m1_0.id=v1_0.member_id left join card c1_0 on m1_0.id=c1_0.member_id where v1_0.id in (?,?,?,?,?,?,?,?,?,?)
select v1_0.id,m1_0.id,c1_0.id,c1_0.number,m1_0.name from visit v1_0 left join member m1_0 on m1_0.id=v1_0.member_id left join card c1_0 on m1_0.id=c1_0.member_id where v1_0.id=?
-- Queries.refunds
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,c1_0.id,c1_0.country_id,c1_0.name,b1_0.name,gf1_0.id,c3_0.id,c3_0.country_id,c3_0.name,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join city c3_0 on c3_0.id=gf1_0.city_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,b1_0.id,c1_0.id,c1_0.country_id,c1_0.name,b1_0.name,gf1_0.id,c3_0.id,c3_0.country_id,c3_0.name,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join city c3_0 on c3_0.id=gf1_0.city_id where p1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.id<=?
-- Queries.refundsFetched
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id<=?
-- Queries.refundsOfCriteria
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,c1_0.id,c1_0.country_id,c1_0.name,b1_0.name,gf1_0.id,c3_0.id,c3_0.country_id,c3_0.name,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join city c3_0 on c3_0.id=gf1_0.city_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,b1_0.id,c1_0.id,c1_0.country_id,c1_0.name,b1_0.name,gf1_0.id,c3_0.id,c3_0.country_id,c3_0.name,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join city c3_0 on c3_0.id=gf1_0.city_id where p1_0.id=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id<=?
-- Queries.refundsOfQueryDsl
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id<=?
-- Queries.routes
select p1_0.paid_on,p1_0.id,p1_0.kind,p1_0.amount,p1_0.number,p1_0.note,t1_0.id,t1_0.name from pay p1_0 left join maker t1_0 on t1_0.id=p1_0.till_id where p1_0.paid_on in (?,?,?,?,?,?,?,?,?,?)
select p1_0.paid_on,p1_0.id,p1_0.kind,p1_0.amount,p1_0.number,p1_0.note,t1_0.id,t1_0.name from pay p1_0 left join maker t1_0 on t1_0.id=p1_0.till_id where p1_0.paid_on=?
select r1_0.id from route r1_0 where r1_0.id<=?
select s1_0.route_id,s1_1.id,case when s1_2.id is not null then 1 when s1_3.id is not null then 2 when s1_1.id is not null then 0 end,s1_1.place,r1_0.id,r1_0.name,s1_2.courier,v1_0.id,v1_0.name,s1_3.door from route_delivery s1_0 join delivery s1_1 on s1_1.id=s1_0.stops_id left join courier_delivery s1_2 on s1_1.id=s1_2.id left join pickup_delivery s1_3 on s1_1.id=s1_3.id left join region r1_0 on r1_0.id=s1_1.region_id left join maker v1_0 on v1_0.id=s1_2.vehicle_id where s1_0.route_id in (?,?,?,?,?,?,?,?,?,?)
select s1_0.route_id,s1_1.id,case when s1_2.id is not null then 1 when s1_3.id is not null then 2 when s1_1.id is not null then 0 end,s1_1.place,r1_0.id,r1_0.name,s1_2.courier,v1_0.id,v1_0.name,s1_3.door from route_delivery s1_0 join delivery s1_1 on s1_1.id=s1_0.stops_id left join courier_delivery s1_2 on s1_1.id=s1_2.id left join pickup_delivery s1_3 on s1_1.id=s1_3.id left join region r1_0 on r1_0.id=s1_1.region_id left join maker v1_0 on v1_0.id=s1_2.vehicle_id where s1_0.route_id=?
-- Queries.safeUses
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id in (?,?,?,?,?,?,?,?,?,?)
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id=?
select su1_0.id,su1_0.safe_id from safe_use su1_0 where su1_0.id<=?
-- Queries.safes
select s1_0.id,s1_0.name from safe s1_0 where s1_0.id<=?
select sk1_0.id,sk1_0.safe_id,sk1_0.shape from safe_key sk1_0 where sk1_0.safe_id=?
-- Queries.scanChecks
select c1_0.id,c1_0.code,c1_0.name from coded c1_0 where c1_0.code=?
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id in (?,?,?,?,?,?,?,?,?,?)
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id=?
select sc1_0.id,sc1_0.scan_id from scan_check sc1_0 where sc1_0.id<=?
-- Queries.scans
select c1_0.id,c1_0.code,c1_0.name from coded c1_0 where c1_0.code=?
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.id<=?
-- Queries.seats
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select s1_0.hall,s1_0.number,s1_0.maker_id,s1_0.name from seat s1_0 where s1_0.maker_id<=?
-- Queries.selectedPath
select b1_0.id,b1_0.city_id,b1_0.name from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
-- Queries.shipments
select d1_0.id,case when d1_1.id is not null then 1 when d1_2.id is not null then 2 when d1_0.id is not null then 0 end,d1_0.place,r1_0.id,r1_0.name,d1_1.courier,v1_0.id,v1_0.name,d1_2.door from delivery d1_0 left join courier_delivery d1_1 on d1_0.id=d1_1.id left join pickup_delivery d1_2 on d1_0.id=d1_2.id left join region r1_0 on r1_0.id=d1_0.region_id left join maker v1_0 on v1_0.id=d1_1.vehicle_id where d1_0.id in (?,?,?,?,?,?,?,?,?,?)
select d1_0.id,case when d1_1.id is not null then 1 when d1_2.id is not null then 2 when d1_0.id is not null then 0 end,d1_0.place,r1_0.id,r1_0.name,d1_1.courier,v1_0.id,v1_0.name,d1_2.door from delivery d1_0 left join courier_delivery d1_1 on d1_0.id=d1_1.id left join pickup_delivery d1_2 on d1_0.id=d1_2.id left join region r1_0 on r1_0.id=d1_0.region_id left join maker v1_0 on v1_0.id=d1_1.vehicle_id where d1_0.id=?
select s1_0.id,s1_0.delivery_id from shipment s1_0 where s1_0.id<=?
-- Queries.signs
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.id=?
select s1_0.id,s1_0.branch_id from sign s1_0 where s1_0.id<=?
-- Queries.sql
select * from purchase where id <= ?
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- Queries.stocks
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.id,c1_0.product_id,c1_0.colors,l1_0.product_id,l1_1.id,l1_1.text,m1_0.id,m1_0.name,p1_0.name from product p1_0 left join product_colors c1_0 on p1_0.id=c1_0.product_id left join product_label l1_0 on p1_0.id=l1_0.product_id left join label l1_1 on l1_1.id=l1_0.labels_id left join maker m1_0 on m1_0.id=p1_0.maker_id where p1_0.id=?
select s1_0.id,s1_0.product_id from stock s1_0 where s1_0.id<=?
-- Queries.ticketUses
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select s1_0.id,m1_0.id,m1_0.name,s1_0.name from shelf s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where s1_0.id in (?,?,?,?,?)
select s1_0.id,m1_0.id,m1_0.name,s1_0.name from shelf s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where s1_0.id=?
select t1_0.id,t1_0.by_id,t1_0.label_id,l1_0.id,l1_0.text,r1_0.id,r1_0.name,t1_0.shelf_id from ticket t1_0 left join label l1_0 on l1_0.id=t1_0.label_id left join region r1_0 on r1_0.id=t1_0.region_id where t1_0.id in (?,?,?,?,?,?,?,?,?,?)
select t1_0.id,t1_0.by_id,t1_0.label_id,l1_0.id,l1_0.text,r1_0.id,r1_0.name,t1_0.shelf_id from ticket t1_0 left join label l1_0 on l1_0.id=t1_0.label_id left join region r1_0 on r1_0.id=t1_0.region_id where t1_0.id=?
select tu1_0.id,tu1_0.ticket_id from ticket_use tu1_0 where tu1_0.id<=?
-- Queries.tickets
select l1_0.id,l1_0.text from label l1_0 where l1_0.id in (?,?,?,?,?,?,?,?,?,?)
select l1_0.id,l1_0.text from label l1_0 where l1_0.id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
select s1_0.id,m1_0.id,m1_0.name,s1_0.name from shelf s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where s1_0.id in (?,?,?,?,?)
select s1_0.id,m1_0.id,m1_0.name,s1_0.name from shelf s1_0 left join maker m1_0 on m1_0.id=s1_0.maker_id where s1_0.id=?
select t1_0.id,t1_0.by_id,t1_0.label_id,t1_0.region_id,t1_0.shelf_id from ticket t1_0 where t1_0.id<=?
-- Queries.ticketsFetched
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
select t1_0.id,b1_0.id,b1_0.name,t1_0.label_id,l1_0.id,l1_0.text,t1_0.region_id,t1_0.shelf_id,s1_0.id,s1_0.maker_id,s1_0.name from ticket t1_0 left join label l1_0 on l1_0.id=t1_0.label_id left join shelf s1_0 on s1_0.id=t1_0.shelf_id left join maker b1_0 on b1_0.id=t1_0.by_id where t1_0.id<=?
-- Queries.topics
select a1_0.topics_id,a1_1.id,s1_0.id,s1_0.name,a1_1.title from article_topic a1_0 join article a1_1 on a1_1.id=a1_0.articles_id left join maker s1_0 on s1_0.id=a1_1.subject_id where a1_0.topics_id in (?,?,?,?,?,?,?,?,?,?)
select a1_0.topics_id,a1_1.id,s1_0.id,s1_0.name,a1_1.title from article_topic a1_0 join article a1_1 on a1_1.id=a1_0.articles_id left join maker s1_0 on s1_0.id=a1_1.subject_id where a1_0.topics_id=?
select t1_0.articles_id,t1_1.id,t1_1.name from article_topic t1_0 join topic t1_1 on t1_1.id=t1_0.topics_id where t1_0.articles_id in (?,?,?,?,?,?,?,?,?,?)
select t1_0.articles_id,t1_1.id,t1_1.name from article_topic t1_0 join topic t1_1 on t1_1.id=t1_0.topics_id where t1_0.articles_id=?
select t1_0.id,t1_0.name from topic t1_0 where t1_0.id<=?
-- Queries.transfers
select d1_0.id,i1_0.target_id,i1_0.id,o1_0.id,o2_0.origin_id,o2_0.id,t1_0.id from depot d1_0 left join transfer i1_0 on d1_0.id=i1_0.target_id left join depot o1_0 on o1_0.id=i1_0.origin_id left join transfer o2_0 on d1_0.id=o2_0.origin_id left join depot t1_0 on t1_0.id=o2_0.target_id where d1_0.id in (?,?,?,?,?,?,?,?,?,?)
select d1_0.id,i1_0.target_id,i1_0.id,o1_0.id,o2_0.origin_id,o2_0.id,t1_0.id from depot d1_0 left join transfer i1_0 on d1_0.id=i1_0.target_id left join depot o1_0 on o1_0.id=i1_0.origin_id left join transfer o2_0 on d1_0.id=o2_0.origin_id left join depot t1_0 on t1_0.id=o2_0.target_id where d1_0.id=?
select i1_0.target_id,i1_0.id,o1_0.id from transfer i1_0 left join depot o1_0 on o1_0.id=i1_0.origin_id where i1_0.target_id in (?,?,?,?,?,?,?,?,?,?)
select i1_0.target_id,i1_0.id,o1_0.id from transfer i1_0 left join depot o1_0 on o1_0.id=i1_0.origin_id where i1_0.target_id=?
select o1_0.origin_id,o1_0.id,t1_0.id from transfer o1_0 left join depot t1_0 on t1_0.id=o1_0.target_id where o1_0.origin_id in (?,?,?,?,?,?,?,?,?,?)
select o1_0.origin_id,o1_0.id,t1_0.id from transfer o1_0 left join depot t1_0 on t1_0.id=o1_0.target_id where o1_0.origin_id=?
select t1_0.id,t1_0.origin_id,t1_0.target_id from transfer t1_0 where t1_0.id<=?
-- Queries.vehicleUses
select v1_0.id,v1_0.dtype,r1_0.id,r1_0.name,m1_0.id,m1_0.name,v1_0.volume from vehicle v1_0 left join region r1_0 on r1_0.id=v1_0.region_id left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id in (?,?,?,?,?,?,?,?,?,?)
select v1_0.id,v1_0.dtype,r1_0.id,r1_0.name,m1_0.id,m1_0.name,v1_0.volume from vehicle v1_0 left join region r1_0 on r1_0.id=v1_0.region_id left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id=?
select vu1_0.id,vu1_0.vehicle_id from vehicle_use vu1_0 where vu1_0.id<=?
-- Queries.vehicles
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
select v1_0.id,v1_0.dtype,v1_0.region_id,v1_0.maker_id,v1_0.volume from vehicle v1_0 where v1_0.id<=?
-- Queries.vendorInfos
select p1_0.info_vendor_id,p1_0.id,p1_0.number from vendor_phone p1_0 where p1_0.info_vendor_id in (?,?,?,?,?,?,?,?,?,?)
select p1_0.info_vendor_id,p1_0.id,p1_0.number from vendor_phone p1_0 where p1_0.info_vendor_id=?
select vi1_0.vendor_id,vi1_0.text from vendor_info vi1_0 where vi1_0.vendor_id<=?
-- Queries.vendors
select v1_0.id,v1_0.name from vendor v1_0 where v1_0.id<=?
select vi1_0.vendor_id,vi1_0.text,p1_0.info_vendor_id,p1_0.id,p1_0.number from vendor_info vi1_0 left join vendor_phone p1_0 on vi1_0.vendor_id=p1_0.info_vendor_id where vi1_0.vendor_id in (?,?,?,?,?,?,?,?,?,?)
select vi1_0.vendor_id,vi1_0.text,p1_0.info_vendor_id,p1_0.id,p1_0.number from vendor_info vi1_0 left join vendor_phone p1_0 on vi1_0.vendor_id=p1_0.info_vendor_id where vi1_0.vendor_id=?
-- Queries.visits
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id in (?,?,?,?,?,?,?,?,?,?)
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id=?
select v1_0.id,v1_0.member_id from visit v1_0 where v1_0.id<=?
-- Queries.visitsFetched
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select v1_0.id,m1_0.id,c1_0.id,c1_0.number,m1_0.name from visit v1_0 join member m1_0 on m1_0.id=v1_0.member_id left join card c1_0 on m1_0.id=c1_0.member_id where v1_0.id<=?
-- StickerQueries.coupons
select c1_0.id,c1_0.flyer_id,c1_0.stamp_id,s1_0.id,s1_0.text,c1_0.voucher_id from coupon c1_0 join sticker s1_0 on s1_0.id=c1_0.sticker_id where c1_0.id<=?
select f1_0.id,f1_0.text from flyer f1_0 where f1_0.id in (?,?,?,?,?,?,?,?,?,?)
select f1_0.id,f1_0.text from flyer f1_0 where f1_0.id=?
select v1_0.id,m1_0.id,m1_0.name,v1_0.text from voucher v1_0 left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id in (?,?,?,?,?,?,?,?,?,?)
select v1_0.id,m1_0.id,m1_0.name,v1_0.text from voucher v1_0 left join maker m1_0 on m1_0.id=v1_0.maker_id where v1_0.id=?
-- PurchaseRepository.countByIdLessThanEqual
select count(p1_0.id) from purchase p1_0 where p1_0.id<=?
-- PurchaseRepository.countGraphByIdLessThanEqual
select count(p1_0.id) from purchase p1_0 where p1_0.id<=?
-- PurchaseRepository.deleteByIdLessThanEqual
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.existsByIdLessThanEqual
select p1_0.id from purchase p1_0 where p1_0.id<=? limit ?
-- PurchaseRepository.findByBuyerCityNameIsNullAndIdLessThanEqual
select p1_0.id,b2_0.id,b2_0.city_id,b2_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id left join buyer b2_0 on b2_0.id=p1_0.buyer_id where c1_0.name is null and p1_0.id<=?
-- PurchaseRepository.findByBuyerIdLessThanEqual
select p1_0.id,b2_0.id,b2_0.city_id,b2_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer b2_0 on b2_0.id=p1_0.buyer_id where b1_0.id<=?
-- PurchaseRepository.findByBuyerIsNotNullAndIdLessThanEqual
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.buyer_id is not null and p1_0.id<=?
-- PurchaseRepository.findByBuyerIsNotNullAndIdLessThanEqualOrderByBuyerNameAsc
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where b1_0.id is not null and p1_0.id<=? order by b1_0.name
-- PurchaseRepository.findByBuyerNameIsNullAndIdLessThanEqual
select p1_0.id,b2_0.id,b2_0.city_id,b2_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer b2_0 on b2_0.id=p1_0.buyer_id where b1_0.name is null and p1_0.id<=?
-- PurchaseRepository.findByBuyerNameIsNullAndIdLessThanEqualOrderByBuyerNameAsc
select p1_0.id,b2_0.id,b2_0.city_id,b2_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer b2_0 on b2_0.id=p1_0.buyer_id where b1_0.name is null and p1_0.id<=? order by b1_0.name
-- PurchaseRepository.findByIdLessThanEqual
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.findByIdLessThanEqualOrderByBuyerCityNameAsc
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id where p1_0.id<=? order by c1_0.name
-- PurchaseRepository.findByIdLessThanEqualOrderByBuyerIdAsc
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=? order by b1_0.id
-- PurchaseRepository.findByIdLessThanEqualOrderByBuyerNameAsc
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=? order by b1_0.name
-- PurchaseRepository.findByIdLessThanEqualOrderByGiftForNameAsc
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=? order by gf1_0.name
-- PurchaseRepository.findDeepGraphByIdLessThanEqual
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c1_0.name,r1_0.id,r1_0.name from country c1_0 left join region r1_0 on r1_0.id=c1_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,c1_0.id,c1_0.country_id,c1_0.name,b1_0.name,gf1_0.id,c3_0.id,c3_0.country_id,c3_0.name,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join city c3_0 on c3_0.id=gf1_0.city_id where p1_0.id<=?
-- PurchaseRepository.findGraphByIdLessThanEqual
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,st1_0.id,st1_0.country_id,st1_0.name,p1_0.total from purchase p1_0 left join city st1_0 on st1_0.id=p1_0.sent_to_id where p1_0.id<=?
-- PurchaseRepository.findGraphOfOneByIdLessThanEqual
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.findLoadGraphByIdLessThanEqual
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.findPageByIdLessThanEqual
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select count(p1_0.id) from purchase p1_0 where p1_0.id<=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=? limit ?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=? limit ?,?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.graphAndFetch
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where b1_0.name is null and p1_0.id<=?
-- PurchaseRepository.graphAndInnerJoinForOrder
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=? order by b1_0.name
-- PurchaseRepository.graphAndJoin
select p1_0.id,b2_0.id,b2_0.city_id,b2_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer b2_0 on b2_0.id=p1_0.buyer_id where b1_0.name is null and p1_0.id<=? order by b1_0.id
-- PurchaseRepository.graphAndJoinForOrder
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=? order by b1_0.name
-- PurchaseRepository.graphAndJoinSelectedFirst
select b1_0.name,p1_0.id,b1_0.id,b1_0.city_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphAndJoinWithCondition
select p1_0.id,b2_0.id,b2_0.city_id,b2_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id and b1_0.name is null left join buyer b2_0 on b2_0.id=p1_0.buyer_id where p1_0.id<=? order by b1_0.name
-- PurchaseRepository.graphAndKey
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.buyer_id<=? and p1_0.buyer_id is not null
-- PurchaseRepository.graphAndPath
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where b1_0.name is null and p1_0.id<=?
-- PurchaseRepository.graphAndSelectedJoin
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphAndUnusedJoin
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphAndUnusedLeftJoin
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphBeyondFetch
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphOfEntityAndValue
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphOfPage
select count(p1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null and p1_0.id<=?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id where gf1_0.name is null and p1_0.id<=?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id where gf1_0.name is null and p1_0.id<=? limit ?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join buyer b1_0 on b1_0.id=p1_0.buyer_id where gf1_0.name is null and p1_0.id<=? limit ?,?
-- PurchaseRepository.graphOfPath
select b1_0.id,b1_0.city_id,b1_0.name from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphOfQuery
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
-- PurchaseRepository.graphOfTwo
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id<=? order by p1_0.total
-- PurchaseRepository.graphOfValues
select p1_0.id,p1_0.total from purchase p1_0 where p1_0.id<=?
-- PurchaseRepository.lines
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.loadGraphOfQuery
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id in (?,?,?,?,?,?,?,?,?,?)
select c1_0.id,c2_0.id,c2_0.name,r1_0.id,r1_0.name,c1_0.name from city c1_0 left join country c2_0 on c2_0.id=c1_0.country_id left join region r1_0 on r1_0.id=c2_0.region_id where c1_0.id=?
select p1_0.id,b1_0.id,b1_0.city_id,b1_0.name,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id where p1_0.id<=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.sql
select * from purchase where id <= ?
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id in (?,?,?,?,?,?,?,?,?,?)
select b1_0.id,c1_0.id,c2_0.id,c2_0.name,c2_0.region_id,c1_0.name,b1_0.name from buyer b1_0 left join city c1_0 on c1_0.id=b1_0.city_id left join country c2_0 on c2_0.id=c1_0.country_id where b1_0.id=?
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (?,?,?,?,?,?,?,?,?,?)
select r1_0.id,r1_0.name from region r1_0 where r1_0.id=?
-- PurchaseRepository.totals
select p1_0.id,p1_0.total from purchase p1_0 where p1_0.id<=?
-- VisitRepository.findByIdLessThanEqual
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from card c1_0 left join member m1_0 on m1_0.id=c1_0.member_id where c1_0.member_id=?
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select v1_0.id,m1_0.id,m1_0.name from visit v1_0 left join member m1_0 on m1_0.id=v1_0.member_id where v1_0.id<=?
-- CatalogRepository.findByIdLessThanEqual
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id<=? order by p1_0.title desc,p1_0.id
-- CatalogRepository.graphOfQuery
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id<=? order by p1_0.title desc,p1_0.id
-- MemberRepository.findByIdLessThanEqual
select l1_0.id,l1_0.member_id,l1_0.number from locker l1_0 where l1_0.member_id=?
select m1_0.id,c1_0.id,c1_0.member_id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id<=?
-- RefundRepository.findByIdLessThanEqual
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id<=?

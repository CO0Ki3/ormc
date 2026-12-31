-- Shapes.aggregates
select sum(ol1_0.quantity),avg(ol1_0.quantity),max(ol1_0.quantity),min(ol1_0.quantity) from order_line ol1_0
-- Shapes.allOfAll
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and (o1_0.id=? and o1_0.id=?) and o1_0.id=?
-- Shapes.andAnyOfAny
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and (o1_0.id=? or (o1_0.id=? or o1_0.id=?))
-- Shapes.andInAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and (o1_0.id=? and o1_0.id=?) and o1_0.id=?
-- Shapes.andInOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.id=? or o1_0.id=?
-- Shapes.anyElement
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line l1_0 where l1_0.sku=? and o1_0.id=l1_0.order_id)
-- Shapes.anyOfAny
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or (o1_0.id=? or o1_0.id=?)
-- Shapes.arithmetic
select sum((ol1_0.unit_price*ol1_0.quantity)),((ol1_0.unit_price+cast(? as bigint))*cast(? as bigint)),-(ol1_0.unit_price-cast(? as bigint)) from order_line ol1_0
-- Shapes.between
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id between ? and ? and o1_0.id not between ? and ?
-- Shapes.builderOfAnds
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? and (o1_0.id=? and o1_0.id=? and (o1_0.id=? and o1_0.id=?))
-- Shapes.caseNull
select case when (o1_0.id>?) then o1_0.id else null end from orders o1_0
-- Shapes.caseNumbers
select o1_0.id from orders o1_0 order by case when (o1_0.id>?) then ? when (o1_0.id>?) then ? else 3 end
-- Shapes.caseOfAnds
select case when (o1_0.id=? and (o1_0.id=? and o1_0.id=?)) then cast(? as integer) else 2 end from orders o1_0
-- Shapes.caseOfPath
select case when o1_0.status=? then cast(? as integer) when o1_0.status=? then cast(? as integer) else 0 end from orders o1_0
-- Shapes.caseSum
select sum(case when (ol1_0.sku=?) then ol1_0.quantity else 0 end) from order_line ol1_0
-- Shapes.caseText
select case when (o1_0.id>?) then cast(? as text) else 'b' end from orders o1_0
-- Shapes.caseTwoConditions
select case when (o1_0.id>? and o1_0.status is null) then cast(? as integer) else 0 end from orders o1_0
-- Shapes.casts
select cast(ol1_0.quantity as text),cast(ol1_0.quantity as bigint),ol1_0.quantity,cast(ol1_0.quantity as float(53)),cast(ol1_0.quantity as bigint) from order_line ol1_0
-- Shapes.childOfOneTable
select p1_0.motto from profile p1_0 left join (select * from payment t where t.kind='CARD') lc1_0 on lc1_0.id=p1_0.last_card_id where lc1_0.amount>?
-- Shapes.childOfOneTableFetch
select p1_0.customer_id,lc1_0.id,lc1_0.amount,lc1_0.created_at,lc1_0.card_number,p1_0.last_gift_id,p1_0.last_parcel_id,p1_0.motto from profile p1_0 join (select * from payment t where t.kind='CARD') lc1_0 on lc1_0.id=p1_0.last_card_id
-- Shapes.childOfOneTableImplicit
select p1_0.motto from profile p1_0 join payment lc1_0 on lc1_0.id=p1_0.last_card_id where lc1_0.card_number=?
-- Shapes.childOfTables
select p1_0.motto from profile p1_0 left join gift_parcel lg1_0 on lg1_0.id=p1_0.last_gift_id left join parcel lg1_1 on lg1_0.id=lg1_1.id where lg1_1.weight>?
-- Shapes.childOfTablesEntityJoin
select p1_0.motto from profile p1_0 left join gift_parcel gp1_0 on gp1_0.id=p1_0.last_gift_id left join parcel gp1_1 on gp1_0.id=gp1_1.id where gp1_1.weight>?
-- Shapes.childOfTablesFetch
select p1_0.customer_id,p1_0.last_card_id,lg1_0.id,lg1_1.created_at,lg1_1.weight,lg1_0.ribbon,p1_0.last_parcel_id,p1_0.motto from profile p1_0 left join gift_parcel lg1_0 on lg1_0.id=p1_0.last_gift_id left join parcel lg1_1 on lg1_0.id=lg1_1.id
-- Shapes.childOfTablesImplicit
select p1_0.motto from profile p1_0 join gift_parcel lg1_0 on lg1_0.id=p1_0.last_gift_id join parcel lg1_1 on lg1_0.id=lg1_1.id where lg1_1.weight>?
-- Shapes.childOfTablesInner
select p1_0.motto from profile p1_0 join gift_parcel lg1_0 on lg1_0.id=p1_0.last_gift_id join parcel lg1_1 on lg1_0.id=lg1_1.id where lg1_1.weight>? and lg1_0.ribbon=?
-- Shapes.childOfTablesOn
select p1_0.motto from profile p1_0 left join (gift_parcel lg1_0 join parcel lg1_1 on lg1_0.id=lg1_1.id) on lg1_0.id=p1_0.last_gift_id and lg1_1.weight>?
-- Shapes.childOfTablesUnused
select p1_0.motto from profile p1_0
-- Shapes.coalesce
select coalesce(sum(ol1_0.quantity),?) from order_line ol1_0
-- Shapes.collectionFetch
select o1_0.id,o1_0.created_at,o1_0.buyer_id,l1_0.order_id,l1_0.id,l1_0.created_at,l1_0.quantity,l1_0.sku,l1_0.unit_price,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.collectionJoin
select o1_0.id from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku=?
-- Shapes.collectionSize
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (select count(*) from order_line l1_0 where o1_0.id=l1_0.order_id)>?
-- Shapes.comparisons
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id>? and o1_0.id>=? and o1_0.id<? and o1_0.id<=?
-- Shapes.constantNames
select al1_0.id,al1_0.created_at,al1_0.logged_order,al1_0.log_text from audit.audit_log al1_0 where al1_0.logged_order=?
-- Shapes.containsElement
select o1_0.id from orders o1_0,order_line ol1_0 where ol1_0.id in (select l1_0.id from order_line l1_0 where o1_0.id=l1_0.order_id)
-- Shapes.count
select count(o1_0.id) from orders o1_0
-- Shapes.countAll
select count(*) from orders o1_0
-- Shapes.countDistinct
select count(distinct o1_0.buyer_id) from orders o1_0
-- Shapes.countInSelect
select o1_0.id,(select count(ol1_0.id) from order_line ol1_0 where ol1_0.order_id=o1_0.id) from orders o1_0
-- Shapes.countOfGroups
select count(distinct o1_0.status) from orders o1_0
-- Shapes.countOfOne
select count(o1_0.status) from orders o1_0
-- Shapes.countOfProjection
select count(o1_0.id) from orders o1_0
-- Shapes.countOfTwo
select count(o1_0.id) from orders o1_0
-- Shapes.dateFunctions
select extract(year from o1_0.placed_at),extract(month from o1_0.placed_at),extract(day from o1_0.placed_at),extract(hour from o1_0.placed_at) from orders o1_0
-- Shapes.deepId
select o1_0.buyer_id from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id
-- Shapes.deepPath
select c1_0.full_name from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.delete
delete from order_line ol1_0 where ol1_0.order_id in (?,?)
-- Shapes.deleteAll
delete from order_line ol1_0
-- Shapes.deleteAllWithCollections
delete from order_codes to_delete_
delete from order_notes to_delete_
delete from order_watchers to_delete_
delete from orders o1_0
delete from orders_parcel to_delete_
delete from orders_tag to_delete_
-- Shapes.deleteInverseLink
delete from orders_tag to_delete_ where to_delete_.tags_id in (select t1_0.id from tag t1_0 where t1_0.id=?)
delete from tag t1_0 where t1_0.id=?
-- Shapes.deleteWithCollections
delete from order_codes to_delete_ where to_delete_.coded_id in (select o1_0.id from orders o1_0 where o1_0.status=?)
delete from order_notes to_delete_ where to_delete_.order_id in (select o1_0.id from orders o1_0 where o1_0.status=?)
delete from order_watchers to_delete_ where to_delete_.watched_id in (select o1_0.id from orders o1_0 where o1_0.status=?)
delete from orders o1_0 where o1_0.status=?
delete from orders_parcel to_delete_ where to_delete_.order_id in (select o1_0.id from orders o1_0 where o1_0.status=?)
delete from orders_tag to_delete_ where to_delete_.orders_id in (select o1_0.id from orders o1_0 where o1_0.status=?)
-- Shapes.deleteWithJoin
delete from order_line ol1_0 where exists(select 1 from (values(0)) d_ join orders o1_0 on o1_0.id=ol1_0.order_id where o1_0.status=?)
-- Shapes.distinct
select distinct o1_0.status from orders o1_0
-- Shapes.distinctEntity
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.elements
select o1_0.id,n1_0.notes from orders o1_0 join order_notes n1_0 on o1_0.id=n1_0.order_id where n1_0.notes=?
-- Shapes.elementsAny
select o1_0.id from orders o1_0 where exists(select 1 from orders o2_0 join order_codes c1_0 on o2_0.id=c1_0.coded_id where o2_0.id=o1_0.id and c1_0.code=?)
-- Shapes.elementsContain
select o1_0.id from orders o1_0 where ? in (select c1_0.code from order_codes c1_0 where o1_0.id=c1_0.coded_id)
-- Shapes.elementsEmpty
select o1_0.id from orders o1_0 where exists(select 1 from order_codes c1_0 where o1_0.id=c1_0.coded_id)
-- Shapes.embedded
select c1_0.city from customers c1_0 where c1_0.zip_code=?
-- Shapes.emptyCollection
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- Shapes.emptyText
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where character_length(c1_0.full_name)=0 and character_length(c1_0.email)<>0
-- Shapes.entityJoin
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.entityJoinOnAssociation
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on o1_0.buyer_id=c1_0.id
-- Shapes.eqEntityQuery
select o1_0.id from orders o1_0 where o1_0.buyer_id=(select c2_0.id from customers c2_0 where c2_0.id=?)
-- Shapes.existsEntity
select o1_0.id from orders o1_0 where exists(select 1 from customers c1_0 where c1_0.id=o1_0.buyer_id)
-- Shapes.explicitId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id=? and c1_0.id=?
-- Shapes.fetchAndImplicit
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.fetchChain
select ol1_0.id,ol1_0.created_at,o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status,ol1_0.quantity,ol1_0.sku,ol1_0.unit_price from order_line ol1_0 left join orders o1_0 on o1_0.id=ol1_0.order_id left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.fetchCount
select count(o1_0.id) from orders o1_0
-- Shapes.fetchCountDistinct
select count(distinct o1_0.id) from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.fetchFirst
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 fetch first ? rows only
-- Shapes.fetchWithoutAlias
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.firstArgumentIsAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.id=? and o1_0.id=?
-- Shapes.flags
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.active=? and c1_0.active=?
-- Shapes.groupByEntity
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,count(o1_0.id) from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id group by c1_0.id
-- Shapes.groupByForeignKey
select o1_0.buyer_id,count(o1_0.id) from orders o1_0 group by o1_0.buyer_id having count(o1_0.id)>?
-- Shapes.groupByImplicit
select c1_0.full_name,count(o1_0.id) from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id group by c1_0.full_name order by count(o1_0.id) desc
-- Shapes.havingAnds
select o1_0.buyer_id from orders o1_0 group by o1_0.buyer_id having count(o1_0.id)>? and (count(o1_0.id)<? and count(o1_0.id)<>?)
-- Shapes.idOfIn
select o1_0.id from orders o1_0 where o1_0.buyer_id in (select c2_0.id from customers c2_0 where c2_0.active=?)
-- Shapes.implicitInOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? or o1_0.id=?
-- Shapes.implicitOfOuter
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where exists(select 1 from order_line ol1_0 where ol1_0.sku=c1_0.full_name)
-- Shapes.implicitOrder
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id order by c1_0.full_name
-- Shapes.implicitOrderAndWhere
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by c1_0.email
-- Shapes.implicitSelectAndOrder
select c1_0.email from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id order by c1_0.full_name
-- Shapes.implicitTwice
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and c1_0.email=?
-- Shapes.implicitWithExplicitJoin
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.implicitWithLeftJoin
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.in
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (?,?) and o1_0.id not in (?,?)
-- Shapes.inOne
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=?
-- Shapes.inQuery
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (select ol1_0.order_id from order_line ol1_0)
-- Shapes.joinEntityOnId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.id>?
-- Shapes.joinManyOnId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id and l1_0.id>? and l1_0.order_id<?
-- Shapes.joinOfEntityOnEntity
select ol1_0.id,ol1_0.created_at,ol1_0.order_id,ol1_0.quantity,ol1_0.sku,ol1_0.unit_price from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join profile p1_0 on p1_0.customer_id=o1_0.buyer_id
-- Shapes.joinOfEntityOnIdOfJoined
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id left join profile p1_0 on p1_0.customer_id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.joinOfEntityOnJoined
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id left join profile p1_0 on p1_0.customer_id=c1_0.id
-- Shapes.joinOfJoin
select ol1_0.id from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.joinOnAnds
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.full_name=? and (o1_0.buyer_id=? and o1_0.buyer_id=?)
-- Shapes.joinOnBesideAnother
select ol1_0.id,ol1_0.created_at,ol1_0.order_id,ol1_0.quantity,ol1_0.sku,ol1_0.unit_price from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id and ol1_0.order_id>? and o1_0.buyer_id>? and o1_0.buyer_id>?
-- Shapes.joinOnBothWaysToTheKey
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and o1_0.buyer_id=o1_0.buyer_id
-- Shapes.joinOnIdOfBoth
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and (o1_0.buyer_id<>o1_0.id or o1_0.buyer_id is null)
-- Shapes.joinOnTheEntityItself
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.id=c1_0.id and c1_0.id is not null
-- Shapes.joinOnlyForAnotherOn
select ol1_0.id,ol1_0.created_at,ol1_0.order_id,ol1_0.quantity,ol1_0.sku,ol1_0.unit_price from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join review r1_0 on (r1_0.deleted_at is null and r1_0.hidden = false) and r1_0.id=ol1_0.order_id
-- Shapes.joinUnused
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.joinWithoutAlias
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.joined
select p1_0.id,case when p1_1.id is not null then 1 when p1_2.id is not null then 2 when p1_0.id is not null then 0 end,p1_0.created_at,p1_0.weight,p1_1.temperature,p1_2.ribbon from parcel p1_0 left join cold_parcel p1_1 on p1_0.id=p1_1.id left join gift_parcel p1_2 on p1_0.id=p1_2.id where p1_0.weight>?
-- Shapes.joinedAssociation
select o1_0.id from orders o1_0 join orders_parcel p1_0 on o1_0.id=p1_0.order_id where p1_0.parcels_id=?
-- Shapes.joinedChild
select cp1_0.id,cp1_1.created_at,cp1_1.weight,cp1_0.temperature from cold_parcel cp1_0 join parcel cp1_1 on cp1_0.id=cp1_1.id where cp1_0.temperature<? and cp1_1.weight>?
-- Shapes.joinedChildColumn
select cp1_0.temperature from cold_parcel cp1_0
-- Shapes.joinedChildCount
select count(cp1_0.id) from cold_parcel cp1_0
-- Shapes.joinedChildJoin
select o1_0.id from orders o1_0 left join gift_parcel gp1_0 on gp1_0.id=o1_0.id where gp1_0.ribbon=?
-- Shapes.joinedChildParent
select cp1_1.weight,cp1_0.id from cold_parcel cp1_0 join parcel cp1_1 on cp1_0.id=cp1_1.id order by cp1_1.created_at desc
-- Shapes.joinedColumn
select p1_0.weight from parcel p1_0
-- Shapes.leftJoinOn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.full_name=?
-- Shapes.leftJoinOnId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id and o1_0.buyer_id>? where c1_0.id<?
-- Shapes.leftJoinOnlyForAnotherOn
select ol1_0.id,ol1_0.created_at,ol1_0.order_id,ol1_0.quantity,ol1_0.sku,ol1_0.unit_price from order_line ol1_0 left join review r1_0 on (r1_0.deleted_at is null and r1_0.hidden = false) and r1_0.id=ol1_0.order_id
-- Shapes.leftJoinOnlyId
select c1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.leftJoinOnlyOn
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.active=?
-- Shapes.leftJoinTwoUnused
select ol1_0.id from order_line ol1_0 left join orders o1_0 on o1_0.id=ol1_0.order_id
-- Shapes.leftJoinUnused
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
-- Shapes.leftJoinUnusedCollection
select o1_0.id from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.leftJoinUnusedCount
select count(o1_0.id) from orders o1_0
-- Shapes.leftJoinUnusedEntity
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.leftJoinUnusedThenJoin
select ol1_0.id from order_line ol1_0 left join orders o1_0 on o1_0.id=ol1_0.order_id left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.leftThenImplicit
select ol1_0.id from order_line ol1_0 left join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.likes
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name like ? escape '!' and c1_0.full_name like ? escape '!' and c1_0.full_name like ? escape '!' and c1_0.full_name like ? escape '!'
-- Shapes.likesIgnoringCase
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where lower(c1_0.full_name) like ? escape '!' and lower(c1_0.full_name)=? and lower(c1_0.full_name) like ? escape '!'
-- Shapes.limitOffset
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows fetch first ? rows only
-- Shapes.linkInSubquery
select t1_0.id from tag t1_0 where exists(select 1 from orders o1_0 join orders_tag t2_0 on o1_0.id=t2_0.orders_id join tag t2_1 on t2_1.id=t2_0.tags_id where t2_1.id=t1_0.id)
-- Shapes.linkInner
select o1_0.id from orders o1_0 join orders_tag t1_0 on o1_0.id=t1_0.orders_id join tag t1_1 on t1_1.id=t1_0.tags_id and t1_1.label=?
-- Shapes.linkThenJoin
select t1_0.id from tag t1_0 join orders_tag o1_0 on t1_0.id=o1_0.tags_id join orders o1_1 on o1_1.id=o1_0.orders_id join customers c1_0 on c1_0.id=o1_1.buyer_id where c1_0.full_name=?
-- Shapes.lock
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 for no key update
-- Shapes.lockForReading
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 for share
-- Shapes.manyToManyAny
select o1_0.id from orders o1_0 where exists(select 1 from orders_tag t1_0 join tag t1_1 on t1_1.id=t1_0.tags_id where t1_1.label=? and o1_0.id=t1_0.orders_id)
-- Shapes.manyToManyContains
select o1_0.id from orders o1_0,tag t1_0 where t1_0.id in (select t2_0.tags_id from orders_tag t2_0 where o1_0.id=t2_0.orders_id)
-- Shapes.manyToManyEmpty
select o1_0.id from orders o1_0 where not exists(select 1 from orders_tag t1_0 where o1_0.id=t1_0.orders_id)
-- Shapes.manyToManyFetch
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status,t1_0.orders_id,t1_1.id,t1_1.created_at,t1_1.label from orders o1_0 left join orders_tag t1_0 on o1_0.id=t1_0.orders_id left join tag t1_1 on t1_1.id=t1_0.tags_id
-- Shapes.manyToManyId
select o1_0.id from orders o1_0 join orders_tag t1_0 on o1_0.id=t1_0.orders_id where t1_0.tags_id=?
-- Shapes.manyToManyInverse
select t1_0.id from tag t1_0 join orders_tag o1_0 on t1_0.id=o1_0.tags_id join orders o1_1 on o1_1.id=o1_0.orders_id where o1_1.status is null
-- Shapes.manyToManyJoin
select o1_0.id from orders o1_0 join orders_tag t1_0 on o1_0.id=t1_0.orders_id join tag t1_1 on t1_1.id=t1_0.tags_id where t1_1.label=?
-- Shapes.manyToManyLeftJoin
select o1_0.id from orders o1_0 left join orders_tag t1_0 on o1_0.id=t1_0.orders_id
-- Shapes.manyToManyOn
select o1_0.id from orders o1_0 left join (orders_tag t1_0 join tag t1_1 on t1_1.id=t1_0.tags_id) on o1_0.id=t1_0.orders_id and t1_1.label=?
-- Shapes.manyToManyOwnTable
select o1_0.id from orders o1_0 join order_watchers w1_0 on o1_0.id=w1_0.watched_id join customers w1_1 on w1_1.id=w1_0.watcher_id where w1_1.full_name=?
-- Shapes.manyToManySize
select o1_0.id from orders o1_0 where (select count(*) from orders_tag t1_0 where o1_0.id=t1_0.orders_id)>?
-- Shapes.mathFunctions
select (ol1_0.quantity%?),abs(ol1_0.quantity),floor(ol1_0.unit_price),ceil(ol1_0.unit_price),round(ol1_0.unit_price),sqrt(ol1_0.quantity) from order_line ol1_0
-- Shapes.maxOfSameTable
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=(select max(o2_0.id) from orders o2_0 where o2_0.buyer_id=o1_0.buyer_id)
-- Shapes.minus
select (ol1_0.quantity/cast(? as integer)),(ol1_0.quantity-ol1_0.unit_price) from order_line ol1_0
-- Shapes.moreDates
select ((extract(year from o1_0.placed_at)*100)+extract(month from o1_0.placed_at)),dayofweek(o1_0.placed_at),extract(minute from o1_0.placed_at),extract(second from o1_0.placed_at) from orders o1_0
-- Shapes.moreText
select substr(c1_0.full_name,2),substr(c1_0.full_name,2,2),(position(? in c1_0.full_name)-1),nullif(c1_0.full_name,?),coalesce(c1_0.full_name,?),coalesce(c1_0.full_name,c1_0.email) from customers c1_0
-- Shapes.notAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not((o1_0.id=? and o1_0.id=?))
-- Shapes.notEmptyCollection
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- Shapes.notEq
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id>=? and o1_0.id is not null
-- Shapes.notExists
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id)
-- Shapes.notLike
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name not like ? escape '!' and c1_0.full_name not like ? escape '!'
-- Shapes.notOfAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not((o1_0.id=? and o1_0.id=?)) and not((o1_0.id=? or o1_0.id=?))
-- Shapes.notOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not((o1_0.id=? or o1_0.id=?))
-- Shapes.now
select o1_0.id from orders o1_0 where o1_0.placed_at<localtimestamp
-- Shapes.nullAssociation
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.buyer_id is null and o1_0.referred_by_id is not null
-- Shapes.nullsDefault
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.placed_at desc nulls last,o1_0.id asc nulls first
-- Shapes.nullsOther
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.placed_at desc,o1_0.id
-- Shapes.offsetOnly
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows
-- Shapes.oneToManyColumn
select o1_0.id from orders o1_0 join payment p1_0 on o1_0.id=p1_0.paid_order_id where p1_0.amount>?
-- Shapes.oneToManyTable
select o1_0.id from orders o1_0 left join orders_parcel p1_0 on o1_0.id=p1_0.order_id left join parcel p1_1 on p1_1.id=p1_0.parcels_id where p1_1.weight>?
-- Shapes.orInAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.id=?) and o1_0.status is null
-- Shapes.orInOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or (o1_0.id=? or o1_0.id=?) or o1_0.id=?
-- Shapes.orInOrOfBuilders
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.id=? or (o1_0.id=? or (o1_0.id=? or o1_0.id=?))
-- Shapes.overridden
select c1_0.work_city from customers c1_0 where c1_0.work_zip=?
-- Shapes.parentOfTables
select p1_0.motto from profile p1_0 left join parcel lp1_0 on lp1_0.id=p1_0.last_parcel_id where lp1_0.weight>?
-- Shapes.restricted
select r1_0.id,r1_0.answer_to_id,r1_0.created_at,r1_0.deleted_at,r1_0.hidden,r1_0.order_id,r1_0.stars from review r1_0 where (r1_0.deleted_at is null and r1_0.hidden = false) and r1_0.stars>?
-- Shapes.restrictedAssociation
select r1_0.id from review r1_0 join review at1_0 on at1_0.id=r1_0.answer_to_id and (at1_0.deleted_at is null and at1_0.hidden = false) where (r1_0.deleted_at is null and r1_0.hidden = false) and at1_0.stars>?
-- Shapes.restrictedChild
select o1_0.id from orders o1_0 join payment p1_0 on o1_0.id=p1_0.paid_order_id join profile p2_0 on p2_0.last_card_id=p1_0.id
-- Shapes.restrictedCollection
select o1_0.id from orders o1_0 left join review r1_0 on o1_0.id=r1_0.order_id and (r1_0.deleted_at is null and r1_0.hidden = false)
-- Shapes.restrictedDelete
delete from review r1_0 where r1_0.id=? and (r1_0.deleted_at is null and r1_0.hidden = false)
-- Shapes.restrictedEmpty
select o1_0.id from orders o1_0 where not exists(select 1 from review r1_0 where o1_0.id=r1_0.order_id and (r1_0.deleted_at is null and r1_0.hidden = false))
-- Shapes.restrictedEntityJoin
select o1_0.id from orders o1_0 left join review r1_0 on (r1_0.deleted_at is null and r1_0.hidden = false) and r1_0.order_id=o1_0.id
-- Shapes.restrictedImplicit
select r1_0.id from review r1_0 join review at1_0 on at1_0.id=r1_0.answer_to_id and (at1_0.deleted_at is null and at1_0.hidden = false) where (r1_0.deleted_at is null and r1_0.hidden = false) and at1_0.stars>?
-- Shapes.restrictedInside
select o1_0.id from orders o1_0 where exists(select 1 from review r1_0 where (r1_0.deleted_at is null and r1_0.hidden = false) and r1_0.order_id=o1_0.id)
-- Shapes.restrictedOnly
select r1_0.id,r1_0.answer_to_id,r1_0.created_at,r1_0.deleted_at,r1_0.hidden,r1_0.order_id,r1_0.stars from review r1_0 where (r1_0.deleted_at is null and r1_0.hidden = false)
-- Shapes.restrictedOr
select r1_0.id from review r1_0 where (r1_0.deleted_at is null and r1_0.hidden = false) and (r1_0.stars>? or r1_0.stars=?)
-- Shapes.restrictedUpdate
update review r1_0 set stars=? where r1_0.id=? and (r1_0.deleted_at is null and r1_0.hidden = false)
-- Shapes.rightJoin
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 right join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.sameTableTwice
select o1_0.id from orders o1_0,orders o2_0 where o1_0.id=o2_0.id
-- Shapes.schemaDelete
delete from audit.audit_log al1_0 where al1_0.id=?
-- Shapes.schemaJoin
select o1_0.id from orders o1_0 join audit.audit_log al1_0 on al1_0.logged_order=o1_0.id
-- Shapes.schemaUpdate
update audit.audit_log al1_0 set log_text=?
-- Shapes.secondArgumentIsAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and (o1_0.id=? and o1_0.id=?)
-- Shapes.secondCallIsAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and (o1_0.id=? and o1_0.id=?)
-- Shapes.selectAssociation
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.selectConstants
select o1_0.id from orders o1_0
-- Shapes.selectJoined
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.selectOne
select 1 from orders o1_0 where o1_0.id=? fetch first ? rows only
-- Shapes.selectTwice
select o1_0.id,count(o1_0.id),count(o1_0.id) from orders o1_0 group by o1_0.id
-- Shapes.sharedId
select p1_0.customer_id,p1_0.last_card_id,p1_0.last_gift_id,p1_0.last_parcel_id,p1_0.motto from profile p1_0 where p1_0.customer_id=? and p1_0.customer_id=?
-- Shapes.sharedIdJoin
select p1_0.motto from profile p1_0 join customers c1_0 on c1_0.id=p1_0.customer_id where c1_0.full_name=?
-- Shapes.singleTable
select p1_0.id,p1_0.kind,p1_0.amount,p1_0.created_at,p1_0.iban,p1_0.payer_id,p1_0.card_number from payment p1_0 where p1_0.amount>?
-- Shapes.singleTableAs
select p1_0.id from payment p1_0 where p1_0.card_number=?
-- Shapes.singleTableChild
select cp1_0.id,cp1_0.amount,cp1_0.created_at,cp1_0.card_number from payment cp1_0 where cp1_0.card_number=? and cp1_0.kind='CARD'
-- Shapes.singleTableChildColumn
select cp1_0.amount from payment cp1_0 where cp1_0.kind='CARD'
-- Shapes.singleTableDelete
delete from payment cp1_0 where cp1_0.amount=? and cp1_0.kind='CARD'
-- Shapes.singleTableEntityJoin
select o1_0.id from orders o1_0 left join (select * from payment t where t.kind='CARD') cp1_0 on cp1_0.id=o1_0.id
-- Shapes.singleTableOther
select bp1_0.id from payment bp1_0 join customers p1_0 on p1_0.id=bp1_0.payer_id where p1_0.full_name=? and bp1_0.kind='BankPayment'
-- Shapes.singleTableType
select p1_0.id from payment p1_0 where p1_0.kind=?
-- Shapes.singleTableUpdate
update payment cp1_0 set amount=? where cp1_0.id=? and cp1_0.kind='CARD'
-- Shapes.startsWithPath
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.email like (c1_0.full_name||?) escape '!' and c1_0.email like ((?||c1_0.full_name)||?) escape '!'
-- Shapes.subqueryInOn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and exists(select 1 from profile p1_0 where p1_0.customer_id=c1_0.id)
-- Shapes.template
select date_format(o1_0.placed_at,?) from orders o1_0
-- Shapes.templateCondition
select o1_0.id from orders o1_0 where json_contains(o1_0.status,?)>0
-- Shapes.templateDirect
select date_format(o1_0.placed_at,?) from orders o1_0
-- Shapes.templateGroupConcat
select group_concat(ol1_0.sku) from order_line ol1_0 group by ol1_0.order_id
-- Shapes.templateNoArguments
select o1_0.id from orders o1_0 order by rand()
-- Shapes.templateNow
update orders o1_0 set placed_at=localtimestamp
-- Shapes.templatePlus
select (ol1_0.quantity+cast(? as integer)) from order_line ol1_0
-- Shapes.templateWithConstant
select date_format(o1_0.placed_at,'%Y') from orders o1_0
-- Shapes.textFunctions
select lower(c1_0.full_name),upper(c1_0.full_name),trim(BOTH from c1_0.full_name),character_length(c1_0.full_name),(c1_0.full_name||cast(? as text)),(cast(? as text)||c1_0.full_name) from customers c1_0
-- Shapes.transform
select o1_0.id,l1_0.sku from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.twoImplicit
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id join customers rb1_0 on rb1_0.id=o1_0.referred_by_id where c1_0.full_name=? and rb1_0.full_name=?
-- Shapes.twoOrs
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.id=?) and (o1_0.id=? or o1_0.id=?)
-- Shapes.twoRoots
select o1_0.id,c1_0.id from orders o1_0,customers c1_0 where o1_0.buyer_id=c1_0.id
-- Shapes.twoRootsAndJoin
select o1_0.id,c1_0.id from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id,customers c1_0 where l1_0.quantity>?
-- Shapes.update
update orders o1_0 set status=? where o1_0.id=?
-- Shapes.updateForeignKey
update orders o1_0 set buyer_id=?
-- Shapes.updateFromItself
update order_line ol1_0 set quantity=(ol1_0.quantity+?) where ol1_0.order_id=?
-- Shapes.updateInQuery
update orders o1_0 set placed_at=null where o1_0.id in (select ol1_0.order_id from order_line ol1_0)
-- Shapes.updateNull
update orders o1_0 set placed_at=null
-- Shapes.updateWithJoin
update orders set placed_at=null from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and orders.ctid=o1_0.ctid
-- Search.alternatives
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? and (c1_0.email=? or o1_0.status=?) and o1_0.placed_at is not null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? and c1_0.email=? and o1_0.placed_at is not null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? and o1_0.placed_at is not null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? and o1_0.status=? and o1_0.placed_at is not null
-- Search.array
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=? and o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>?
-- Search.builder
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=? and o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- Search.byStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<? order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null order by o1_0.placed_at desc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is null order by o1_0.id
-- Search.chained
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is not null and c1_0.email=? and o1_0.id>? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is not null and c1_0.email=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is not null and o1_0.id>? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is not null fetch first ? rows only
-- Search.early
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=?
-- Search.helpers
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' and o1_0.status=? order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by o1_0.id desc
-- Search.page
select count(o1_0.id) from orders o1_0
select count(o1_0.id) from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=? offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows fetch first ? rows only
-- Search.steps
select o1_0.id,o1_0.created_at,o1_0.buyer_id,l1_0.order_id,l1_0.id,l1_0.created_at,l1_0.quantity,l1_0.sku,l1_0.unit_price,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.status in (?,?) order by o1_0.placed_at
select o1_0.id,o1_0.created_at,o1_0.buyer_id,l1_0.order_id,l1_0.id,l1_0.created_at,l1_0.quantity,l1_0.sku,l1_0.unit_price,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.status in (?,?) order by o1_0.placed_at desc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status in (?,?) order by o1_0.placed_at
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status in (?,?) order by o1_0.placed_at desc
-- Search.subquery
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.quantity>=?)
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.sku=? and ol1_0.quantity>=?)
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.sku=?)
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id)
-- KotlinSearch.also
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.placed_at desc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.placed_at desc
-- KotlinSearch.array
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=? and o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>?
-- KotlinSearch.builder
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.email=? and o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- KotlinSearch.byStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<? order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null order by o1_0.placed_at desc,o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is null order by o1_0.id
-- KotlinSearch.cursor
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.id desc fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<? order by o1_0.id desc fetch first ? rows only
-- KotlinSearch.early
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=?
-- KotlinSearch.extension
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.email like ? escape '!'
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name like ? escape '!'
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name like ? escape '!' and c1_0.email like ? escape '!'
-- KotlinSearch.helpers
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' and o1_0.status=? order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by o1_0.id desc
-- KotlinSearch.infix
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.id=?
-- KotlinSearch.receiver
select ol1_0.sku,sum(ol1_0.quantity) from order_line ol1_0 group by ol1_0.sku having sum(ol1_0.quantity)>? order by sum(ol1_0.quantity) desc fetch first ? rows only
-- KotlinSearch.subquery
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.sku=?)
-- Entities.andInAndAsText
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=1 and (o1_0.id=2 and o1_0.id=3)
-- Entities.bracketsAroundAll
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=1 and (o1_0.id=2)) and not((o1_0.id=3))
-- Entities.bracketsForNothing
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=1) or ((o1_0.id=2 and o1_0.id=3))
-- Entities.bracketsInCase
select case when (o1_0.id=1) then 1 when ((o1_0.id=2) or o1_0.id=3) then 2 else 3 end from orders o1_0
-- Entities.bracketsInOrder
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by case when (o1_0.id=1) then 0 else 1 end,o1_0.id
-- Entities.bracketsInSelect
select (count(o1_0.id)>0) from orders o1_0 where (o1_0.id=1)
-- Entities.change
update orders o1_0 set status=? where o1_0.placed_at is null
-- Entities.conditionInSelect
select count(o1_0.id)>0 from orders o1_0
-- Entities.criteria
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.id desc
-- Entities.criteriaAndInAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.id=? and o1_0.id=? and o1_0.id=?
-- Entities.criteriaArray
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null and o1_0.status<>?
-- Entities.criteriaComparisons
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id between ? and ? and o1_0.id<? and o1_0.id<>? and o1_0.status in (?,?) and o1_0.placed_at is null and o1_0.buyer_id is not null and o1_0.buyer_id=? and not exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- Entities.criteriaConjunction
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where 1=1
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where 1=1 and o1_0.status=?
-- Entities.criteriaCount
select count(o1_0.id) from orders o1_0 where o1_0.status=?
-- Entities.criteriaDelete
delete from order_line ol1_0 where ol1_0.sku=?
-- Entities.criteriaDisjunction
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.status=?) and 1<>1
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where 1<>1 and 1<>1
-- Entities.criteriaFetch
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Entities.criteriaFunctions
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where date_format(o1_0.placed_at,'%Y')=? and (trim(BOTH from c1_0.full_name)||?) like ? escape '!' and coalesce(c1_0.email,?)=? and character_length(c1_0.email)>? and ? in (select c2_0.code from order_codes c2_0 where o1_0.id=c2_0.coded_id) and not(c1_0.active) and (o1_0.id+?)>?
-- Entities.criteriaGroups
select ol1_0.sku,sum(ol1_0.quantity),count(distinct ol1_0.order_id) from order_line ol1_0 group by 1 having sum(ol1_0.quantity)>?
-- Entities.criteriaGroupsInOrder
select count(o1_0.id),c1_0.full_name from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id group by o1_0.status,2 order by 2,count(o1_0.id) desc
-- Entities.criteriaIn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status in (?,?)
-- Entities.criteriaInQuery
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in ((select ol1_0.order_id from order_line ol1_0))
-- Entities.criteriaInValues
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status in (?,?) and o1_0.id not in (?,?)
-- Entities.criteriaJoinOnId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and o1_0.buyer_id>? and c1_0.full_name=? where c1_0.id<?
-- Entities.criteriaJoins
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id left join order_line l1_0 on o1_0.id=l1_0.order_id where (c1_0.full_name=? or l1_0.quantity>?) and c1_0.active
-- Entities.criteriaOrInOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.id=? or o1_0.id=? or o1_0.id=?
-- Entities.criteriaPredicates
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where lower(c1_0.full_name) like ? escape '' and o1_0.id>=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where lower(c1_0.full_name) like ? escape '' and o1_0.status=? and o1_0.id>=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where lower(c1_0.full_name) like ? escape '' and o1_0.status=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where lower(c1_0.full_name) like ? escape '' fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where 1=1 fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.id>=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? fetch first ? rows only
-- Entities.criteriaSubquery
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select ol1_0.id from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.sku=?)
-- Entities.criteriaUpdate
update orders o1_0 set status=? where o1_0.id=?
-- Entities.criteriaWhereTwice
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is null
-- Entities.firstOnly
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 fetch first ? rows only
-- Entities.joinOnBothWaysAsText
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and o1_0.buyer_id=o1_0.buyer_id
-- Entities.joinOnIdAsText
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id and o1_0.buyer_id>1 and c1_0.full_name='a' where c1_0.id<9
-- Entities.locked
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 for no key update
-- Entities.nativeFirst
select id from orders fetch first ? rows only
-- Entities.nativeLimited
select id from orders where status = 'PAID' fetch first ? rows only for update
select id from orders where status = 'PAID' for update
-- Entities.nativeMiddle
select id from orders offset ? rows fetch next ? rows only;
-- Entities.nativeRest
select id from orders offset ? rows
-- Entities.orInOrAsText
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=1 or (o1_0.id=2 or o1_0.id=3)
-- Entities.page
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.id desc offset ? rows fetch first ? rows only
-- Entities.sql
select id from customers where full_name = ?
-- Entities.text
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- Entities.textBuilder
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id desc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.id desc
-- Entities.textInSteps
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where 1=1
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where 1=1 and c1_0.full_name=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where 1=1 and c1_0.full_name=? and o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where 1=1 and o1_0.status=?
-- SpecifiedOrders.both
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at is not null
-- SpecifiedOrders.count
select count(o1_0.id) from orders o1_0 where o1_0.placed_at is not null
-- SpecifiedOrders.either
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? or o1_0.placed_at is not null
-- SpecifiedOrders.exists
select 1 from orders o1_0 where o1_0.placed_at is not null fetch first ? rows only
-- SpecifiedOrders.negated
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is null
-- SpecifiedOrders.one
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- SpecifiedOrders.page
select count(o1_0.id) from orders o1_0
select count(o1_0.id) from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? offset ? rows fetch first ? rows only
-- SpecifiedOrders.pageFromOutside
select count(o1_0.id) from orders o1_0
select count(o1_0.id) from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? offset ? rows fetch first ? rows only
-- SpecifiedOrders.single
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null fetch first ? rows only
-- SpecifiedOrders.steps
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- SortedOrders.findByCustomerNameOrderByIdDesc_one
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null order by o1_0.id desc,o1_0.placed_at
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id desc,o1_0.placed_at
-- SortedOrders.findByCustomerNameOrderByIdDesc_path
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null order by o1_0.id desc,c1_0.email
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id desc,c1_0.email
-- SortedOrders.findByCustomerNameOrderByIdDesc_same
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null order by o1_0.id desc,o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id desc,o1_0.id
-- SortedOrders.findByIdGreaterThan_choice
select count(o1_0.id) from orders o1_0 where o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.id fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.id offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.placed_at desc fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.placed_at desc offset ? rows fetch first ? rows only
-- SortedOrders.findByIdGreaterThan_constant
select count(o1_0.id) from orders o1_0 where o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.placed_at desc fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.placed_at desc offset ? rows fetch first ? rows only
-- SortedOrders.findByIdGreaterThan_direction
select count(o1_0.id) from orders o1_0 where o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.status fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.status offset ? rows fetch first ? rows only
-- SortedOrders.findByIdGreaterThan_none
select count(o1_0.id) from orders o1_0 where o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? offset ? rows fetch first ? rows only
-- SortedOrders.findByIdGreaterThan_rebuilt
select count(o1_0.id) from orders o1_0 where o1_0.id>?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.status fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.status offset ? rows fetch first ? rows only
-- SortedOrders.findByIdLessThan_first
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<? fetch first ? rows only
-- SortedOrders.findByStatus_and
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.status desc,o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.status desc,o1_0.id
-- SortedOrders.findByStatus_direction
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.status desc,o1_0.id desc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.status desc,o1_0.id desc
-- SortedOrders.findByStatus_none
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- SortedOrders.findByStatus_one
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.placed_at
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.placed_at
-- SortedOrders.findByStatus_several
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.placed_at desc,o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.placed_at desc,o1_0.id
-- SortedOrders.joined_alias
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? order by o1_0.id,c1_0.full_name offset ? rows fetch first ? rows only
-- SortedOrders.joined_path
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? order by o1_0.id,c1_0.full_name offset ? rows fetch first ? rows only
-- SortedOrders.joined_property
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? order by o1_0.id,o1_0.placed_at offset ? rows fetch first ? rows only
-- SortedOrders.joined_same
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? order by o1_0.id,o1_0.id offset ? rows fetch first ? rows only
-- SortedOrders.nativeCounted_none
select count(*) from orders where status = ?
select o.* from orders o where o.status = ? order by o.id fetch first ? rows only
select o.* from orders o where o.status = ? order by o.id offset ? rows fetch next ? rows only
-- SortedOrders.nativeCounted_sorted
select count(*) from orders where status = ?
select o.* from orders o where o.status = ? order by o.id, o.status asc offset ? rows fetch next ? rows only
-- SortedOrders.nativeGroups_none
select count(1) from orders group by status
select status, count(*) from orders group by status fetch first ? rows only
select status, count(*) from orders group by status offset ? rows fetch next ? rows only
-- SortedOrders.nativeLocked_none
select * from orders where status = ? fetch first ? rows only for update
select * from orders where status = ? offset ? rows fetch next ? rows only for update
-- SortedOrders.nativePage_none
select * from orders o where o.status = ? fetch first ? rows only
select * from orders o where o.status = ? offset ? rows fetch next ? rows only
select count(1) from orders o where o.status = ?
-- SortedOrders.nativePage_sorted
select * from orders o where o.status = ? order by o.placed_at desc, o.id asc offset ? rows fetch next ? rows only
select count(1) from orders o where o.status = ?
-- SortedOrders.readByStatus_association
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.buyer_id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.buyer_id
-- SortedOrders.readByStatus_ignoreCase
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is null order by lower(c1_0.full_name)
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by lower(c1_0.full_name)
-- SortedOrders.readByStatus_key
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is null order by c1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by c1_0.id
-- SortedOrders.readByStatus_path
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is null order by c1_0.full_name
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by c1_0.full_name
-- SortedOrders.written_ignoreCase
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by lower(o1_0.status) desc
-- SortedOrders.written_one
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? order by o1_0.placed_at desc
-- SortedOrders.written_path
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.id>? order by c1_0.full_name
-- CustomerRepository.deleteAllByNameIsNull
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name is null
-- CustomerRepository.findByActive
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.active=?
-- CustomerRepository.findByActiveIsFalseAndNameIs
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where not(c1_0.active) and c1_0.full_name is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where not(c1_0.active) and c1_0.full_name=?
-- CustomerRepository.findByActiveTrue
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.active
-- CustomerRepository.findByEmail
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.email is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.email=?
-- CustomerRepository.findByHomeCityAndWorkZipCode
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.city is null and c1_0.work_zip is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.city is null and c1_0.work_zip=?
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.city=? and c1_0.work_zip is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.city=? and c1_0.work_zip=?
-- CustomerRepository.findByNameContaining
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name like ? escape '\'
-- CustomerRepository.findByNameContainingIgnoreCase
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where upper(c1_0.full_name) like upper(?) escape '\'
-- CustomerRepository.findByNameEqualsOrderByNameDesc
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name is null order by c1_0.full_name desc
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name=? order by c1_0.full_name desc
-- CustomerRepository.findByNameIgnoreCase
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where upper(c1_0.full_name)=upper(?)
-- CustomerRepository.findByNameIgnoreCaseAndEmailIgnoreCase
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name is null and c1_0.email is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name is null and upper(c1_0.email)=upper(?)
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where upper(c1_0.full_name)=upper(?) and c1_0.email is null
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where upper(c1_0.full_name)=upper(?) and upper(c1_0.email)=upper(?)
-- CustomerRepository.findByNameLike
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name like ? escape '\'
-- CustomerRepository.findByNameNotContaining
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name not like ? escape '\'
-- CustomerRepository.findByNameNotLike
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name not like ? escape '\'
-- CustomerRepository.findByNameStartingWithOrEmailEndingWith
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from customers c1_0 where c1_0.full_name like ? escape '\' or c1_0.email like ? escape '\'
-- OrderRepository.countByCustomerName
select count(o1_0.id) from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null
select count(o1_0.id) from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- OrderRepository.countByStatus
select count(o1_0.id) from orders o1_0 where o1_0.status is null
select count(o1_0.id) from orders o1_0 where o1_0.status=?
-- OrderRepository.countDistinctByLinesSku
select count(distinct o1_0.id) from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku is null
select count(distinct o1_0.id) from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku=?
-- OrderRepository.deleteByStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- OrderRepository.existsByCustomerIdAndStatus
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id is null and o1_0.status is null fetch first ? rows only
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id is null and o1_0.status=? fetch first ? rows only
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id=? and o1_0.status is null fetch first ? rows only
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id=? and o1_0.status=? fetch first ? rows only
-- OrderRepository.existsByStatus
select o1_0.id from orders o1_0 where o1_0.status is null fetch first ? rows only
select o1_0.id from orders o1_0 where o1_0.status=? fetch first ? rows only
-- OrderRepository.findAllByOrderByPlacedAtDesc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.placed_at desc
-- OrderRepository.findAllByStatusOrderByPlacedAtDescIdAsc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.placed_at desc,o1_0.id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.placed_at desc,o1_0.id
-- OrderRepository.findByCustomer
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.buyer_id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.buyer_id=?
-- OrderRepository.findByCustomerHomeCity
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.city is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.city=?
-- OrderRepository.findByCustomerId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id=?
-- OrderRepository.findByCustomerIdIn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id in (?,?)
-- OrderRepository.findByCustomerIn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.buyer_id in (?,?)
-- OrderRepository.findByCustomerName
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- OrderRepository.findByCustomerNameOrId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null or o1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null or o1_0.id=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? or o1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? or o1_0.id=?
-- OrderRepository.findByCustomer_Id
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id=?
-- OrderRepository.findByCustomer_NameAndCustomer_Email
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null and c1_0.email is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null and c1_0.email=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and c1_0.email is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and c1_0.email=?
-- OrderRepository.findByIdGreaterThanAndIdLessThanEqual
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>? and o1_0.id<=?
-- OrderRepository.findByIdGreaterThanEqualAndIdLessThan
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>=? and o1_0.id<?
-- OrderRepository.findByLinesIsEmpty
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- OrderRepository.findByLinesSkuAndLinesQuantity
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku is null and l1_0.quantity=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku=? and l1_0.quantity=?
-- OrderRepository.findByPlacedAtAfterAndPlacedAtBefore
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at>? and o1_0.placed_at<?
-- OrderRepository.findByPlacedAtBetween
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at between ? and ?
-- OrderRepository.findByPlacedAtIsNotNullAndCustomerIsNull
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is not null and o1_0.buyer_id is null
-- OrderRepository.findByPlacedAtIsNull
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at is null
-- OrderRepository.findByStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- OrderRepository.findByStatusAndPlacedAtOrId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null and o1_0.placed_at is null or o1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null and o1_0.placed_at is null or o1_0.id=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null and o1_0.placed_at=? or o1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null and o1_0.placed_at=? or o1_0.id=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at is null or o1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at is null or o1_0.id=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at=? or o1_0.id is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at=? or o1_0.id=?
-- OrderRepository.findByStatusIn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status in (?,?)
-- OrderRepository.findByStatusNot
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status<>?
-- OrderRepository.findByStatusNotIn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status not in (?,?)
-- OrderRepository.findByStatusOrStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null or o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null or o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? or o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? or o1_0.status=?
-- OrderRepository.findByStatusOrderByCustomerNameAsc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is null order by c1_0.full_name
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by c1_0.full_name
-- OrderRepository.findByTagsLabel
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join orders_tag t1_0 on o1_0.id=t1_0.orders_id left join tag t1_1 on t1_1.id=t1_0.tags_id where t1_1.label is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join orders_tag t1_0 on o1_0.id=t1_0.orders_id left join tag t1_1 on t1_1.id=t1_0.tags_id where t1_1.label=?
-- OrderRepository.findDistinctByLinesSku
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku is null
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku=?
-- OrderRepository.findFirstByStatusOrderByIdDesc
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null order by o1_0.id desc fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? order by o1_0.id desc fetch first ? rows only
-- OrderRepository.findGraphByCustomerName
select o1_0.id,o1_0.created_at,c2_0.id,c2_0.active,c2_0.created_at,c2_0.email,c2_0.city,c2_0.zip_code,c2_0.full_name,c2_0.work_city,c2_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id left join customers c2_0 on c2_0.id=o1_0.buyer_id where c1_0.full_name is null
select o1_0.id,o1_0.created_at,c2_0.id,c2_0.active,c2_0.created_at,c2_0.email,c2_0.city,c2_0.zip_code,c2_0.full_name,c2_0.work_city,c2_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id left join customers c2_0 on c2_0.id=o1_0.buyer_id where c1_0.full_name=?
-- OrderRepository.findGraphByStatus
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status is null
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=?
-- OrderRepository.findGraphsByStatus
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,l1_0.order_id,l1_0.id,l1_0.created_at,l1_0.quantity,l1_0.sku,l1_0.unit_price,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.status is null
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,l1_0.order_id,l1_0.id,l1_0.created_at,l1_0.quantity,l1_0.sku,l1_0.unit_price,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.status=?
-- OrderRepository.findListByStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? offset ? rows fetch first ? rows only
-- OrderRepository.findLockedById
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id is null for no key update
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? for no key update
-- OrderRepository.findOneByStatusAndPlacedAt
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null and o1_0.placed_at is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null and o1_0.placed_at=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.placed_at=?
-- OrderRepository.findPageByCustomerName
select count(o1_0.id) from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null
select count(o1_0.id) from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name is null offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? offset ? rows fetch first ? rows only
-- OrderRepository.findPageByStatus
select count(o1_0.id) from orders o1_0 where o1_0.status is null
select count(o1_0.id) from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? offset ? rows fetch first ? rows only
-- OrderRepository.findSliceByStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null offset ? rows fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? offset ? rows fetch first ? rows only
-- OrderRepository.findSummaryByStatus
select o1_0.id,o1_0.status from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.status from orders o1_0 where o1_0.status=?
-- OrderRepository.findTop3ByStatus
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status is null fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? fetch first ? rows only
-- OrderRepository.findViewByStatus
select o1_0.id,o1_0.placed_at from orders o1_0 where o1_0.status is null
select o1_0.id,o1_0.placed_at from orders o1_0 where o1_0.status=?
-- OrderRepository.jpql
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
-- OrderRepository.jpqlAliases
select o1_0.status,count(o1_0.id) from orders o1_0 group by o1_0.status
-- OrderRepository.jpqlAll
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id>all(select o2_0.id from orders o2_0 where o2_0.status is null) or o1_0.id=any(select o3_0.id from orders o3_0)
-- OrderRepository.jpqlArithmetic
select ((ol1_0.unit_price*ol1_0.quantity)+1) from order_line ol1_0 where ((ol1_0.quantity+1)*2)>? and (ol1_0.sku||'x')='ax'
-- OrderRepository.jpqlCase
select case when count(o1_0.id)>0 then true else false end from orders o1_0 where o1_0.status='PAID'
-- OrderRepository.jpqlCoalesce
select coalesce(sum(ol1_0.quantity),0) from order_line ol1_0 where not((ol1_0.sku=? or ol1_0.quantity<>2))
-- OrderRepository.jpqlCollections
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where ? in (select t1_0.tags_id from orders_tag t1_0 where o1_0.id=t1_0.orders_id) and (select count(*) from order_line l1_0 where o1_0.id=l1_0.order_id)>2 and exists(select 1 from order_line l2_0 where o1_0.id=l2_0.order_id)
-- OrderRepository.jpqlConcat
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where lower(c1_0.full_name) like lower(('%'||?||'%')) escape ''
-- OrderRepository.jpqlConstants
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status='PAID' and o1_0.id<>3 and o1_0.status not in ('PLACED','SHIPPED')
-- OrderRepository.jpqlCount
select count(o1_0.id) from orders o1_0 where o1_0.placed_at<localtimestamp
-- OrderRepository.jpqlCountQuery
select count(o1_0.id) from orders o1_0
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id fetch first ? rows only
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id offset ? rows fetch first ? rows only
-- OrderRepository.jpqlDelete
delete from order_line ol1_0 where ol1_0.order_id=?
-- OrderRepository.jpqlDeleteWithCollections
delete from order_codes to_delete_ where to_delete_.coded_id in (select o1_0.id from orders o1_0 where o1_0.id in (?,?))
delete from order_notes to_delete_ where to_delete_.order_id in (select o1_0.id from orders o1_0 where o1_0.id in (?,?))
delete from order_watchers to_delete_ where to_delete_.watched_id in (select o1_0.id from orders o1_0 where o1_0.id in (?,?))
delete from orders o1_0 where o1_0.id in (?,?)
delete from orders_parcel to_delete_ where to_delete_.order_id in (select o1_0.id from orders o1_0 where o1_0.id in (?,?))
delete from orders_tag to_delete_ where to_delete_.orders_id in (select o1_0.id from orders o1_0 where o1_0.id in (?,?))
-- OrderRepository.jpqlEntityJoin
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.referred_by_id where c1_0.full_name='a'
-- OrderRepository.jpqlEnums
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status in ('PAID','PLACED') and o1_0.placed_at between ? and ?
-- OrderRepository.jpqlExists
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.sku=?)
-- OrderRepository.jpqlExpression
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=?
-- OrderRepository.jpqlFetch
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,l1_0.order_id,l1_0.id,l1_0.created_at,l1_0.quantity,l1_0.sku,l1_0.unit_price,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id left join order_line l1_0 on o1_0.id=l1_0.order_id where c1_0.full_name like ? escape ''
-- OrderRepository.jpqlFunction
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where date_format(o1_0.placed_at,'%Y')=? and nullif(c1_0.full_name,'') is null
-- OrderRepository.jpqlFunctions
select extract(year from o1_0.placed_at),count(distinct o1_0.buyer_id),(max(o1_0.id)-min(o1_0.id)) from orders o1_0 group by extract(year from o1_0.placed_at) order by count(o1_0.id) desc,extract(year from o1_0.placed_at)
-- OrderRepository.jpqlGroup
select o1_0.id,count(l1_0.id),sum((l1_0.quantity*l1_0.unit_price)) from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id group by o1_0.id having count(l1_0.id)>1
-- OrderRepository.jpqlIn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (select ol1_0.order_id from order_line ol1_0 where ol1_0.quantity between 1 and 5) or not exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- OrderRepository.jpqlIncrease
update order_line ol1_0 set quantity=(ol1_0.quantity+1) where ol1_0.order_id=?
-- OrderRepository.jpqlJoin
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id where l1_0.sku in (?,?)
-- OrderRepository.jpqlLikes
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' or c1_0.full_name like (?||'%') escape ''
-- OrderRepository.jpqlLimit
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<? order by o1_0.id desc fetch first 5 rows only
-- OrderRepository.jpqlLock
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? for share
-- OrderRepository.jpqlMax
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.placed_at=(select max(o2_0.placed_at) from orders o2_0 where o2_0.buyer_id=o1_0.buyer_id)
-- OrderRepository.jpqlNew
select o1_0.id,o1_0.status from orders o1_0
-- OrderRepository.jpqlOn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.active=true where o1_0.placed_at is not null
-- OrderRepository.jpqlOptional
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where (? is null or o1_0.status=?) and c1_0.full_name=?
-- OrderRepository.jpqlOrderCase
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by case when o1_0.status='PAID' then 0 when o1_0.placed_at is null then 1 else 2 end,o1_0.id desc
-- OrderRepository.jpqlOuterPath
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where exists(select 1 from order_line ol1_0 where ol1_0.sku=c1_0.full_name)
-- OrderRepository.jpqlPage
select count(o1_0.id) from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? offset ? rows fetch first ? rows only
-- OrderRepository.jpqlPageDistinct
select count(distinct o1_0.id) from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id fetch first ? rows only
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id offset ? rows fetch first ? rows only
-- OrderRepository.jpqlPageFetch
select count(o1_0.id) from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id fetch first ? rows only
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? order by o1_0.id offset ? rows fetch first ? rows only
-- OrderRepository.jpqlPageJoin
select count(o1_0.id) from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and o1_0.status<>'PAID'
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and o1_0.status<>'PAID'
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and o1_0.status<>'PAID' fetch first ? rows only
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=? and o1_0.status<>'PAID' offset ? rows fetch first ? rows only
-- OrderRepository.jpqlPaths
select c1_0.full_name,o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.active=true and o1_0.buyer_id=1
-- OrderRepository.jpqlPositions
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.id>? order by o1_0.id desc
-- OrderRepository.jpqlSelectPath
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,c1_0.work_city,c1_0.work_zip from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id join customers rb1_0 on rb1_0.id=o1_0.referred_by_id where o1_0.buyer_id is not null and rb1_0.full_name is null
-- OrderRepository.jpqlTwoRoots
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c3_0 on c3_0.id=o1_0.buyer_id,customers c1_0 where o1_0.buyer_id=c1_0.id and c1_0.city=? and c3_0.email not like 'a%' escape ''
-- OrderRepository.jpqlUpdate
update orders o1_0 set status=?,placed_at=null where o1_0.id in (?,?)
-- OrderRepository.jpqlWithoutSelect
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id order by c1_0.full_name,o1_0.id
-- OrderRepository.nativeLikeBoth
select * from orders where status like ?
-- OrderRepository.nativeLikeByNumber
select * from orders where status like ? and id > ? and status like '%a%'
-- OrderRepository.nativeLikeConcat
select * from orders where status like concat('%', ?, '%')
-- OrderRepository.nativeLikeStart
select * from orders where status like ? or status like ?
-- OrderRepository.nativeSql
select * from orders where status = ?

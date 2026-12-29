-- Shapes.aggregates
select sum(ol1_0.quantity),avg(ol1_0.quantity),max(ol1_0.quantity),min(ol1_0.quantity) from order_line ol1_0
-- Shapes.andInOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.id=? or o1_0.id=?
-- Shapes.arithmetic
select sum((ol1_0.unit_price*ol1_0.quantity)),((ol1_0.unit_price+cast(? as bigint))*cast(? as bigint)),-(ol1_0.unit_price-cast(? as bigint)) from order_line ol1_0
-- Shapes.between
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id between ? and ? and o1_0.id not between ? and ?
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
-- Shapes.count
select count(o1_0.id) from orders o1_0
-- Shapes.countAll
select count(*) from orders o1_0
-- Shapes.countDistinct
select count(distinct o1_0.buyer_id) from orders o1_0
-- Shapes.countInSelect
select o1_0.id,(select count(ol1_0.id) from order_line ol1_0 where ol1_0.order_id=o1_0.id) from orders o1_0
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
-- Shapes.deleteWithJoin
delete from order_line ol1_0 where exists(select 1 from (values(0)) d_ join orders o1_0 on o1_0.id=ol1_0.order_id where o1_0.status=?)
-- Shapes.distinct
select distinct o1_0.status from orders o1_0
-- Shapes.distinctEntity
select distinct o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.embedded
select c1_0.city from customers c1_0 where c1_0.zip_code=?
-- Shapes.emptyCollection
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- Shapes.emptyText
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where character_length(c1_0.full_name)=0 and character_length(c1_0.email)<>0
-- Shapes.entityJoin
select o1_0.id from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.entityJoinOnAssociation
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on o1_0.buyer_id=c1_0.id
-- Shapes.explicitId
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.id=? and c1_0.id=?
-- Shapes.fetchAndImplicit
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.fetchChain
select ol1_0.id,ol1_0.created_at,o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status,ol1_0.quantity,ol1_0.sku,ol1_0.unit_price from order_line ol1_0 left join orders o1_0 on o1_0.id=ol1_0.order_id left join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.fetchCount
select count(o1_0.id) from orders o1_0
-- Shapes.fetchCountDistinct
select count(distinct o1_0.id) from orders o1_0 join order_line l1_0 on o1_0.id=l1_0.order_id
-- Shapes.fetchFirst
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 fetch first ? rows only
-- Shapes.fetchWithoutAlias
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.flags
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where c1_0.active=? and c1_0.active=?
-- Shapes.groupByEntity
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,count(o1_0.id) from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id group by c1_0.id
-- Shapes.groupByForeignKey
select o1_0.buyer_id,count(o1_0.id) from orders o1_0 group by o1_0.buyer_id having count(o1_0.id)>?
-- Shapes.groupByImplicit
select c1_0.full_name,count(o1_0.id) from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id group by c1_0.full_name order by count(o1_0.id) desc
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
-- Shapes.joinOfJoin
select ol1_0.id from order_line ol1_0 join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.joinUnused
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.joinWithoutAlias
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.leftJoinOn
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 left join customers c1_0 on c1_0.id=o1_0.buyer_id and c1_0.full_name=?
-- Shapes.leftThenImplicit
select ol1_0.id from order_line ol1_0 left join orders o1_0 on o1_0.id=ol1_0.order_id join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name=?
-- Shapes.likes
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where c1_0.full_name like ? escape '!' and c1_0.full_name like ? escape '!' and c1_0.full_name like ? escape '!' and c1_0.full_name like ? escape '!'
-- Shapes.likesIgnoringCase
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where lower(c1_0.full_name) like ? escape '!' and lower(c1_0.full_name)=? and lower(c1_0.full_name) like ? escape '!'
-- Shapes.limitOffset
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows fetch first ? rows only
-- Shapes.lock
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 for no key update
-- Shapes.lockForReading
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 for share
-- Shapes.maxOfSameTable
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=(select max(o2_0.id) from orders o2_0 where o2_0.buyer_id=o1_0.buyer_id)
-- Shapes.notAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not((o1_0.id=? and o1_0.id=?))
-- Shapes.notEmptyCollection
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line l1_0 where o1_0.id=l1_0.order_id)
-- Shapes.notEq
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id>=? and o1_0.id is not null
-- Shapes.notExists
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id)
-- Shapes.notLike
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where c1_0.full_name not like ? escape '!' and c1_0.full_name not like ? escape '!'
-- Shapes.notOr
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where not((o1_0.id=? or o1_0.id=?))
-- Shapes.nullAssociation
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.buyer_id is null and o1_0.referred_by_id is not null
-- Shapes.nullsDefault
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.placed_at desc nulls last,o1_0.id asc nulls first
-- Shapes.nullsOther
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 order by o1_0.placed_at desc,o1_0.id
-- Shapes.offsetOnly
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 offset ? rows
-- Shapes.orInAnd
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.id=?) and o1_0.status is null
-- Shapes.rightJoin
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 right join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.sameTableTwice
select o1_0.id from orders o1_0,orders o2_0 where o1_0.id=o2_0.id
-- Shapes.selectAssociation
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.selectConstants
select o1_0.id from orders o1_0
-- Shapes.selectJoined
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id
-- Shapes.selectOne
select 1 from orders o1_0 where o1_0.id=? fetch first ? rows only
-- Shapes.selectTwice
select o1_0.id,count(o1_0.id),count(o1_0.id) from orders o1_0 group by o1_0.id
-- Shapes.template
select date_format(o1_0.placed_at,?) from orders o1_0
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
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' and o1_0.status=? order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by o1_0.id desc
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
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where c1_0.email like ? escape '!'
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where c1_0.full_name like ? escape '!'
select c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name from customers c1_0 where c1_0.full_name like ? escape '!' and c1_0.email like ? escape '!'
-- KotlinSearch.helpers
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' and o1_0.status=? order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where c1_0.full_name like ? escape '!' order by o1_0.id desc
select o1_0.id,o1_0.created_at,c1_0.id,c1_0.active,c1_0.created_at,c1_0.email,c1_0.city,c1_0.zip_code,c1_0.full_name,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 join customers c1_0 on c1_0.id=o1_0.buyer_id where o1_0.status=? order by o1_0.id desc
-- KotlinSearch.infix
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.id=?
-- KotlinSearch.receiver
select ol1_0.sku,sum(ol1_0.quantity) from order_line ol1_0 group by ol1_0.sku having sum(ol1_0.quantity)>? order by sum(ol1_0.quantity) desc fetch first ? rows only
-- KotlinSearch.subquery
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where exists(select 1 from order_line ol1_0 where ol1_0.order_id=o1_0.id and ol1_0.sku=?)
